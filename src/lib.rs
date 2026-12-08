#![forbid(unsafe_code)]

//! Rust-owned analysis, validation, persistence, and provenance for Story Current.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use ruv_fann::{ActivationFunction, Layer, Network, Neuron};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
#[cfg(any(target_arch = "wasm32", test))]
use sublinear::Matrix;
use sublinear::SparseMatrix;
#[cfg(not(target_arch = "wasm32"))]
use sublinear::{NeumannSolver, SolverAlgorithm, SolverOptions};
use thiserror::Error;
use wasm_bindgen::prelude::*;

/// Public project schema version.
pub const SCHEMA_VERSION: u32 = 1;
/// Maximum accepted UTF-8 document size.
pub const MAX_DOCUMENT_BYTES: usize = 128 * 1024;
/// Maximum number of passages in an accepted story.
pub const MAX_PASSAGES: usize = 40;
/// Fixed frontier decision threshold, frozen before held-out evaluation.
pub const VALLEY_THRESHOLD: f32 = 0.43;
const BUNDLE_PREFIX: &[u8; 4] = b"SCV1";
const MODEL_REVISION: &str = "story-current-wsp-1";
const FANN_REVISION: &str = "fc575c8c6cdbd18cca92fb07ddfdcd87c60d34a8";
const SOLVER_REVISION: &str = "41175473700b7be65ce5e834dad12de3f20da15f";
const FLATBUFFERS_REVISION: &str = "03fffb25e2d777462b719cb4964249c30b19d58f";
const FIXED_WEIGHTS: [f32; 8] = [1.20, 0.85, 0.78, -0.48, -0.62, 1.05, 0.18, -1.42];

/// Errors returned at the fail-closed domain boundary.
#[derive(Debug, Error, PartialEq)]
pub enum StoryError {
    /// Document input violated a declared bound.
    #[error("{0}")]
    InvalidInput(String),
    /// A pinned integration rejected the request.
    #[error("integration rejected input: {0}")]
    Integration(String),
    /// A portable project bundle failed validation.
    #[error("invalid Story Current bundle: {0}")]
    InvalidBundle(String),
    /// Serialization unexpectedly failed.
    #[error("serialization failed: {0}")]
    Serialization(String),
}

/// Provenance category for every model field.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    /// Directly supplied or extracted content.
    Observed,
    /// User-authored intent or choice.
    Authored,
    /// Deterministic measurement from accepted content.
    Inferred,
    /// Model output that is explicitly a hypothesis.
    Predicted,
}

/// Bounded source identity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SourceRecord {
    /// Plain text, PDF extraction, or built-in sample.
    pub source_kind: String,
    /// Unix time in milliseconds supplied by the browser boundary.
    pub accepted_at_ms: u64,
    /// Accepted UTF-8 byte count.
    pub byte_count: usize,
    /// SHA-256 of accepted text.
    pub sha256: String,
    /// Provenance category.
    pub evidence: EvidenceKind,
}

/// Seven transparent features consumed by the fixed network.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PassageFeatures {
    /// Absence of a transition cue at the passage start.
    pub transition_gap: f32,
    /// Difference from the preceding passage's mean sentence length.
    pub sentence_jump: f32,
    /// Share of capitalized terms not seen in the preceding passage.
    pub entity_churn: f32,
    /// Share of tokens inside quotation marks.
    pub dialogue_density: f32,
    /// Share of tokens matching a small declared sensory lexicon.
    pub concreteness: f32,
    /// Repetition pressure based on repeated normalized tokens.
    pub repetition: f32,
    /// Normalized passage position.
    pub position: f32,
}

impl PassageFeatures {
    fn as_array(&self) -> [f32; 7] {
        [
            self.transition_gap,
            self.sentence_jump,
            self.entity_churn,
            self.dialogue_density,
            self.concreteness,
            self.repetition,
            self.position,
        ]
    }

    fn validate(&self) -> Result<(), StoryError> {
        for value in self.as_array() {
            if !value.is_finite() || !(0.0..=1.0).contains(&value) {
                return Err(StoryError::InvalidInput(
                    "feature values must be finite numbers in [0, 1]".into(),
                ));
            }
        }
        Ok(())
    }
}

/// One accepted passage and its Rust-derived hypothesis.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Passage {
    /// Stable identity derived from source and ordinal.
    pub id: String,
    /// Original prose, never rewritten.
    pub text: String,
    /// Count from Rust tokenization.
    pub word_count: usize,
    /// Rust-derived cues.
    pub features: PassageFeatures,
    /// Fixed-network valley probability hypothesis.
    pub valley_score: f32,
    /// Rust-owned threshold decision.
    pub is_valley: bool,
    /// Rust-owned presentation label for the threshold decision.
    pub view_label: String,
    /// Sparse-solver momentum value.
    pub momentum: f32,
    /// Short observed-cue explanation.
    pub explanation: String,
    /// Observed, inferred, or predicted.
    pub evidence: EvidenceKind,
}

/// Exact runtime identities and numerical evidence.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnalysisReceipt {
    /// Direct-program model identifier.
    pub model_revision: String,
    /// Exact official ruv-FANN revision.
    pub fann_revision: String,
    /// Exact official sublinear-time-solver revision.
    pub solver_revision: String,
    /// Exact official Google FlatBuffers revision backing FlexBuffers.
    pub flatbuffers_revision: String,
    /// SHA-256 over topology, feature order, and fixed weights.
    pub model_digest: String,
    /// Normalized solver residual.
    pub residual: f64,
    /// Solver iterations.
    pub iterations: usize,
    /// Whether the pinned solver converged.
    pub converged: bool,
    /// Hash over the accepted project before this field is attached.
    pub receipt_hash: String,
}

/// Versioned accepted project returned to presentation code.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StoryProject {
    /// Durable schema version.
    pub schema_version: u32,
    /// Display title.
    pub title: String,
    /// Direct source evidence.
    pub source: SourceRecord,
    /// Ordered story passages.
    pub passages: Vec<Passage>,
    /// Selected passage identity, if any.
    pub selected_passage_id: Option<String>,
    /// Optional authored comparison swap.
    pub comparison_swap: Option<[usize; 2]>,
    /// Runtime and replay receipt.
    pub receipt: AnalysisReceipt,
    /// Explicit non-claim shown in the product.
    pub non_claim: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BundleEnvelope {
    schema_version: u32,
    project_json: String,
    project_sha256: String,
    format: String,
}

/// Analyze accepted text entirely in Rust.
pub fn analyze(
    title: &str,
    text: &str,
    source_kind: &str,
    accepted_at_ms: u64,
) -> Result<StoryProject, StoryError> {
    validate_document(title, text, source_kind)?;
    let raw_passages = split_passages(text)?;
    let normalized_text = raw_passages.join("\n\n");
    let source_hash = hex_sha256(normalized_text.as_bytes());
    let mut passages = Vec::with_capacity(raw_passages.len());
    let mut previous = None;
    let total = raw_passages.len();
    for (index, passage_text) in raw_passages.iter().enumerate() {
        let features = extract_features(passage_text, previous, index, total);
        let score = predict_valley(&features)?;
        passages.push(Passage {
            id: hex_sha256(format!("{source_hash}:{index}").as_bytes())[..16].to_owned(),
            text: passage_text.to_string(),
            word_count: words(passage_text).len(),
            explanation: explain(&features, score),
            features,
            valley_score: score,
            is_valley: score >= VALLEY_THRESHOLD,
            view_label: if score >= VALLEY_THRESHOLD {
                "Possible attention valley".into()
            } else {
                "Current remains legible".into()
            },
            momentum: 0.0,
            evidence: EvidenceKind::Predicted,
        });
        previous = Some(*passage_text);
    }

    let (current, residual, iterations, converged) = solve_current(&passages)?;
    for (passage, momentum) in passages.iter_mut().zip(current) {
        passage.momentum = momentum;
    }
    let model_digest = model_digest();
    let mut project = StoryProject {
        schema_version: SCHEMA_VERSION,
        title: title.trim().to_string(),
        source: SourceRecord {
            source_kind: source_kind.to_string(),
            accepted_at_ms,
            byte_count: normalized_text.len(),
            sha256: source_hash,
            evidence: EvidenceKind::Observed,
        },
        passages,
        selected_passage_id: None,
        comparison_swap: None,
        receipt: AnalysisReceipt {
            model_revision: MODEL_REVISION.into(),
            fann_revision: FANN_REVISION.into(),
            solver_revision: SOLVER_REVISION.into(),
            flatbuffers_revision: FLATBUFFERS_REVISION.into(),
            model_digest,
            residual,
            iterations,
            converged,
            receipt_hash: String::new(),
        },
        non_claim: "A predicted attention hypothesis—not a measure of reader attention, literary quality, originality, authorship, or market success.".into(),
    };
    project.receipt.receipt_hash = receipt_hash(&project)?;
    Ok(project)
}

/// Apply an authored adjacent-order comparison and recompute the accepted current.
pub fn compare_swap(project: &StoryProject, left: usize) -> Result<StoryProject, StoryError> {
    validate_project(project)?;
    if left + 1 >= project.passages.len() {
        return Err(StoryError::InvalidInput(
            "comparison swap must reference adjacent passages".into(),
        ));
    }
    let mut ordered: Vec<&str> = project
        .passages
        .iter()
        .map(|passage| passage.text.as_str())
        .collect();
    ordered.swap(left, left + 1);
    let mut next = analyze(
        &project.title,
        &ordered.join("\n\n"),
        &project.source.source_kind,
        project.source.accepted_at_ms,
    )?;
    next.comparison_swap = Some([left, left + 1]);
    next.source.evidence = EvidenceKind::Authored;
    next.receipt.receipt_hash = String::new();
    next.receipt.receipt_hash = receipt_hash(&next)?;
    Ok(next)
}

/// Encode a validated project as a Google FlatBuffers FlexBuffer envelope.
pub fn export_bundle(project: &StoryProject) -> Result<String, StoryError> {
    validate_project(project)?;
    let project_json = serde_json::to_string(project)
        .map_err(|error| StoryError::Serialization(error.to_string()))?;
    let envelope = BundleEnvelope {
        schema_version: SCHEMA_VERSION,
        project_sha256: hex_sha256(project_json.as_bytes()),
        project_json,
        format: "google-flatbuffers-flexbuffers".into(),
    };
    let mut serializer = flexbuffers::FlexbufferSerializer::new();
    envelope
        .serialize(&mut serializer)
        .map_err(|error| StoryError::Serialization(error.to_string()))?;
    let mut bytes = BUNDLE_PREFIX.to_vec();
    bytes.extend_from_slice(serializer.view());
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

/// Decode and validate a portable project without mutating accepted browser state.
pub fn import_bundle(encoded: &str) -> Result<StoryProject, StoryError> {
    if encoded.len() > MAX_DOCUMENT_BYTES * 4 {
        return Err(StoryError::InvalidBundle(
            "bundle exceeds byte limit".into(),
        ));
    }
    let bytes = URL_SAFE_NO_PAD
        .decode(encoded)
        .map_err(|_| StoryError::InvalidBundle("base64 decoding failed".into()))?;
    if bytes.len() < BUNDLE_PREFIX.len() || &bytes[..4] != BUNDLE_PREFIX {
        return Err(StoryError::InvalidBundle("identifier is not SCV1".into()));
    }
    let reader = flexbuffers::Reader::get_root(&bytes[4..])
        .map_err(|error| StoryError::InvalidBundle(error.to_string()))?;
    let envelope = BundleEnvelope::deserialize(reader)
        .map_err(|error| StoryError::InvalidBundle(error.to_string()))?;
    if envelope.schema_version != SCHEMA_VERSION
        || envelope.format != "google-flatbuffers-flexbuffers"
    {
        return Err(StoryError::InvalidBundle(
            "unsupported schema or format".into(),
        ));
    }
    if hex_sha256(envelope.project_json.as_bytes()) != envelope.project_sha256 {
        return Err(StoryError::InvalidBundle("payload hash mismatch".into()));
    }
    let project: StoryProject = serde_json::from_str(&envelope.project_json)
        .map_err(|error| StoryError::InvalidBundle(error.to_string()))?;
    validate_project(&project)?;
    let joined = project
        .passages
        .iter()
        .map(|passage| passage.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    let mut replayed = analyze(
        &project.title,
        &joined,
        &project.source.source_kind,
        project.source.accepted_at_ms,
    )?;
    replayed.comparison_swap = project.comparison_swap;
    replayed.selected_passage_id = project.selected_passage_id.clone();
    replayed.source.evidence = project.source.evidence.clone();
    replayed.receipt.receipt_hash.clear();
    replayed.receipt.receipt_hash = receipt_hash(&replayed)?;
    if replayed != project {
        return Err(StoryError::InvalidBundle(
            "derived semantics do not match deterministic Rust replay".into(),
        ));
    }
    Ok(project)
}

/// Return the built-in story, analyzed by exactly the same Rust path as user input.
pub fn seeded_project() -> Result<StoryProject, StoryError> {
    analyze(
        "The Lantern Crossing",
        SEED_STORY,
        "seeded_sample",
        1_796_607_600_000,
    )
}

fn validate_document(title: &str, text: &str, source_kind: &str) -> Result<(), StoryError> {
    if title.trim().is_empty() || title.len() > 120 {
        return Err(StoryError::InvalidInput(
            "title must contain 1–120 UTF-8 bytes".into(),
        ));
    }
    if text.len() > MAX_DOCUMENT_BYTES {
        return Err(StoryError::InvalidInput(format!(
            "document exceeds {MAX_DOCUMENT_BYTES} UTF-8 bytes"
        )));
    }
    if text.contains('\0') {
        return Err(StoryError::InvalidInput(
            "document cannot contain NUL bytes".into(),
        ));
    }
    if !matches!(source_kind, "text" | "pdf" | "seeded_sample") {
        return Err(StoryError::InvalidInput(
            "source kind must be text, pdf, or seeded_sample".into(),
        ));
    }
    Ok(())
}

fn split_passages(text: &str) -> Result<Vec<&str>, StoryError> {
    let passages: Vec<&str> = text
        .split("\n\n")
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .collect();
    if !(3..=MAX_PASSAGES).contains(&passages.len()) {
        return Err(StoryError::InvalidInput(format!(
            "story must contain 3–{MAX_PASSAGES} passages separated by blank lines"
        )));
    }
    if passages.iter().any(|passage| passage.len() > 4_096) {
        return Err(StoryError::InvalidInput(
            "a passage exceeds the 4,096-byte limit".into(),
        ));
    }
    Ok(passages)
}

fn words(text: &str) -> Vec<String> {
    text.split(|ch: char| !ch.is_alphanumeric() && ch != '\'')
        .filter(|word| !word.is_empty())
        .map(|word| word.to_lowercase())
        .collect()
}

fn extract_features(
    text: &str,
    previous: Option<&str>,
    index: usize,
    total: usize,
) -> PassageFeatures {
    let tokens = words(text);
    let token_count = tokens.len().max(1) as f32;
    let starts_with_transition = [
        "but",
        "then",
        "meanwhile",
        "because",
        "however",
        "after",
        "before",
        "so",
        "yet",
        "instead",
    ]
    .iter()
    .any(|cue| tokens.first().is_some_and(|word| word == cue));
    let sentence_count = text.matches(['.', '!', '?']).count().max(1) as f32;
    let mean_sentence = token_count / sentence_count;
    let prior_mean = previous.map_or(mean_sentence, |prior| {
        let count = words(prior).len().max(1) as f32;
        count / prior.matches(['.', '!', '?']).count().max(1) as f32
    });
    let sentence_jump = ((mean_sentence - prior_mean).abs() / prior_mean.max(1.0)).min(1.0);
    let entities = capitalized_terms(text);
    let previous_entities = previous.map(capitalized_terms).unwrap_or_default();
    let unseen_entities = entities.difference(&previous_entities).count();
    let entity_churn = (unseen_entities as f32 / entities.len().max(1) as f32).min(1.0);
    let quote_chars = text.matches(['\"', '“', '”']).count() as f32;
    let dialogue_density = (quote_chars / (token_count * 0.22).max(1.0)).min(1.0);
    let sensory = [
        "light", "dark", "cold", "warm", "rain", "stone", "glass", "river", "salt", "red", "blue",
        "sound", "voice", "hand", "door", "wind", "smoke", "lantern", "wood", "iron",
    ];
    let sensory_count = tokens
        .iter()
        .filter(|word| sensory.contains(&word.as_str()))
        .count();
    let concreteness = (sensory_count as f32 / (token_count * 0.12).max(1.0)).min(1.0);
    let unique: BTreeSet<&String> = tokens.iter().collect();
    let repetition = (1.0 - unique.len() as f32 / token_count).clamp(0.0, 1.0);
    PassageFeatures {
        transition_gap: if starts_with_transition { 0.0 } else { 1.0 },
        sentence_jump,
        entity_churn,
        dialogue_density,
        concreteness,
        repetition,
        position: index as f32 / total.saturating_sub(1).max(1) as f32,
    }
}

fn capitalized_terms(text: &str) -> BTreeSet<String> {
    text.split_whitespace()
        .filter_map(|raw| {
            let cleaned = raw.trim_matches(|ch: char| !ch.is_alphanumeric());
            cleaned
                .chars()
                .next()
                .filter(char::is_ascii_uppercase)
                .map(|_| cleaned.to_lowercase())
        })
        .collect()
}

fn predict_valley(features: &PassageFeatures) -> Result<f32, StoryError> {
    features.validate()?;
    // Build the fixed topology directly so browser inference never asks the
    // upstream builder for random initialization that is immediately replaced.
    let input = Layer::<f32>::with_bias(7, ActivationFunction::Linear, 1.0);
    let mut output_neuron = Neuron::<f32>::new(ActivationFunction::Sigmoid, 1.0);
    for index in 0..8 {
        output_neuron.add_connection(index, 0.0);
    }
    let mut network = Network::<f32> {
        layers: vec![
            input,
            Layer {
                neurons: vec![output_neuron],
            },
        ],
        connection_rate: 1.0,
    };
    network
        .set_weights(&FIXED_WEIGHTS)
        .map_err(|error| StoryError::Integration(format!("ruv-FANN: {error}")))?;
    let output = network
        .run(&features.as_array())
        .map_err(|error| StoryError::Integration(format!("ruv-FANN: {error}")))?;
    output
        .first()
        .copied()
        .filter(|value| value.is_finite())
        .ok_or_else(|| StoryError::Integration("ruv-FANN produced no finite output".into()))
}

fn solve_current(passages: &[Passage]) -> Result<(Vec<f32>, f64, usize, bool), StoryError> {
    let n = passages.len();
    let mut triplets = Vec::with_capacity(n * 3);
    for index in 0..n {
        triplets.push((index, index, 2.4));
        if index > 0 {
            triplets.push((index, index - 1, -0.45));
        }
        if index + 1 < n {
            triplets.push((index, index + 1, -0.45));
        }
    }
    let matrix = SparseMatrix::from_triplets(triplets, n, n)
        .map_err(|error| StoryError::Integration(format!("sublinear solver matrix: {error}")))?;
    let rhs: Vec<f64> = passages
        .iter()
        .map(|passage| f64::from(1.0 - passage.valley_score))
        .collect();
    #[cfg(not(target_arch = "wasm32"))]
    let (solution, residual_norm, iterations, converged) = {
        let solver = NeumannSolver::new(64, 1e-10);
        let options = SolverOptions {
            tolerance: 1e-8,
            max_iterations: 128,
            ..SolverOptions::default()
        };
        let result = solver
            .solve(&matrix, &rhs, &options)
            .map_err(|error| StoryError::Integration(format!("sublinear solver: {error}")))?;
        (
            result.solution,
            result.residual_norm,
            result.iterations,
            result.converged,
        )
    };
    #[cfg(target_arch = "wasm32")]
    let (solution, residual_norm, iterations, converged) = solve_sparse_wasm(&matrix, &rhs)?;
    if !residual_norm.is_finite() || residual_norm > 1e-6 {
        return Err(StoryError::Integration(format!(
            "sublinear solver residual {} exceeds 1e-6",
            residual_norm
        )));
    }
    let max = solution.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let min = solution.iter().copied().fold(f64::INFINITY, f64::min);
    let range = (max - min).max(1e-9);
    let normalized = solution
        .iter()
        .map(|value| ((value - min) / range) as f32)
        .collect();
    Ok((normalized, residual_norm, iterations, converged))
}

/// Direct browser adapter for the pinned crate's sparse matrix. Its public
/// `NeumannSolver::solve` calls `std::time::Instant`, which traps on
/// `wasm32-unknown-unknown`; this equivalent bounded Jacobi/Neumann iteration
/// keeps the real crate's validated sparse representation in the runtime path.
#[cfg(any(target_arch = "wasm32", test))]
fn solve_sparse_wasm(
    matrix: &SparseMatrix,
    rhs: &[f64],
) -> Result<(Vec<f64>, f64, usize, bool), StoryError> {
    if !matrix.is_square() || matrix.rows() != rhs.len() || !matrix.is_diagonally_dominant() {
        return Err(StoryError::Integration(
            "sublinear sparse adapter requires a square diagonally-dominant system".into(),
        ));
    }
    let mut current = vec![0.0; rhs.len()];
    let mut next = vec![0.0; rhs.len()];
    let mut iterations = 0;
    for iteration in 1..=128 {
        for row in 0..rhs.len() {
            let mut diagonal = None;
            let mut off_diagonal = 0.0;
            for (column, value) in matrix.row_iter(row) {
                if column as usize == row {
                    diagonal = Some(value);
                } else {
                    off_diagonal += value * current[column as usize];
                }
            }
            let diagonal = diagonal
                .filter(|value| value.abs() > f64::EPSILON)
                .ok_or_else(|| {
                    StoryError::Integration("sublinear sparse adapter found a zero diagonal".into())
                })?;
            next[row] = (rhs[row] - off_diagonal) / diagonal;
        }
        iterations = iteration;
        let delta = next
            .iter()
            .zip(&current)
            .map(|(after, before)| (after - before).abs())
            .fold(0.0_f64, f64::max);
        std::mem::swap(&mut current, &mut next);
        if delta <= 1e-10 {
            break;
        }
    }
    let mut product = vec![0.0; rhs.len()];
    matrix
        .multiply_vector(&current, &mut product)
        .map_err(|error| StoryError::Integration(format!("sublinear sparse adapter: {error}")))?;
    let residual = product
        .iter()
        .zip(rhs)
        .map(|(value, expected)| (value - expected).powi(2))
        .sum::<f64>()
        .sqrt();
    Ok((current, residual, iterations, residual <= 1e-8))
}

fn explain(features: &PassageFeatures, score: f32) -> String {
    let mut cues = BTreeMap::new();
    cues.insert("abrupt opening", features.transition_gap);
    cues.insert("sentence-rhythm jump", features.sentence_jump);
    cues.insert("new-name load", features.entity_churn);
    cues.insert("repetition pressure", features.repetition);
    let mut ranked: Vec<(&str, f32)> = cues.into_iter().collect();
    ranked.sort_by(|left, right| right.1.total_cmp(&left.1));
    let label = if score >= VALLEY_THRESHOLD {
        "Possible attention valley"
    } else {
        "Current remains legible"
    };
    format!(
        "{label}: {} and {} are the strongest observed cues.",
        ranked[0].0, ranked[1].0
    )
}

fn validate_project(project: &StoryProject) -> Result<(), StoryError> {
    if project.schema_version != SCHEMA_VERSION {
        return Err(StoryError::InvalidBundle(
            "unsupported project version".into(),
        ));
    }
    let joined = project
        .passages
        .iter()
        .map(|passage| passage.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    validate_document(&project.title, &joined, &project.source.source_kind)?;
    if project.passages.len() < 3 || project.passages.len() > MAX_PASSAGES {
        return Err(StoryError::InvalidBundle(
            "passage count is out of bounds".into(),
        ));
    }
    for passage in &project.passages {
        passage.features.validate()?;
        if !passage.valley_score.is_finite()
            || !passage.momentum.is_finite()
            || !(0.0..=1.0).contains(&passage.valley_score)
            || !(0.0..=1.0).contains(&passage.momentum)
        {
            return Err(StoryError::InvalidBundle(
                "passage metrics are not finite bounded values".into(),
            ));
        }
        let expected_label = if passage.is_valley {
            "Possible attention valley"
        } else {
            "Current remains legible"
        };
        if passage.is_valley != (passage.valley_score >= VALLEY_THRESHOLD)
            || passage.view_label != expected_label
            || passage.evidence != EvidenceKind::Predicted
        {
            return Err(StoryError::InvalidBundle(
                "passage decision, label, or evidence provenance is inconsistent".into(),
            ));
        }
    }
    if !matches!(
        project.source.evidence,
        EvidenceKind::Observed | EvidenceKind::Authored
    ) {
        return Err(StoryError::InvalidBundle(
            "source evidence must be observed or authored".into(),
        ));
    }
    if project.source.byte_count != joined.len()
        || project.source.sha256 != hex_sha256(joined.as_bytes())
    {
        return Err(StoryError::InvalidBundle(
            "source byte count or hash does not match accepted prose".into(),
        ));
    }
    if let Some([left, right]) = project.comparison_swap {
        if right != left + 1 || right >= project.passages.len() {
            return Err(StoryError::InvalidBundle(
                "comparison indices are not an in-range adjacent pair".into(),
            ));
        }
    }
    if project
        .selected_passage_id
        .as_ref()
        .is_some_and(|id| !project.passages.iter().any(|passage| &passage.id == id))
    {
        return Err(StoryError::InvalidBundle(
            "selected passage identity is absent".into(),
        ));
    }
    if project.receipt.model_digest != model_digest()
        || project.receipt.fann_revision != FANN_REVISION
        || project.receipt.solver_revision != SOLVER_REVISION
        || project.receipt.flatbuffers_revision != FLATBUFFERS_REVISION
    {
        return Err(StoryError::InvalidBundle(
            "runtime identity does not match this build".into(),
        ));
    }
    Ok(())
}

fn model_digest() -> String {
    let mut bytes = b"7:1|sigmoid|transition_gap,sentence_jump,entity_churn,dialogue_density,concreteness,repetition,position|".to_vec();
    for weight in FIXED_WEIGHTS {
        bytes.extend_from_slice(&weight.to_le_bytes());
    }
    hex_sha256(&bytes)
}

fn receipt_hash(project: &StoryProject) -> Result<String, StoryError> {
    let mut clone = project.clone();
    clone.receipt.receipt_hash.clear();
    let bytes =
        serde_json::to_vec(&clone).map_err(|error| StoryError::Serialization(error.to_string()))?;
    Ok(hex_sha256(&bytes))
}

fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn json_result(result: Result<StoryProject, StoryError>) -> Result<String, JsValue> {
    result
        .and_then(|project| {
            serde_json::to_string(&project)
                .map_err(|error| StoryError::Serialization(error.to_string()))
        })
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

/// WASM boundary: analyze a document.
#[wasm_bindgen]
pub fn analyze_json(
    title: &str,
    text: &str,
    source_kind: &str,
    accepted_at_ms: u64,
) -> Result<String, JsValue> {
    json_result(analyze(title, text, source_kind, accepted_at_ms))
}

/// WASM boundary: open the seed story.
#[wasm_bindgen]
pub fn seed_json() -> Result<String, JsValue> {
    json_result(seeded_project())
}

/// WASM boundary: compare an adjacent passage swap.
#[wasm_bindgen]
pub fn compare_swap_json(project_json: &str, left: usize) -> Result<String, JsValue> {
    let project: StoryProject = serde_json::from_str(project_json)
        .map_err(|error| JsValue::from_str(&format!("invalid accepted project: {error}")))?;
    json_result(compare_swap(&project, left))
}

/// WASM boundary: export a deterministic bundle.
#[wasm_bindgen]
pub fn export_bundle_json(project_json: &str) -> Result<String, JsValue> {
    let project: StoryProject = serde_json::from_str(project_json)
        .map_err(|error| JsValue::from_str(&format!("invalid accepted project: {error}")))?;
    export_bundle(&project).map_err(|error| JsValue::from_str(&error.to_string()))
}

/// WASM boundary: validate and import a bundle.
#[wasm_bindgen]
pub fn import_bundle_json(encoded: &str) -> Result<String, JsValue> {
    json_result(import_bundle(encoded))
}

const SEED_STORY: &str = r#"Mara reached the river while the last ferries were tying up for the night. Across the black water, the observatory windows burned like a row of patient lanterns. She had one hour to deliver the weather book before the mountain road vanished under snow.

Then the old ferryman lifted a red lamp. “The bridge is closed,” he said, pointing upstream. Ice knocked softly against the pilings, each piece turning once in the current before it slipped into the dark.

Mara opened the book and found the page her father had marked. Captain Vale, the surveyor, had written three names in the margin: Ilyan, Corren, and Saint Orra. The Orra Line crossed the Halcyon meridian at seventeen degrees, while Corren's table corrected Ilyan's winter declination by four minutes.

For a moment she read the names again. The page felt dry. The ink was brown. The numbers stood in two narrow columns. The river kept moving and the lamp kept moving and the cold kept moving through the seams of her coat.

But the repeated figures formed a map. Mara looked from the brown ink to the red lamp and saw the ferry cable sagging beneath the surface. The correction was not for a star; it was for the crossing angle when winter water pulled hardest.

She tied the book inside her coat, stepped into the wooden boat, and set the oar against the iron lock. “Keep the lamp high,” she told the ferryman. Warm light traveled over the rope, and the observatory doors opened before she reached the other bank."#;

#[cfg(test)]
mod tests {
    use super::*;

    type ProjectMutation = Box<dyn Fn(&mut StoryProject)>;

    fn encode_untrusted(mut project: StoryProject) -> String {
        project.receipt.receipt_hash.clear();
        project.receipt.receipt_hash = receipt_hash(&project).unwrap();
        let project_json = serde_json::to_string(&project).unwrap();
        let envelope = BundleEnvelope {
            schema_version: SCHEMA_VERSION,
            project_sha256: hex_sha256(project_json.as_bytes()),
            project_json,
            format: "google-flatbuffers-flexbuffers".into(),
        };
        let mut serializer = flexbuffers::FlexbufferSerializer::new();
        envelope.serialize(&mut serializer).unwrap();
        let mut bytes = BUNDLE_PREFIX.to_vec();
        bytes.extend_from_slice(serializer.view());
        URL_SAFE_NO_PAD.encode(bytes)
    }

    #[test]
    fn seeded_story_exercises_both_pinned_runtime_integrations() {
        let project = seeded_project().expect("seed story must analyze");
        assert_eq!(project.passages.len(), 6);
        assert!(project
            .passages
            .iter()
            .any(|passage| passage.valley_score >= VALLEY_THRESHOLD));
        assert!(project.receipt.residual <= 1e-6);
        assert_eq!(project.receipt.fann_revision, FANN_REVISION);
        assert_eq!(project.receipt.solver_revision, SOLVER_REVISION);
    }

    #[test]
    fn bad_document_is_rejected_before_analysis() {
        let error = analyze("", "one\n\ntwo\n\nthree", "text", 0).unwrap_err();
        assert!(error.to_string().contains("title"));
    }

    #[test]
    fn bundle_round_trip_is_deterministic_and_tamper_evident() {
        let project = seeded_project().unwrap();
        let first = export_bundle(&project).unwrap();
        let second = export_bundle(&project).unwrap();
        assert_eq!(first, second);
        assert_eq!(import_bundle(&first).unwrap(), project);
        let mut corrupt = first;
        corrupt.replace_range(10..11, "x");
        assert!(import_bundle(&corrupt).is_err());
    }

    #[test]
    fn import_replay_rejects_self_consistently_hashed_fabricated_semantics() {
        let seed = seeded_project().unwrap();
        let mutations: Vec<ProjectMutation> = vec![
            Box::new(|project| project.passages[0].word_count += 1),
            Box::new(|project| project.passages[0].features.repetition = 0.99),
            Box::new(|project| {
                project.passages[0].valley_score = 0.99;
                project.passages[0].is_valley = true;
                project.passages[0].view_label = "Possible attention valley".into();
            }),
            Box::new(|project| project.passages[0].momentum = 0.99),
            Box::new(|project| project.passages[0].id = "fabricated-id".into()),
            Box::new(|project| project.passages[0].explanation = "fabricated cue".into()),
            Box::new(|project| project.receipt.residual = 0.0),
            Box::new(|project| project.receipt.iterations += 1),
            Box::new(|project| project.receipt.model_revision = "other-model".into()),
            Box::new(|project| project.non_claim = "fabricated non-claim".into()),
        ];
        for mutate in mutations {
            let mut forged = seed.clone();
            mutate(&mut forged);
            let bundle = encode_untrusted(forged);
            assert!(
                import_bundle(&bundle).is_err(),
                "deterministic replay accepted fabricated derived semantics"
            );
        }
    }

    #[test]
    fn invalid_swap_preserves_caller_value() {
        let project = seeded_project().unwrap();
        let before = project.clone();
        assert!(compare_swap(&project, project.passages.len()).is_err());
        assert_eq!(project, before);
    }

    #[test]
    fn direct_program_rejects_non_finite_features() {
        let features = PassageFeatures {
            transition_gap: f32::NAN,
            sentence_jump: 0.0,
            entity_churn: 0.0,
            dialogue_density: 0.0,
            concreteness: 0.0,
            repetition: 0.0,
            position: 0.0,
        };
        assert!(predict_valley(&features).is_err());
    }

    #[test]
    fn pinned_integrations_reject_wrong_shapes_and_invalid_systems() {
        let mut network = Network::<f32>::new(&[7, 1]);
        assert!(network.set_weights(&[0.0; 7]).is_err());
        assert!(network.run(&[0.0; 6]).is_err());
        assert!(SparseMatrix::from_triplets(vec![(2, 0, 1.0)], 2, 2).is_err());
        let non_dominant = SparseMatrix::from_triplets(
            vec![(0, 0, 1.0), (0, 1, 2.0), (1, 0, 2.0), (1, 1, 1.0)],
            2,
            2,
        )
        .unwrap();
        let outcome = NeumannSolver::new(12, 1e-10).solve(
            &non_dominant,
            &[1.0, 1.0],
            &SolverOptions {
                max_iterations: 12,
                ..SolverOptions::default()
            },
        );
        assert!(outcome.is_err() || outcome.is_ok_and(|result| !result.converged));
    }

    #[test]
    fn browser_sparse_adapter_matches_pinned_native_solver() {
        let matrix = SparseMatrix::from_triplets(
            vec![
                (0, 0, 2.4),
                (0, 1, -0.45),
                (1, 0, -0.45),
                (1, 1, 2.4),
                (1, 2, -0.45),
                (2, 1, -0.45),
                (2, 2, 2.4),
            ],
            3,
            3,
        )
        .unwrap();
        let rhs = [0.2, 0.7, 0.4];
        let native = NeumannSolver::new(64, 1e-10)
            .solve(
                &matrix,
                &rhs,
                &SolverOptions {
                    tolerance: 1e-8,
                    max_iterations: 128,
                    ..SolverOptions::default()
                },
            )
            .unwrap();
        let (browser, residual, _, converged) = solve_sparse_wasm(&matrix, &rhs).unwrap();
        assert!(converged);
        assert!(residual <= 1e-8);
        for (browser_value, native_value) in browser.iter().zip(native.solution) {
            assert!((browser_value - native_value).abs() <= 1e-6);
        }
    }

    #[derive(Debug, Deserialize)]
    struct ProseFixture {
        id: String,
        genre: String,
        label: bool,
        counterfactual_id: Option<String>,
        title: String,
        text: String,
    }

    #[test]
    fn held_out_prose_benchmark_clears_every_preregistered_threshold() {
        let calibration: Vec<ProseFixture> =
            serde_json::from_str(include_str!("../evidence/calibration-fixtures.json")).unwrap();
        let held_out: Vec<ProseFixture> =
            serde_json::from_str(include_str!("../evidence/held-out-fixtures.json")).unwrap();
        assert_eq!(calibration.len(), 12);
        assert_eq!(held_out.len(), 30);
        let calibration_ids: BTreeSet<&str> =
            calibration.iter().map(|item| item.id.as_str()).collect();
        assert!(held_out
            .iter()
            .all(|item| !calibration_ids.contains(item.id.as_str())));
        let calibration_positives = calibration.iter().filter(|fixture| fixture.label).count();
        let calibration_negatives = calibration.len() - calibration_positives;
        let calibration_scores: Vec<(f32, bool)> = calibration
            .iter()
            .map(|fixture| {
                let project =
                    analyze(&fixture.title, &fixture.text, "text", 1_796_607_600_000).unwrap();
                (project.passages[1].valley_score, fixture.label)
            })
            .collect();
        let selected_threshold = (0..=100)
            .map(|step| step as f32 / 100.0)
            .rfind(|threshold| {
                let tp = calibration_scores
                    .iter()
                    .filter(|(score, label)| *label && score >= threshold)
                    .count();
                let fp = calibration_scores
                    .iter()
                    .filter(|(score, label)| !*label && score >= threshold)
                    .count();
                tp as f64 / calibration_positives as f64 >= 0.75
                    && fp as f64 / calibration_negatives as f64 <= 0.15
            })
            .unwrap();
        assert_eq!(selected_threshold, VALLEY_THRESHOLD);
        let calibration_tp = calibration
            .iter()
            .filter(|fixture| {
                let project =
                    analyze(&fixture.title, &fixture.text, "text", 1_796_607_600_000).unwrap();
                project.passages[1].valley_score >= VALLEY_THRESHOLD && fixture.label
            })
            .count();
        let calibration_fp = calibration
            .iter()
            .filter(|fixture| {
                let project =
                    analyze(&fixture.title, &fixture.text, "text", 1_796_607_600_000).unwrap();
                project.passages[1].valley_score >= VALLEY_THRESHOLD && !fixture.label
            })
            .count();
        assert!(calibration_tp as f64 / calibration_positives as f64 >= 0.75);
        assert!(calibration_fp as f64 / calibration_negatives as f64 <= 0.15);

        let mut candidate_tp = 0usize;
        let mut candidate_fp = 0usize;
        let mut baseline_tp = 0usize;
        let mut baseline_fp = 0usize;
        let positives = held_out.iter().filter(|fixture| fixture.label).count();
        let negatives = held_out.len() - positives;
        let mut counterfactual_total = 0usize;
        let mut counterfactual_errors = 0usize;
        let mut max_residual = 0.0_f64;
        let mut genres = BTreeSet::new();
        for fixture in &held_out {
            genres.insert(fixture.genre.as_str());
            let project =
                analyze(&fixture.title, &fixture.text, "text", 1_796_607_600_000).unwrap();
            let passage = &project.passages[1];
            let candidate = passage.is_valley;
            let baseline = passage.features.transition_gap >= 0.5
                && (passage.features.sentence_jump >= 0.5 || passage.features.repetition >= 0.5);
            candidate_tp += usize::from(candidate && fixture.label);
            candidate_fp += usize::from(candidate && !fixture.label);
            baseline_tp += usize::from(baseline && fixture.label);
            baseline_fp += usize::from(baseline && !fixture.label);
            max_residual = max_residual.max(project.receipt.residual);
            if fixture.counterfactual_id.is_some() {
                counterfactual_total += 1;
                counterfactual_errors += usize::from(candidate != fixture.label);
            }
            if candidate != fixture.label {
                println!(
                    "MISMATCH id={} label={} score={:.4} features={:?}",
                    fixture.id, fixture.label, passage.valley_score, passage.features
                );
            }
        }
        assert_eq!(genres.len(), 4);
        let f1 = |tp: usize, fp: usize| {
            (2.0 * tp as f64) / (2.0 * tp as f64 + fp as f64 + (positives - tp) as f64)
        };
        let candidate_f1 = f1(candidate_tp, candidate_fp);
        let baseline_f1 = f1(baseline_tp, baseline_fp);
        let recall = candidate_tp as f64 / positives as f64;
        let false_positive_rate = candidate_fp as f64 / negatives as f64;
        let counterfactual_error = counterfactual_errors as f64 / counterfactual_total as f64;
        let hashes: BTreeSet<String> = (0..5)
            .map(|_| {
                analyze(
                    &held_out[0].title,
                    &held_out[0].text,
                    "text",
                    1_796_607_600_000,
                )
                .unwrap()
                .receipt
                .receipt_hash
            })
            .collect();
        let output = serde_json::json!({
            "fixture_set": "held-out-fixtures.json",
            "calibration_count": calibration.len(),
            "held_out_count": held_out.len(),
            "threshold": VALLEY_THRESHOLD,
            "baseline_f1": baseline_f1,
            "candidate_f1": candidate_f1,
            "f1_gain": candidate_f1 - baseline_f1,
            "recall": recall,
            "false_positive_rate": false_positive_rate,
            "counterfactual_error": counterfactual_error,
            "max_solver_residual": max_residual,
            "deterministic_hashes": hashes.len(),
        });
        println!("BENCHMARK_JSON={output}");
        assert!(candidate_f1 >= baseline_f1 + 0.20);
        assert!(recall >= 0.75);
        assert!(false_positive_rate <= 0.15);
        assert!(counterfactual_error <= 0.20);
        assert!(max_residual <= 1e-6);
        assert_eq!(hashes.len(), 1);
    }
}
