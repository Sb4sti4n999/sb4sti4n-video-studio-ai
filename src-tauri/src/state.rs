use std::sync::RwLock;
use std::time::Instant;

use studio_core::models::now_rfc3339;
use studio_core::storage::{AppConfig, AppPaths, Database};
use studio_core::Result;

/// Estado compartido y seguro de la aplicación.
///
/// `Database` solo guarda la ruta y abre conexiones por operación, por lo que
/// es `Send + Sync`. La configuración se protege con `RwLock`.
pub struct AppState {
    pub paths: AppPaths,
    pub database: Database,
    pub config: RwLock<AppConfig>,
    pub started_at: Instant,
    pub started_at_rfc3339: String,
}

impl AppState {
    pub fn initialize(root: std::path::PathBuf) -> Result<Self> {
        let paths = AppPaths::initialize(root)?;
        let config_store = studio_core::storage::config::ConfigStore::new(paths.config.clone());
        let config = config_store.load_or_create()?;

        let database = Database::new(paths.database.clone());
        database.initialize()?;

        // Abrir una vez el estado garantiza que la UI no arranca con una base
        // de datos inaccesible o corrupta.
        database.status()?;

        Ok(Self {
            paths,
            database,
            config: RwLock::new(config),
            started_at: Instant::now(),
            started_at_rfc3339: now_rfc3339(),
        })
    }

    pub fn config_snapshot(&self) -> AppConfig {
        match self.config.read() {
            Ok(config) => config.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    pub fn uptime_seconds(&self) -> u64 {
        self.started_at.elapsed().as_secs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use studio_core::models::project::NewProjectInput;

    #[test]
    fn inicializa_estado_con_directorios_configuracion_y_base() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("app-data");
        let state = AppState::initialize(root.clone()).unwrap();

        assert!(state.paths.media.is_dir());
        assert!(state.paths.exports.is_dir());
        assert!(state.paths.cache.is_dir());
        assert!(state.paths.config.is_file());
        assert!(state.paths.database.is_file());
        assert_eq!(state.config_snapshot().theme, "amoled");
        assert_eq!(state.database.count_projects().unwrap(), 0);
        assert!(state.paths.root.starts_with(&root));
    }

    #[test]
    fn crea_proyecto_desde_el_mismo_estado_de_la_aplicacion() {
        let temp = tempfile::tempdir().unwrap();
        let state = AppState::initialize(temp.path().join("app-data")).unwrap();

        let project = state
            .database
            .create_project(NewProjectInput {
                name: "Proyecto de prueba".to_string(),
                description: Some("Integración Tauri".to_string()),
            })
            .unwrap();

        assert_eq!(project.name, "Proyecto de prueba");
        assert_eq!(state.database.list_projects().unwrap().len(), 1);
        assert_eq!(state.database.status().unwrap().project_count, 1);
    }

    #[test]
    fn reabrir_el_estado_conserva_proyectos() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("app-data");

        {
            let state = AppState::initialize(root.clone()).unwrap();
            state
                .database
                .create_project(NewProjectInput {
                    name: "Persistente".to_string(),
                    description: None,
                })
                .unwrap();
        }

        let reopened = AppState::initialize(root).unwrap();
        assert_eq!(reopened.database.count_projects().unwrap(), 1);
    }
}
