export type ProjectStatus = "draft" | "active" | "archived";

export interface Project {
  id: string;
  name: string;
  description: string;
  created_at: string;
  updated_at: string;
  status: ProjectStatus;
}

export interface NewProjectInput {
  name: string;
  description?: string | null;
}

export interface DbStatus {
  path: string;
  connected: boolean;
  schema_version: number;
  project_count: number;
  size_bytes: number;
  journal_mode: string;
  integrity_ok: boolean;
  integrity_message: string | null;
}

export interface StorageInfo {
  data_dir: string;
  database_path: string;
  database_bytes: number;
  media_bytes: number;
  exports_bytes: number;
  cache_bytes: number;
  app_data_bytes: number;
  available_bytes: number;
  total_bytes: number;
}

export interface PlatformInfo {
  os: string;
  arch: string;
  family: string;
  distro: string | null;
  kernel: string | null;
  session_type: string | null;
  desktop: string | null;
}

export interface ConfigSummary {
  schema_version: number;
  theme: string;
  locale: string;
}

export interface ToolStatus {
  name: string;
  available: boolean;
  version: string | null;
  message: string;
}

export interface AppStatus {
  app_name: string;
  version: string;
  tauri_version: string;
  identifier: string;
  mode: "development" | "release";
  platform: PlatformInfo;
  database: DbStatus;
  storage: StorageInfo;
  config: ConfigSummary;
  project_count: number;
  started_at: string;
  uptime_seconds: number;
  ffmpeg: ToolStatus;
}

export type JobKind =
  | "generation"
  | "export"
  | "transcode"
  | "analysis"
  | "upload";

export type JobStatus =
  | "queued"
  | "running"
  | "succeeded"
  | "failed"
  | "cancelled";

export interface JobSummary {
  id: string;
  project_id: string;
  kind: JobKind;
  status: JobStatus;
  progress: number;
  error_message: string | null;
  created_at: string;
  updated_at: string;
}

export interface JobCounts {
  queued: number;
  running: number;
  succeeded: number;
  failed: number;
  cancelled: number;
  total: number;
}

export type WorkerState =
  | "not_configured"
  | "offline"
  | "connecting"
  | "ready"
  | "busy"
  | "error";

export interface WorkerStatus {
  state: WorkerState;
  cuda_available: boolean | null;
  gpu_name: string | null;
  driver_version: string | null;
  active_jobs: number;
  last_seen_at: string | null;
  message: string;
}

export interface PipelineStatus {
  jobs: JobCounts;
  recent_jobs: JobSummary[];
  worker: WorkerStatus;
  ffmpeg: ToolStatus;
}

export type ProviderCapability =
  | "script_generation"
  | "image_generation"
  | "text_to_video"
  | "image_to_video"
  | "text_to_speech"
  | "speech_to_text"
  | "upscale";

export type ProviderStatus = "not_configured" | "configured" | "disabled";

export interface ProviderDescriptor {
  id: string;
  display_name: string;
  kind: string;
  capabilities: ProviderCapability[];
  status: ProviderStatus;
  credential_strategy: string;
  integration_phase: number;
  documentation_url: string;
  notes: string;
}

export interface StudioCommandError {
  code: string;
  message: string;
}

export type ViewId =
  | "dashboard"
  | "projects"
  | "pipeline"
  | "storage"
  | "providers"
  | "modules";
