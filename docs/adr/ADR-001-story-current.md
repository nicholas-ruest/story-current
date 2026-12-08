# ADR-001: Rust-owned story current

Status: accepted, 2026-12-07.

## Context and decision

Writers need a private way to see where narrative momentum may bend without asking a model to rewrite their prose. Story Current treats source text as observed evidence, user reordering as authored intent, features and the sparse solve as inferred data, and the valley score as a predicted hypothesis. Rust owns these distinctions, validation, state, replay, hashes, and both algorithms. TypeScript is limited to rendering, browser interaction, PDF decoding, and generated/thin transport.

The frontier mechanism is information-bounded weight-space programming: seven declared bounded cues enter a fixed 7→1 tensor written directly before evaluation. ruv-FANN executes it; no gradient training or held-out labels are available to the editor. The pinned sublinear solver converts independent passage hypotheses into a continuous diagonally-dominant current. Google FlatBuffers FlexBuffers carries a typed, hashed, versioned project envelope.

FlexBuffers is deliberately schema-less: the Rust `Envelope` and `Project` structs are the canonical types, and `contracts/flexbuffer-envelope.md` records their durable contract. The application resolves the exact git revisions. Cargo requires adjacent registry versions for packaging; sublinear registry `0.3.4` is yanked, so package verification alone resolves compatible `0.3.5` while application builds continue to use revision `41175473700b7be65ce5e834dad12de3f20da15f`.

## Interfaces and invariants

- Rust/WASM exposes seed, analyze, adjacent swap, export, and import functions returning typed JSON transport.
- Source ≤128 KiB, 3–40 blank-line passages, each ≤4,096 bytes; non-finite or out-of-range features fail closed.
- A rejected input/import never replaces the browser's last accepted bundle.
- WASM failure blocks analysis; TypeScript has no scoring, solving, or validation fallback.
- Topology, feature order, weights, thresholds, revisions, and model digest are fixed before held-out evaluation.
- The sparse matrix is strictly diagonally dominant; residual must be ≤1e-6.
- Export/import verifies identifier, version, format, payload hash, runtime identities, metric bounds, and receipt hash.

## Provenance, privacy, and security

Documents remain in the browser. PDF.js receives bytes locally with a 4 MiB/24-page boundary; encrypted, malformed, oversized, or textless PDFs are rejected. Project bundles contain the accepted prose, so users must treat exports as sensitive. No network API, analytics, credentials, HTML execution, or model upload exists. SHA-256 proves replay identity, not authorship or safety.

## Alternatives

An LLM rewrite would obscure causality, upload prose, and violate the bounded mechanism. A JavaScript classifier would duplicate Rust semantics. A plain moving average would omit the indispensable sparse-solver composition. Training on the held-out set would invalidate the falsifiable evaluation.

## Research and acceptance

The design operationalizes the 2026-12-07 Frontier Scout signal that weights can be directly programmed but their claimed semantics require independent behavioral evidence. Acceptance requires separated 12-item calibration and 30-item held-out sets, candidate F1 gain ≥0.20, recall ≥0.75, false-positive rate ≤0.15, counterfactual error ≤0.20, residual ≤1e-6, five identical replays, integration rejection paths, three production E2E journeys, and exact-SHA CI/Pages evidence.

## Non-claims

The output does not measure real reader attention, literary quality, originality, authorship, plagiarism, causal improvement, or market success. Authored synthetic fixtures do not establish generalization across genres or languages.

