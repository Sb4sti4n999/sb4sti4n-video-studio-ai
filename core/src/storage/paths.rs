use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Result, StudioError};

/// Rutas gestionadas por la aplicación.
///
/// Todo el contenido generado vive bajo el directorio de datos de la app; la
/// interfaz nunca elige rutas arbitrarias del sistema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    pub root: PathBuf,
    pub database: PathBuf,
    pub media: PathBuf,
    pub exports: PathBuf,
    pub cache: PathBuf,
    pub config: PathBuf,
}

impl AppPaths {
    /// Construye y crea el árbol de directorios.
    pub fn initialize(root: PathBuf) -> Result<Self> {
        if !root.is_absolute() {
            return Err(StudioError::validation(
                "El directorio de datos debe ser una ruta absoluta.",
            ));
        }

        if root
            .components()
            .any(|component| matches!(component, Component::ParentDir))
        {
            return Err(StudioError::validation(
                "La ruta de datos no puede contener '..'.",
            ));
        }

        let paths = Self {
            database: root.join("studio.db"),
            media: root.join("media"),
            exports: root.join("exports"),
            cache: root.join("cache"),
            config: root.join("config.json"),
            root,
        };

        for directory in [&paths.root, &paths.media, &paths.exports, &paths.cache] {
            std::fs::create_dir_all(directory)?;
        }

        Ok(paths)
    }
}

/// Uso real del almacenamiento de la aplicación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageInfo {
    pub data_dir: String,
    pub database_path: String,
    pub database_bytes: u64,
    pub media_bytes: u64,
    pub exports_bytes: u64,
    pub cache_bytes: u64,
    pub app_data_bytes: u64,
    pub available_bytes: u64,
    pub total_bytes: u64,
}

impl StorageInfo {
    pub fn collect(paths: &AppPaths) -> Result<Self> {
        let available_bytes = fs2::available_space(&paths.root)?;
        let total_bytes = fs2::total_space(&paths.root)?;

        Ok(Self {
            data_dir: paths.root.display().to_string(),
            database_path: paths.database.display().to_string(),
            database_bytes: file_size(&paths.database),
            media_bytes: directory_size(&paths.media),
            exports_bytes: directory_size(&paths.exports),
            cache_bytes: directory_size(&paths.cache),
            app_data_bytes: directory_size(&paths.root),
            available_bytes,
            total_bytes,
        })
    }
}

fn file_size(path: &Path) -> u64 {
    std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0)
}

/// Tamaño recursivo sin seguir enlaces simbólicos.
///
/// Los errores de lectura se ignoran deliberadamente para que un archivo
/// bloqueado no impida mostrar el panel de almacenamiento.
pub fn directory_size(path: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };

    entries
        .flatten()
        .map(|entry| {
            let Ok(file_type) = entry.file_type() else {
                return 0;
            };
            if file_type.is_symlink() {
                return 0;
            }
            if file_type.is_dir() {
                directory_size(&entry.path())
            } else if file_type.is_file() {
                entry.metadata().map(|meta| meta.len()).unwrap_or(0)
            } else {
                0
            }
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crea_estructura_de_directorios() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("app-data");
        let paths = AppPaths::initialize(root.clone()).unwrap();
        assert!(paths.media.is_dir());
        assert!(paths.exports.is_dir());
        assert!(paths.cache.is_dir());
        assert!(paths.database.starts_with(&root));
    }

    #[test]
    fn rechaza_rutas_relativas() {
        let error = AppPaths::initialize(PathBuf::from("datos")).unwrap_err();
        assert_eq!(error.code(), "validation_error");
    }

    #[test]
    fn calcula_tamano_de_directorio() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::write(temp.path().join("a.bin"), vec![0u8; 128]).unwrap();
        assert_eq!(directory_size(temp.path()), 128);
    }
}
