//! Modelos de dominio compartidos por el backend y el frontend.

pub mod job;
pub mod project;
pub mod provider;

use chrono::{SecondsFormat, Utc};

/// Marca temporal UTC en RFC 3339 con milisegundos.
pub fn now_rfc3339() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}
