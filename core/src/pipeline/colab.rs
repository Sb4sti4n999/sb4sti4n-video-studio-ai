use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::models::job::JobKind;

/// Estado del worker de Google Colab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerState {
    /// No hay worker ni credenciales configuradas (estado real de la Fase 1).
    NotConfigured,
    Offline,
    Connecting,
    Ready,
    Busy,
    Error,
}

/// Estado honesto del worker remoto.
///
/// `cuda_available` es `None` mientras no se haya verificado. La integración
/// futura deberá ejecutar una comprobación explícita de CUDA antes de enviar
/// cualquier modelo; no se asumirá GPU disponible.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerStatus {
    pub state: WorkerState,
    pub cuda_available: Option<bool>,
    pub gpu_name: Option<String>,
    pub driver_version: Option<String>,
    pub active_jobs: u32,
    pub last_seen_at: Option<String>,
    pub message: String,
}

impl WorkerStatus {
    /// Estado de Fase 1: integración no configurada, sin afirmar nada sobre GPU.
    pub fn not_configured() -> Self {
        Self {
            state: WorkerState::NotConfigured,
            cuda_available: None,
            gpu_name: None,
            driver_version: None,
            active_jobs: 0,
            last_seen_at: None,
            message:
                "Worker de Google Colab no configurado. La verificación de CUDA se implementará en la Fase 3."
                    .to_string(),
        }
    }
}

/// Tipo de artefacto que produce un trabajo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    Video,
    Image,
    Audio,
    Subtitle,
    Archive,
    Metadata,
}

/// Petición de trabajo remoto.
///
/// No incluye tokens, URLs de túnel ni credenciales: el transporte autenticado
/// es responsable de la sesión. `parameters` contiene únicamente parámetros
/// públicos del modelo (resolución, pasos, semilla, etc.).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteJobRequest {
    pub request_id: String,
    pub project_id: String,
    pub provider_id: String,
    pub model_id: String,
    pub kind: JobKind,
    pub prompt: String,
    #[serde(default)]
    pub parameters: serde_json::Value,
    pub expected_artifacts: Vec<ArtifactKind>,
}

/// Acuse de recepción del worker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteJobReceipt {
    pub remote_job_id: String,
    pub worker_session_id: String,
    pub accepted_at: String,
}

/// Artefacto remoto disponible para descarga.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteArtifact {
    pub kind: ArtifactKind,
    pub file_name: String,
    pub size_bytes: Option<u64>,
    pub checksum_sha256: Option<String>,
}

/// Estado de un trabajo remoto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteJobStatus {
    pub remote_job_id: String,
    pub state: JobKindState,
    pub progress: u8,
    pub message: Option<String>,
    pub updated_at: String,
    pub artifacts: Vec<RemoteArtifact>,
}

/// Estado simplificado del ciclo de vida remoto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobKindState {
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

/// Resultado de una descarga verificada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadedArtifact {
    pub local_path: String,
    pub size_bytes: u64,
    pub checksum_sha256: Option<String>,
}

/// Transporte autenticado hacia el worker de Colab.
///
/// La Fase 3 implementará esta interfaz (HTTPS + autenticación, sin túneles
/// públicos inseguros). La descarga debe escribir únicamente dentro de las
/// carpetas gestionadas por la aplicación y verificar checksum cuando exista.
#[async_trait::async_trait]
pub trait ColabTransport: Send + Sync {
    /// Comprueba disponibilidad y CUDA; nunca asume GPU.
    async fn worker_status(&self) -> Result<WorkerStatus>;

    /// Envía un trabajo y devuelve su identificador remoto.
    async fn submit(&self, request: &RemoteJobRequest) -> Result<RemoteJobReceipt>;

    /// Consulta el progreso de un trabajo.
    async fn job_status(&self, remote_job_id: &str) -> Result<RemoteJobStatus>;

    /// Descarga un artefacto a una ruta local controlada.
    async fn download_artifact(
        &self,
        remote_job_id: &str,
        artifact: &RemoteArtifact,
        destination: &Path,
    ) -> Result<DownloadedArtifact>;

    /// Reintenta la sesión tras una caída de red.
    async fn reconnect(&self) -> Result<WorkerStatus>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estado_inicial_no_asume_gpu_ni_configuracion() {
        let status = WorkerStatus::not_configured();
        assert_eq!(status.state, WorkerState::NotConfigured);
        assert_eq!(status.cuda_available, None);
        assert_eq!(status.active_jobs, 0);
        assert!(status.last_seen_at.is_none());
    }

    #[test]
    fn peticion_remota_no_contiene_campos_de_secretos() {
        let request = RemoteJobRequest {
            request_id: "req-1".into(),
            project_id: "proj-1".into(),
            provider_id: "wan".into(),
            model_id: "wan-2.2".into(),
            kind: JobKind::Generation,
            prompt: "prueba".into(),
            parameters: serde_json::json!({ "resolution": "720p" }),
            expected_artifacts: vec![ArtifactKind::Video],
        };
        let json = serde_json::to_string(&request).unwrap().to_lowercase();
        assert!(!json.contains("token"));
        assert!(!json.contains("api_key"));
        assert!(!json.contains("secret"));
    }
}
