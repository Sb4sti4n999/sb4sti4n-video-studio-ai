use std::process::Command;

use serde::Serialize;
use studio_core::models::job::{JobCounts, JobSummary};
use studio_core::models::project::{NewProjectInput, Project};
use studio_core::models::provider::ProviderDescriptor;
use studio_core::pipeline::WorkerStatus;
use studio_core::providers::builtin_providers;
use studio_core::storage::{AppConfig, DbStatus, PipelineSummary, StorageInfo};
use tauri::State;

use crate::error::CommandError;
use crate::state::AppState;

/// Ejecuta una operación bloqueante (SQLite, disco) fuera del hilo async.
async fn run_blocking<T, F>(operation: F) -> Result<T, CommandError>
where
    T: Send + 'static,
    F: FnOnce() -> studio_core::Result<T> + Send + 'static,
{
    tokio::task::spawn_blocking(operation)
        .await?
        .map_err(CommandError::from)
}

#[derive(Debug, Serialize)]
pub struct PlatformInfo {
    pub os: String,
    pub arch: String,
    pub family: String,
    pub distro: Option<String>,
    pub kernel: Option<String>,
    pub session_type: Option<String>,
    pub desktop: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ConfigSummary {
    pub schema_version: u32,
    pub theme: String,
    pub locale: String,
}

#[derive(Debug, Serialize)]
pub struct AppStatus {
    pub app_name: String,
    pub version: String,
    pub tauri_version: String,
    pub identifier: String,
    pub mode: String,
    pub platform: PlatformInfo,
    pub database: DbStatus,
    pub storage: StorageInfo,
    pub config: ConfigSummary,
    pub project_count: u32,
    pub started_at: String,
    pub uptime_seconds: u64,
    pub ffmpeg: ToolStatus,
}

#[derive(Debug, Clone, Serialize)]
pub struct ToolStatus {
    pub name: String,
    pub available: bool,
    pub version: Option<String>,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct PipelineStatus {
    pub jobs: JobCounts,
    pub recent_jobs: Vec<JobSummary>,
    pub worker: WorkerStatus,
    pub ffmpeg: ToolStatus,
}

/// Estado completo y real del sistema para el dashboard.
#[tauri::command]
pub async fn get_app_status(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<AppStatus, CommandError> {
    let database = state.database.clone();
    let paths = state.paths.clone();
    let config_snapshot: AppConfig = state.config_snapshot();
    let uptime_seconds = state.uptime_seconds();
    let started_at = state.started_at_rfc3339.clone();

    let database_status = run_blocking(move || database.status()).await?;
    let storage = run_blocking(move || StorageInfo::collect(&paths)).await?;
    let ffmpeg = run_blocking(|| Ok(detect_ffmpeg())).await?;

    let package = app.package_info();

    Ok(AppStatus {
        app_name: package.name.clone(),
        version: package.version.to_string(),
        tauri_version: tauri::VERSION.to_string(),
        identifier: app.config().identifier.clone(),
        mode: if cfg!(debug_assertions) {
            "development".to_string()
        } else {
            "release".to_string()
        },
        platform: collect_platform_info(),
        project_count: database_status.project_count,
        database: database_status,
        storage,
        config: ConfigSummary {
            schema_version: config_snapshot.schema_version,
            theme: config_snapshot.theme,
            locale: config_snapshot.locale,
        },
        started_at,
        uptime_seconds,
        ffmpeg,
    })
}

/// Proyectos reales guardados en SQLite.
#[tauri::command]
pub async fn list_projects(state: State<'_, AppState>) -> Result<Vec<Project>, CommandError> {
    let database = state.database.clone();
    run_blocking(move || database.list_projects()).await
}

/// Crea un proyecto validando nombre y descripción en el backend.
#[tauri::command]
pub async fn create_project(
    input: NewProjectInput,
    state: State<'_, AppState>,
) -> Result<Project, CommandError> {
    let database = state.database.clone();
    run_blocking(move || database.create_project(input)).await
}

/// Recupera un proyecto por identificador.
#[tauri::command]
pub async fn get_project(id: String, state: State<'_, AppState>) -> Result<Project, CommandError> {
    let database = state.database.clone();
    run_blocking(move || database.get_project(&id)).await
}

/// Uso real de disco y tamaño de la base de datos.
#[tauri::command]
pub async fn get_storage_info(state: State<'_, AppState>) -> Result<StorageInfo, CommandError> {
    let paths = state.paths.clone();
    run_blocking(move || StorageInfo::collect(&paths)).await
}

/// Registro estático de proveedores previstos. No realiza conexiones.
#[tauri::command]
pub fn list_providers() -> Vec<ProviderDescriptor> {
    builtin_providers()
}

/// Estado real del pipeline local y del worker remoto (aún no configurado).
#[tauri::command]
pub async fn get_pipeline_status(
    state: State<'_, AppState>,
) -> Result<PipelineStatus, CommandError> {
    let database = state.database.clone();
    let summary: PipelineSummary = run_blocking(move || database.pipeline_summary(20)).await?;
    let ffmpeg = run_blocking(|| Ok(detect_ffmpeg())).await?;

    Ok(PipelineStatus {
        jobs: summary.jobs,
        recent_jobs: summary.recent_jobs,
        worker: WorkerStatus::not_configured(),
        ffmpeg,
    })
}

fn collect_platform_info() -> PlatformInfo {
    PlatformInfo {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        family: std::env::consts::FAMILY.to_string(),
        distro: read_os_release_field("PRETTY_NAME"),
        kernel: std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty()),
        session_type: std::env::var("XDG_SESSION_TYPE").ok(),
        desktop: std::env::var("XDG_CURRENT_DESKTOP").ok(),
    }
}

fn read_os_release_field(field: &str) -> Option<String> {
    let content = std::fs::read_to_string("/etc/os-release").ok()?;
    content.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        if key.trim() != field {
            return None;
        }
        Some(value.trim().trim_matches('"').to_string())
    })
}

/// Comprueba FFmpeg con un comando fijo del backend.
///
/// La interfaz nunca puede elegir el binario ni argumentos arbitrarios.
fn detect_ffmpeg() -> ToolStatus {
    match Command::new("ffmpeg").arg("-version").output() {
        Ok(output) if output.status.success() => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let first_line = stdout.lines().next().unwrap_or_default();
            let version = first_line.split_whitespace().nth(2).map(str::to_string);

            ToolStatus {
                name: "FFmpeg".to_string(),
                available: true,
                version,
                message: "FFmpeg disponible para el pipeline local.".to_string(),
            }
        }
        Ok(_) => ToolStatus {
            name: "FFmpeg".to_string(),
            available: false,
            version: None,
            message: "FFmpeg respondió con un error.".to_string(),
        },
        Err(_) => ToolStatus {
            name: "FFmpeg".to_string(),
            available: false,
            version: None,
            message: "FFmpeg no está instalado o no está en PATH.".to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecta_la_plataforma_sin_panicos() {
        let platform = collect_platform_info();
        assert!(!platform.os.is_empty());
        assert!(!platform.arch.is_empty());
        assert!(!platform.family.is_empty());
    }

    #[test]
    fn detecta_ffmpeg_de_forma_consistente() {
        let status = detect_ffmpeg();
        assert_eq!(status.name, "FFmpeg");
        if status.available {
            assert!(status.version.is_some());
            assert!(status.message.contains("disponible"));
        } else {
            assert!(status.version.is_none());
        }
    }

    #[test]
    fn error_de_comando_serializa_sin_detalles_internos() {
        let error = CommandError::internal("fallo controlado");
        let json = serde_json::to_value(&error).unwrap();
        assert_eq!(json["code"], "internal_error");
        assert_eq!(json["message"], "fallo controlado");
    }
}
