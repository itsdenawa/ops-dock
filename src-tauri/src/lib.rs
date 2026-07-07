mod commands;
mod config_io;
mod credentials;
mod db;
mod error;
mod health;
mod models;
mod presets;
mod remote_files;
mod security;
mod ssh;
mod terminal;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let db_path =
                db::database_path(app.handle()).map_err(Box::<dyn std::error::Error>::from)?;
            let conn = db::open(app.handle()).map_err(Box::<dyn std::error::Error>::from)?;
            app.manage(commands::AppState::new(conn, db_path));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_health,
            commands::projects_list,
            commands::project_get,
            commands::project_save,
            commands::project_delete,
            commands::servers_list,
            commands::server_save,
            commands::server_delete,
            commands::domains_list,
            commands::domain_save,
            commands::domain_delete,
            commands::payments_list,
            commands::payment_save,
            commands::payment_delete,
            commands::server_accept_fingerprint,
            commands::credentials_save_ref,
            commands::credentials_delete_ref,
            commands::credentials_has_ref,
            commands::server_test_connection,
            commands::health_run_project_check,
            commands::health_run_all_checks,
            commands::health_get_latest,
            commands::remote_list_dir,
            commands::remote_read_file,
            commands::remote_write_file,
            commands::terminal_open,
            commands::terminal_write,
            commands::terminal_resize,
            commands::terminal_close,
            commands::presets_list,
            commands::preset_save,
            commands::preset_delete,
            commands::preset_preview,
            commands::preset_run,
            commands::command_runs_list,
            commands::command_run_cancel,
            commands::config_export_yaml,
            commands::config_import_yaml_preview,
            commands::config_import_yaml_apply
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
