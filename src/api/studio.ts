import { invoke } from "@tauri-apps/api/core";

import type {
  AppStatus,
  NewProjectInput,
  PipelineStatus,
  Project,
  ProviderDescriptor,
  StorageInfo,
  StudioCommandError,
} from "../types";

function normalizeError(error: unknown): StudioCommandError {
  if (
    typeof error === "object" &&
    error !== null &&
    "message" in error &&
    typeof (error as { message: unknown }).message === "string"
  ) {
    const candidate = error as { code?: unknown; message: string };
    return {
      code: typeof candidate.code === "string" ? candidate.code : "unknown_error",
      message: candidate.message,
    };
  }

  if (typeof error === "string") {
    return { code: "unknown_error", message: error };
  }

  return {
    code: "unknown_error",
    message: "La operación falló sin un mensaje disponible.",
  };
}

async function call<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw normalizeError(error);
  }
}

export function getAppStatus(): Promise<AppStatus> {
  return call<AppStatus>("get_app_status");
}

export function listProjects(): Promise<Project[]> {
  return call<Project[]>("list_projects");
}

export function createProject(input: NewProjectInput): Promise<Project> {
  return call<Project>("create_project", { input });
}

export function getProject(id: string): Promise<Project> {
  return call<Project>("get_project", { id });
}

export function getStorageInfo(): Promise<StorageInfo> {
  return call<StorageInfo>("get_storage_info");
}

export function getPipelineStatus(): Promise<PipelineStatus> {
  return call<PipelineStatus>("get_pipeline_status");
}

export function listProviders(): Promise<ProviderDescriptor[]> {
  return call<ProviderDescriptor[]>("list_providers");
}

export function isCommandError(value: unknown): value is StudioCommandError {
  return (
    typeof value === "object" &&
    value !== null &&
    "code" in value &&
    "message" in value
  );
}
