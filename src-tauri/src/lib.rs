mod commands;
mod error;
mod state;

use tauri::Manager;

use state::AppState;

/// Punto de entrada de la aplicación Tauri.
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let state = AppState::initialize(data_dir)?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_status,
            commands::list_projects,
            commands::create_project,
            commands::get_project,
            commands::get_storage_info,
            commands::list_providers,
            commands::get_pipeline_status,
        ])
        .run(tauri::generate_context!())
        .expect("error al ejecutar sb4sti4n Video Studio AI");
}
