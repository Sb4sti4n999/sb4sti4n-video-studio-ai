use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Result, StudioError};
use crate::models::now_rfc3339;

/// Versión del esquema de configuración.
pub const CONFIG_SCHEMA_VERSION: u32 = 1;

/// Configuración no sensible de la aplicación.
///
/// No contiene claves de API, tokens ni credenciales. La configuración de
/// proveedores se limitará en fases futuras a referencias al llavero del SO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub schema_version: u32,
    pub theme: String,
    pub locale: String,
    pub created_at: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_VERSION,
            theme: "amoled".to_string(),
            locale: "es".to_string(),
            created_at: now_rfc3339(),
        }
    }
}

impl AppConfig {
    /// Valida valores admitidos antes de persistir o usar la configuración.
    pub fn validate(&self) -> Result<()> {
        if self.schema_version == 0 || self.schema_version > CONFIG_SCHEMA_VERSION {
            return Err(StudioError::Config(format!(
                "Versión de configuración no soportada: {}.",
                self.schema_version
            )));
        }
        if self.theme != "amoled" {
            return Err(StudioError::Config(format!(
                "Tema no soportado: {}.",
                self.theme
            )));
        }
        if self.locale != "es" {
            return Err(StudioError::Config(format!(
                "Idioma no soportado: {}.",
                self.locale
            )));
        }
        Ok(())
    }
}

/// Lector/escritor de `config.json` con escritura atómica.
#[derive(Debug, Clone)]
pub struct ConfigStore {
    path: PathBuf,
}

impl ConfigStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Carga la configuración o crea una por defecto si no existe.
    pub fn load_or_create(&self) -> Result<AppConfig> {
        if !self.path.exists() {
            let config = AppConfig::default();
            self.save(&config)?;
            return Ok(config);
        }

        let raw = std::fs::read_to_string(&self.path).map_err(|error| {
            StudioError::Config(format!("No se pudo leer config.json: {error}"))
        })?;
        let config: AppConfig = serde_json::from_str(&raw)
            .map_err(|error| StudioError::Config(format!("config.json no es válido: {error}")))?;
        config.validate()?;
        Ok(config)
    }

    /// Guarda de forma atómica: archivo temporal + rename.
    pub fn save(&self, config: &AppConfig) -> Result<()> {
        config.validate()?;

        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let serialized = serde_json::to_string_pretty(config)?;
        let temp_path = self.path.with_extension("json.tmp");

        std::fs::write(&temp_path, serialized.as_bytes())?;
        restrict_permissions(&temp_path)?;
        std::fs::rename(&temp_path, &self.path)?;
        restrict_permissions(&self.path)?;

        Ok(())
    }
}

#[cfg(unix)]
fn restrict_permissions(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    Ok(())
}

#[cfg(not(unix))]
fn restrict_permissions(_path: &Path) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crea_configuracion_por_defecto() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("config.json"));
        let config = store.load_or_create().unwrap();
        assert_eq!(config.theme, "amoled");
        assert_eq!(config.locale, "es");
        assert!(store.path().exists());
    }

    #[test]
    fn persiste_y_recarga() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("config.json"));
        let mut config = AppConfig::default();
        config.locale = "es".into();
        store.save(&config).unwrap();
        let loaded = store.load_or_create().unwrap();
        assert_eq!(loaded, config);
    }

    #[test]
    fn rechaza_version_futura() {
        let temp = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(temp.path().join("config.json"));
        let mut config = AppConfig::default();
        config.schema_version = CONFIG_SCHEMA_VERSION + 1;
        assert!(store.save(&config).is_err());
    }
}
