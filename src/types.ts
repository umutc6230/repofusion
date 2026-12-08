export interface AiConfig {
  provider: string;
  model_id: string;
  custom_base_url?: string | null;
  temperature: number;
  max_tokens: number;
}

export interface KeyStatus {
  has_key: boolean;
  masked?: string | null;
  source: "stored" | "env" | "none" | string;
  encrypted?: boolean;
}

export interface ModelInfo {
  id: string;
  name: string;
  provider: string;
  context_length: number;
  prompt_price_per_m: number;
  completion_price_per_m: number;
  is_free: boolean;
  supports_structured: boolean;
}

export interface ModelsResponse {
  models: ModelInfo[];
  fetched_at: string;
  from_cache: boolean;
  warning?: string | null;
}

export interface AiTestResult {
  ok: boolean;
  message: string;
  elapsed_ms: number;
  prompt_tokens?: number | null;
  completion_tokens?: number | null;
  cost_usd?: number | null;
  finish_reason?: string | null;
  sample_output?: string | null;
}

export interface RepoSnapshot {
  full_name: string;
  url: string;
  description: string;
  language: string;
  stars: number;
  forks: number;
  license: string;
  topics: string[];
  default_branch: string;
  key_files: string[];
  readme_excerpt: string;
  dependencies: string[];
}

export interface EvidenceItem {
  feature: string;
  evidence_path: string;
  note: string;
  verified?: boolean;
}

export interface RepoAnalysis {
  full_name: string;
  summary: string;
  architecture: string;
  strengths: string[];
  evidenced_features: EvidenceItem[];
}

export interface MatrixRow {
  capability: string;
  coverage: string[];
}

export interface LicenseWarning {
  severity: "high" | "medium" | "info" | string;
  title: string;
  detail: string;
  repos: string[];
}

export interface ProductIdea {
  id: string;
  name: string;
  tagline: string;
  target_audience: string;
  value_proposition: string;
  repo_contributions: string[];
  difficulty: string;
  potential: string;
}

export interface FusionResult {
  repos: RepoSnapshot[];
  repo_analyses: RepoAnalysis[];
  feature_matrix: MatrixRow[];
  similarity_notes: string;
  license_warnings: LicenseWarning[];
  ideas: ProductIdea[];
  cost_usd?: number | null;
}

export interface SavedRepo {
  id: string;
  full_name: string;
  url: string;
  description: string;
  language: string;
  stars: number;
  license: string;
  collection: string;
  summary_json: string;
  updated_at: string;
}

export interface SavedFusion {
  id: string;
  title: string;
  repo_names: string[];
  result_json: string;
  prd_markdown: string;
  created_at: string;
}

export interface FusionProgress {
  stage: "github" | "ai" | "done" | string;
  current: number;
  total: number;
  label: string;
}
