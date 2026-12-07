use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, ErrorCode, Row};
use serde::{Deserialize, Serialize};

use crate::error::{Result, StudioError};
use crate::models::job::{JobCounts, JobKind, JobStatus, JobSummary};
use crate::models::project::{build_project, NewProjectInput, Project, ProjectStatus};

/// Versión actual del esquema SQLite.
pub const SCHEMA_VERSION: u32 = 1;

const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS projects (
    id          TEXT PRIMARY KEY NOT NULL,
    name        TEXT NOT NULL COLLATE NOCASE,
    description TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    status      TEXT NOT NULL DEFAULT 'draft'
                CHECK (status IN ('draft', 'active', 'archived'))
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_projects_name_unique
    ON projects(name COLLATE NOCASE);
CREATE INDEX IF NOT EXISTS idx_projects_updated_at
    ON projects(updated_at DESC);

-- Tablas preparadas para fases posteriores. No se usan todavía.

CREATE TABLE IF NOT EXISTS videos (
    id          TEXT PRIMARY KEY NOT NULL,
    project_id  TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    title       TEXT NOT NULL,
    source_path TEXT,
    duration_ms INTEGER,
    width       INTEGER,
    height      INTEGER,
    status      TEXT NOT NULL DEFAULT 'draft',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_videos_project ON videos(project_id);

CREATE TABLE IF NOT EXISTS scripts (
    id          TEXT PRIMARY KEY NOT NULL,
    project_id  TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    title       TEXT NOT NULL,
    body        TEXT NOT NULL DEFAULT '',
    language    TEXT NOT NULL DEFAULT 'es',
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_scripts_project ON scripts(project_id);

CREATE TABLE IF NOT EXISTS generations (
    id            TEXT PRIMARY KEY NOT NULL,
    project_id    TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    provider_id   TEXT NOT NULL,
    model_id      TEXT NOT NULL,
    kind          TEXT NOT NULL,
    prompt        TEXT NOT NULL DEFAULT '',
    status        TEXT NOT NULL DEFAULT 'queued',
    output_path   TEXT,
    cost_estimate REAL,
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_generations_project ON generations(project_id);

-- `credential_ref` es una referencia opaca al llavero del SO.
-- Esta tabla NUNCA debe contener la clave real.
CREATE TABLE IF NOT EXISTS providers (
    id             TEXT PRIMARY KEY NOT NULL,
    kind           TEXT NOT NULL,
    display_name   TEXT NOT NULL,
    enabled        INTEGER NOT NULL DEFAULT 0,
    credential_ref TEXT,
    created_at     TEXT NOT NULL,
    updated_at     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS jobs (
    id            TEXT PRIMARY KEY NOT NULL,
    project_id    TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    kind          TEXT NOT NULL,
    status        TEXT NOT NULL DEFAULT 'queued'
                  CHECK (status IN ('queued', 'running', 'succeeded', 'failed', 'cancelled')),
    progress      INTEGER NOT NULL DEFAULT 0 CHECK (progress BETWEEN 0 AND 100),
    payload_json  TEXT NOT NULL DEFAULT '{}',
    error_message TEXT,
    remote_worker TEXT,
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL,
    started_at    TEXT,
    finished_at   TEXT
);
CREATE INDEX IF NOT EXISTS idx_jobs_project ON jobs(project_id);
CREATE INDEX IF NOT EXISTS idx_jobs_status ON jobs(status);
"#;

/// Acceso a SQLite.
///
/// Se abre una conexión por operación. Esto mantiene el tipo `Send + Sync`,
/// evita compartir `Connection` entre hilos y permite envolver cada consulta en
/// `spawn_blocking` desde Tauri.
#[derive(Debug, Clone)]
pub struct Database {
    path: PathBuf,
}

/// Estado real de la base de datos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DbStatus {
    pub path: String,
    pub connected: bool,
    pub schema_version: u32,
    pub project_count: u32,
    pub size_bytes: u64,
    pub journal_mode: String,
    pub integrity_ok: bool,
    pub integrity_message: Option<String>,
}

/// Resumen del pipeline local.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PipelineSummary {
    pub jobs: JobCounts,
    pub recent_jobs: Vec<JobSummary>,
}

impl Database {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn open(&self) -> Result<Connection> {
        let connection = Connection::open(&self.path)?;
        connection.busy_timeout(Duration::from_secs(5))?;
        connection.pragma_update(None, "foreign_keys", true)?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
        Ok(connection)
    }

    /// Crea el esquema y aplica migraciones pendientes.
    pub fn initialize(&self) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let connection = self.open()?;
        connection.query_row("PRAGMA journal_mode = WAL", [], |row| {
            row.get::<_, String>(0)
        })?;

        let current: u32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

        if current > SCHEMA_VERSION {
            return Err(StudioError::Database(format!(
                "La base de datos usa el esquema {current}, pero esta versión solo soporta {SCHEMA_VERSION}. Actualiza la aplicación."
            )));
        }

        if current == 0 {
            connection.execute_batch(SCHEMA_SQL)?;
            connection.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        }

        Ok(())
    }

    /// Comprueba el estado de la base de datos y devuelve métricas reales.
    pub fn status(&self) -> Result<DbStatus> {
        let connection = self.open()?;
        let schema_version: u32 =
            connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        let journal_mode: String =
            connection.query_row("PRAGMA journal_mode", [], |row| row.get(0))?;
        let project_count: u32 =
            connection.query_row("SELECT COUNT(*) FROM projects", [], |row| row.get(0))?;

        let (integrity_ok, integrity_message) = match connection.query_row(
            "PRAGMA quick_check(1)",
            [],
            |row| row.get::<_, String>(0),
        ) {
            Ok(result) if result.eq_ignore_ascii_case("ok") => (true, None),
            Ok(result) => (false, Some(result)),
            Err(error) => (false, Some(error.to_string())),
        };

        Ok(DbStatus {
            path: self.path.display().to_string(),
            connected: true,
            schema_version,
            project_count,
            size_bytes: database_size(&self.path),
            journal_mode,
            integrity_ok,
            integrity_message,
        })
    }

    /// Crea un proyecto validado y devuelve el registro persistido.
    pub fn create_project(&self, input: NewProjectInput) -> Result<Project> {
        let validated = input.validate()?;
        let project = build_project(validated);
        let connection = self.open()?;

        let result = connection.execute(
            "INSERT INTO projects (id, name, description, created_at, updated_at, status)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![
                project.id,
                project.name,
                project.description,
                project.created_at,
                project.updated_at,
                project.status.as_str(),
            ],
        );

        match result {
            Ok(_) => Ok(project),
            Err(error) if is_project_name_conflict(&error) => Err(StudioError::Conflict(
                "Ya existe un proyecto con ese nombre.".to_string(),
            )),
            Err(error) => Err(error.into()),
        }
    }

    /// Lista proyectos, los más recientes primero.
    pub fn list_projects(&self) -> Result<Vec<Project>> {
        let connection = self.open()?;
        let mut statement = connection.prepare(
            "SELECT id, name, description, created_at, updated_at, status
             FROM projects
             ORDER BY updated_at DESC, created_at DESC",
        )?;
        let rows = statement.query_map([], project_from_row)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into)
    }

    /// Lista los proyectos más recientes con un límite seguro.
    pub fn recent_projects(&self, limit: u32) -> Result<Vec<Project>> {
        let limit = i64::from(limit.clamp(1, 50));
        let connection = self.open()?;
        let mut statement = connection.prepare(
            "SELECT id, name, description, created_at, updated_at, status
             FROM projects
             ORDER BY updated_at DESC, created_at DESC
             LIMIT ?1",
        )?;
        let rows = statement.query_map([limit], project_from_row)?;
        rows.collect::<rusqlite::Result<Vec<_>>>()
            .map_err(Into::into)
    }

    pub fn get_project(&self, id: &str) -> Result<Project> {
        let connection = self.open()?;
        let mut statement = connection.prepare(
            "SELECT id, name, description, created_at, updated_at, status
             FROM projects WHERE id = ?1",
        )?;
        match statement.query_row([id], project_from_row) {
            Ok(project) => Ok(project),
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                Err(StudioError::NotFound("Proyecto no encontrado.".to_string()))
            }
            Err(error) => Err(error.into()),
        }
    }

    pub fn count_projects(&self) -> Result<u32> {
        let connection = self.open()?;
        let count = connection.query_row("SELECT COUNT(*) FROM projects", [], |row| row.get(0))?;
        Ok(count)
    }

    /// Contadores y últimos trabajos. La tabla está vacía en Fase 1.
    pub fn pipeline_summary(&self, recent_limit: u32) -> Result<PipelineSummary> {
        let recent_limit = i64::from(recent_limit.clamp(1, 50));
        let connection = self.open()?;

        let mut counts = JobCounts::default();
        {
            let mut statement =
                connection.prepare("SELECT status, COUNT(*) FROM jobs GROUP BY status")?;
            let rows = statement.query_map([], |row| {
                let status: String = row.get(0)?;
                let count: u32 = row.get(1)?;
                Ok((status, count))
            })?;

            for row in rows {
                let (status, count) = row?;
                counts.total = counts.total.saturating_add(count);
                match JobStatus::parse(&status) {
                    Some(JobStatus::Queued) => counts.queued = count,
                    Some(JobStatus::Running) => counts.running = count,
                    Some(JobStatus::Succeeded) => counts.succeeded = count,
                    Some(JobStatus::Failed) => counts.failed = count,
                    Some(JobStatus::Cancelled) => counts.cancelled = count,
                    None => {}
                }
            }
        }

        let mut statement = connection.prepare(
            "SELECT id, project_id, kind, status, progress, error_message, created_at, updated_at
             FROM jobs
             ORDER BY created_at DESC
             LIMIT ?1",
        )?;
        let rows = statement.query_map([recent_limit], job_from_row)?;
        let recent_jobs = rows
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(StudioError::from)?;

        Ok(PipelineSummary {
            jobs: counts,
            recent_jobs,
        })
    }
}

fn project_from_row(row: &Row<'_>) -> rusqlite::Result<Project> {
    let status_raw: String = row.get(5)?;
    let status = ProjectStatus::parse(&status_raw).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            5,
            rusqlite::types::Type::Text,
            format!("Estado de proyecto desconocido: {status_raw}").into(),
        )
    })?;

    Ok(Project {
        id: row.get(0)?,
        name: row.get(1)?,
        description: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
        status,
    })
}

fn job_from_row(row: &Row<'_>) -> rusqlite::Result<JobSummary> {
    let kind_raw: String = row.get(2)?;
    let status_raw: String = row.get(3)?;

    let conversion_error = |index: usize, message: String| {
        rusqlite::Error::FromSqlConversionFailure(
            index,
            rusqlite::types::Type::Text,
            message.into(),
        )
    };

    let kind = JobKind::parse(&kind_raw)
        .ok_or_else(|| conversion_error(2, format!("Tipo de trabajo desconocido: {kind_raw}")))?;
    let status = JobStatus::parse(&status_raw).ok_or_else(|| {
        conversion_error(3, format!("Estado de trabajo desconocido: {status_raw}"))
    })?;

    Ok(JobSummary {
        id: row.get(0)?,
        project_id: row.get(1)?,
        kind,
        status,
        progress: row.get(4)?,
        error_message: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

fn is_project_name_conflict(error: &rusqlite::Error) -> bool {
    matches!(
        error,
        rusqlite::Error::SqliteFailure(inner, Some(message))
            if inner.code == ErrorCode::ConstraintViolation
                && message.contains("projects.name")
    )
}

/// Tamaño de la base principal más WAL/SHM.
fn database_size(path: &Path) -> u64 {
    let mut total = std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
    for suffix in ["-wal", "-shm"] {
        let mut sidecar = path.as_os_str().to_owned();
        sidecar.push(suffix);
        total += std::fs::metadata(PathBuf::from(sidecar))
            .map(|meta| meta.len())
            .unwrap_or(0);
    }
    total
}
