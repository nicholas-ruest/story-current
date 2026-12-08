export type EvidenceKind = "observed" | "authored" | "inferred" | "predicted";

export interface PassageFeatures {
  transition_gap: number;
  sentence_jump: number;
  entity_churn: number;
  dialogue_density: number;
  concreteness: number;
  repetition: number;
  position: number;
}

export interface Passage {
  id: string;
  text: string;
  word_count: number;
  features: PassageFeatures;
  valley_score: number;
  is_valley: boolean;
  view_label: string;
  momentum: number;
  explanation: string;
  evidence: EvidenceKind;
}

export interface StoryProject {
  schema_version: number;
  title: string;
  source: {
    source_kind: string;
    accepted_at_ms: number;
    byte_count: number;
    sha256: string;
    evidence: EvidenceKind;
  };
  passages: Passage[];
  selected_passage_id: string | null;
  comparison_swap: [number, number] | null;
  receipt: {
    model_revision: string;
    fann_revision: string;
    solver_revision: string;
    flatbuffers_revision: string;
    model_digest: string;
    residual: number;
    iterations: number;
    converged: boolean;
    receipt_hash: string;
  };
  non_claim: string;
}

export interface StoryWasm {
  seed_json(): string;
  analyze_json(title: string, text: string, sourceKind: string, acceptedAtMs: bigint): string;
  compare_swap_json(projectJson: string, left: number): string;
  export_bundle_json(projectJson: string): string;
  import_bundle_json(encoded: string): string;
}

