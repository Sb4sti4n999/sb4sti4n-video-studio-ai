use serde::Serialize;
use studio_core::StudioError;

/// Error de comando seguro para el frontend.
#[derive(Debug, Clone, Serialize)]
pub struct CommandError {
    pub code: String,
    pub message: String,
}

impl CommandError {
    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            code: "internal_error".to_string(),
            message: message.into(),
        }
    }
}

impl From<StudioError> for CommandError {
    fn from(value: StudioError) -> Self {
        Self {
            code: value.code().to_string(),
            message: value.to_string(),
        }
    }
}

impl From<tokio::task::JoinError> for CommandError {
    fn from(value: tokio::task::JoinError) -> Self {
        Self::internal(format!(
            "La tarea de base de datos terminó de forma inesperada: {value}"
        ))
    }
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for CommandError {}
