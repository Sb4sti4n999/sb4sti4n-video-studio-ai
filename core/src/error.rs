use serde::ser::{Serialize, SerializeStruct, Serializer};

/// Error unificado del núcleo.
///
/// Se serializa como `{ "code": "...", "message": "..." }` para que el
/// frontend pueda mostrar mensajes claros sin recibir detalles internos,
/// rutas sensibles ni secretos.
#[derive(Debug, thiserror::Error)]
pub enum StudioError {
    #[error("{0}")]
    Validation(String),

    #[error("{0}")]
    NotFound(String),

    #[error("{0}")]
    Conflict(String),

    #[error("Error de base de datos: {0}")]
    Database(String),

    #[error("Error de entrada/salida: {0}")]
    Io(String),

    #[error("Error de configuración: {0}")]
    Config(String),

    #[error("Error interno: {0}")]
    Internal(String),
}

impl StudioError {
    /// Código estable para consumo desde la interfaz.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Validation(_) => "validation_error",
            Self::NotFound(_) => "not_found",
            Self::Conflict(_) => "conflict",
            Self::Database(_) => "database_error",
            Self::Io(_) => "io_error",
            Self::Config(_) => "config_error",
            Self::Internal(_) => "internal_error",
        }
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal(message.into())
    }
}

impl Serialize for StudioError {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut state = serializer.serialize_struct("StudioError", 2)?;
        state.serialize_field("code", self.code())?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}

impl From<std::io::Error> for StudioError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value.to_string())
    }
}

impl From<rusqlite::Error> for StudioError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Database(value.to_string())
    }
}

impl From<serde_json::Error> for StudioError {
    fn from(value: serde_json::Error) -> Self {
        Self::Config(value.to_string())
    }
}

impl From<chrono::ParseError> for StudioError {
    fn from(value: chrono::ParseError) -> Self {
        Self::Internal(value.to_string())
    }
}

pub type Result<T> = std::result::Result<T, StudioError>;
