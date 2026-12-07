//! Persistencia y rutas de datos.

pub mod config;
pub mod database;
pub mod paths;

pub use config::AppConfig;
pub use database::{Database, DbStatus, PipelineSummary};
pub use paths::{AppPaths, StorageInfo};
