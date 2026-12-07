//! Utilidades de proveedores.
//!
//! Este módulo no realiza peticiones HTTP ni gestiona secretos. Expone el
//! registro de capacidades y los puntos de extensión que la Fase 2 implementará
//! con almacenamiento seguro en el llavero del sistema operativo.

pub mod registry;

pub use registry::{builtin_providers, CredentialRef, ProviderClient};
