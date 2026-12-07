use serde::{Deserialize, Serialize};

use crate::error::{Result, StudioError};
use crate::models::now_rfc3339;

/// Longitud máxima del nombre de un proyecto (caracteres Unicode).
pub const PROJECT_NAME_MAX_CHARS: usize = 80;
/// Longitud máxima de la descripción (caracteres Unicode).
pub const PROJECT_DESCRIPTION_MAX_CHARS: usize = 2_000;

/// Estado del ciclo de vida de un proyecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Draft,
    Active,
    Archived,
}

impl ProjectStatus {
    pub const ALL: [Self; 3] = [Self::Draft, Self::Active, Self::Archived];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Archived => "archived",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "draft" => Some(Self::Draft),
            "active" => Some(Self::Active),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }
}

/// Proyecto tal como se devuelve desde SQLite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    pub created_at: String,
    pub updated_at: String,
    pub status: ProjectStatus,
}

/// Entrada sin validar recibida desde la interfaz.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewProjectInput {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
}

/// Entrada validada lista para persistir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedProject {
    pub name: String,
    pub description: String,
}

impl NewProjectInput {
    /// Valida y normaliza la entrada.
    ///
    /// Reglas:
    /// - El nombre se recorta y debe tener entre 1 y 80 caracteres.
    /// - Se rechazan caracteres de control y separadores de ruta para evitar
    ///   nombres ambiguos cuando en fases futuras se deriven carpetas.
    /// - La descripción es opcional, se recorta y admite saltos de línea/tab.
    /// - No se aceptan cadenas con NUL.
    pub fn validate(&self) -> Result<ValidatedProject> {
        let name = self.name.trim();

        if name.is_empty() {
            return Err(StudioError::validation(
                "El nombre del proyecto no puede estar vacío.",
            ));
        }

        let name_len = name.chars().count();
        if name_len > PROJECT_NAME_MAX_CHARS {
            return Err(StudioError::validation(format!(
                "El nombre no puede superar los {PROJECT_NAME_MAX_CHARS} caracteres."
            )));
        }

        if name == "." || name == ".." {
            return Err(StudioError::validation(
                "El nombre del proyecto no es válido.",
            ));
        }

        if name
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\' | '\0'))
        {
            return Err(StudioError::validation(
                "El nombre contiene caracteres no permitidos (controles o separadores de ruta).",
            ));
        }

        let description = self
            .description
            .as_deref()
            .unwrap_or_default()
            .trim()
            .to_string();

        let description_len = description.chars().count();
        if description_len > PROJECT_DESCRIPTION_MAX_CHARS {
            return Err(StudioError::validation(format!(
                "La descripción no puede superar los {PROJECT_DESCRIPTION_MAX_CHARS} caracteres."
            )));
        }

        if description
            .chars()
            .any(|c| c == '\0' || (c.is_control() && !matches!(c, '\n' | '\r' | '\t')))
        {
            return Err(StudioError::validation(
                "La descripción contiene caracteres de control no permitidos.",
            ));
        }

        Ok(ValidatedProject {
            name: name.to_string(),
            description,
        })
    }
}

/// Construye un proyecto nuevo con identificador y fechas UTC.
pub(crate) fn build_project(validated: ValidatedProject) -> Project {
    let now = now_rfc3339();
    Project {
        id: uuid::Uuid::new_v4().to_string(),
        name: validated.name,
        description: validated.description,
        created_at: now.clone(),
        updated_at: now,
        status: ProjectStatus::Draft,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(name: &str, description: Option<&str>) -> NewProjectInput {
        NewProjectInput {
            name: name.to_string(),
            description: description.map(str::to_string),
        }
    }

    #[test]
    fn acepta_nombre_normal_y_recorta_espacios() {
        let validated = input("  Documental Neón  ", Some("  Pieza piloto  "))
            .validate()
            .expect("entrada válida");
        assert_eq!(validated.name, "Documental Neón");
        assert_eq!(validated.description, "Pieza piloto");
    }

    #[test]
    fn rechaza_nombre_vacio() {
        let error = input("   ", None).validate().unwrap_err();
        assert_eq!(error.code(), "validation_error");
    }

    #[test]
    fn rechaza_nombre_demasiado_largo() {
        let name = "a".repeat(PROJECT_NAME_MAX_CHARS + 1);
        assert!(input(&name, None).validate().is_err());
    }

    #[test]
    fn rechaza_separadores_de_ruta_y_controles() {
        assert!(input("proyecto/../otro", None).validate().is_err());
        assert!(input("proyecto\\otro", None).validate().is_err());
        assert!(input("linea\nnueva", None).validate().is_err());
        assert!(input("nulo\0byte", None).validate().is_err());
    }

    #[test]
    fn rechaza_descripcion_demasiado_larga() {
        let description = "x".repeat(PROJECT_DESCRIPTION_MAX_CHARS + 1);
        assert!(input("Proyecto", Some(&description)).validate().is_err());
    }

    #[test]
    fn descripcion_admite_saltos_de_linea() {
        let validated = input("Proyecto", Some("Línea 1\nLínea 2\tfinal")).validate();
        assert!(validated.is_ok());
    }

    #[test]
    fn estados_se_serializan_en_snake_case() {
        let json = serde_json::to_string(&ProjectStatus::Draft).unwrap();
        assert_eq!(json, "\"draft\"");
        assert_eq!(
            ProjectStatus::parse("archived"),
            Some(ProjectStatus::Archived)
        );
        assert_eq!(ProjectStatus::parse("otro"), None);
    }
}
