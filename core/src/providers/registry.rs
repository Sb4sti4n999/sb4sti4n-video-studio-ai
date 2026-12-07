//! Utilidades de proveedores.
//!
//! Este módulo no realiza peticiones HTTP ni gestiona secretos. Expone el
//! registro de capacidades y los puntos de extensión que la Fase 2 implementará
//! con almacenamiento seguro en el llavero del sistema operativo.

pub use crate::models::provider::{
    builtin_providers, CredentialStrategy, ProviderCapability, ProviderDescriptor, ProviderKind,
    ProviderStatus,
};

/// Referencia opaca a una credencial almacenada fuera de la aplicación.
///
/// El valor real nunca viaja al frontend ni se persiste en SQLite. En la Fase 2
/// esta referencia se resolverá contra el llavero del sistema operativo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialRef(pub String);

/// Contrato mínimo que implementará cada proveedor en fases posteriores.
///
/// Se declara como trait para fijar la frontera arquitectónica, pero no se
/// proporciona ninguna implementación en la Fase 1.
#[async_trait::async_trait]
pub trait ProviderClient: Send + Sync {
    fn descriptor(&self) -> &ProviderDescriptor;

    /// Comprueba si la credencial existe en el almacén seguro.
    /// No devuelve el secreto.
    async fn credential_status(&self) -> crate::error::Result<bool>;

    /// Verificación de conectividad previa al uso. Se implementará en Fase 2.
    async fn health_check(&self) -> crate::error::Result<()>;
}
