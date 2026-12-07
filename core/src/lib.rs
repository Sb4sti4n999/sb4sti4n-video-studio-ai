//! Núcleo de sb4sti4n Video Studio AI.
//!
//! Este crate contiene la lógica independiente de Tauri: modelos, validación,
//! persistencia SQLite, configuración, registro de proveedores e interfaces
//! para el pipeline local y el futuro worker de Google Colab.
//!
//! Regla de seguridad de la Fase 1: aquí no se almacenan ni se aceptan claves
//! de API. Los proveedores solo describen dónde se guardarán (llavero del
//! sistema operativo) y su estado actual (`not_configured`).

pub mod error;
pub mod models;
pub mod pipeline;
pub mod providers;
pub mod storage;

pub use error::{Result, StudioError};
