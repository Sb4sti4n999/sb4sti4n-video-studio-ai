use studio_core::models::project::NewProjectInput;
use studio_core::storage::Database;

fn test_database() -> (tempfile::TempDir, Database) {
    let temp = tempfile::tempdir().expect("tempdir");
    let database = Database::new(temp.path().join("nested").join("studio.db"));
    database.initialize().expect("inicializar base de datos");
    (temp, database)
}

fn new_project(name: &str, description: Option<&str>) -> NewProjectInput {
    NewProjectInput {
        name: name.to_string(),
        description: description.map(str::to_string),
    }
}

#[test]
fn inicializa_esquema_y_estado() {
    let (_temp, database) = test_database();
    let status = database.status().expect("estado");

    assert!(status.connected);
    assert_eq!(status.schema_version, 1);
    assert_eq!(status.project_count, 0);
    assert_eq!(status.journal_mode.to_lowercase(), "wal");
    assert!(status.integrity_ok);
    assert!(status.path.ends_with("studio.db"));
}

#[test]
fn crea_y_lista_proyectos_reales() {
    let (_temp, database) = test_database();

    let created = database
        .create_project(new_project("Documental Neón", Some("Piloto")))
        .expect("crear");

    assert_eq!(created.name, "Documental Neón");
    assert_eq!(created.description, "Piloto");
    assert_eq!(created.status.as_str(), "draft");
    assert_eq!(created.id.len(), 36);

    let projects = database.list_projects().expect("listar");
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0], created);
    assert_eq!(database.count_projects().unwrap(), 1);

    let fetched = database.get_project(&created.id).expect("obtener");
    assert_eq!(fetched, created);
}

#[test]
fn rechaza_nombres_duplicados_sin_distinguir_mayusculas() {
    let (_temp, database) = test_database();
    database
        .create_project(new_project("Proyecto Alfa", None))
        .unwrap();

    let error = database
        .create_project(new_project("proyecto alfa", None))
        .expect_err("debe rechazar duplicado");

    assert_eq!(error.code(), "conflict");
    assert_eq!(database.count_projects().unwrap(), 1);
}

#[test]
fn no_persiste_entradas_invalidas() {
    let (_temp, database) = test_database();

    let error = database
        .create_project(new_project("   ", None))
        .expect_err("nombre vacío");
    assert_eq!(error.code(), "validation_error");

    let error = database
        .create_project(new_project("../escape", None))
        .expect_err("ruta no permitida");
    assert_eq!(error.code(), "validation_error");

    assert_eq!(database.count_projects().unwrap(), 0);
}

#[test]
fn proyecto_inexistente_devuelve_not_found() {
    let (_temp, database) = test_database();
    let error = database.get_project("no-existe").unwrap_err();
    assert_eq!(error.code(), "not_found");
}

#[test]
fn pipeline_vacio_en_fase_1() {
    let (_temp, database) = test_database();
    let summary = database.pipeline_summary(10).unwrap();
    assert_eq!(summary.jobs.total, 0);
    assert!(summary.recent_jobs.is_empty());
}

#[test]
fn esquema_contiene_tablas_futuras_y_sin_columnas_de_secretos() {
    let (temp, _database) = test_database();
    let connection =
        rusqlite::Connection::open(temp.path().join("nested").join("studio.db")).expect("abrir");

    let mut statement = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap();
    let tables: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();

    for expected in [
        "projects",
        "videos",
        "scripts",
        "generations",
        "providers",
        "jobs",
    ] {
        assert!(
            tables.iter().any(|table| table == expected),
            "falta {expected}"
        );
    }

    let mut provider_columns = connection.prepare("PRAGMA table_info(providers)").unwrap();
    let columns: Vec<String> = provider_columns
        .query_map([], |row| row.get::<_, String>(1))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();

    assert!(columns.iter().any(|column| column == "credential_ref"));
    for forbidden in ["api_key", "apikey", "secret", "token"] {
        assert!(
            !columns.iter().any(|column| column == forbidden),
            "columna prohibida {forbidden}"
        );
    }
}

#[test]
fn reabrir_base_conserva_datos_y_version() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("studio.db");

    {
        let database = Database::new(&path);
        database.initialize().unwrap();
        database
            .create_project(new_project("Persistente", None))
            .unwrap();
    }

    let reopened = Database::new(&path);
    reopened.initialize().unwrap();
    assert_eq!(reopened.count_projects().unwrap(), 1);
    assert_eq!(reopened.status().unwrap().schema_version, 1);
}
