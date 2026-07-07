use crate::config_io;
use crate::credentials;
use crate::db;
use crate::error::{AppError, AppResult};
use crate::health;
use crate::models::{
    CommandPreset, CommandPresetInput, CommandPreview, CommandRun, ConfigImportApplyResult,
    ConfigImportPreview, CredentialRefInput, CredentialRefResult, DomainItem, DomainItemInput,
    PaymentItem, PaymentItemInput, Project, ProjectFilter, ProjectHealthResult, ProjectInput,
    RemoteFileContent, RemoteFileEntry, RemoteWriteResult, Server, ServerConnectionTestResult,
    ServerInput,
};
use crate::presets::{self, CommandRuns};
use crate::remote_files;
use crate::ssh;
use crate::terminal::{self, TerminalSessions};
use rusqlite::Connection;
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, State};

pub struct AppState {
    db: Mutex<Connection>,
    db_path: PathBuf,
    pub(crate) terminal_sessions: TerminalSessions,
    pub(crate) command_runs: CommandRuns,
}

impl AppState {
    pub fn new(conn: Connection, db_path: PathBuf) -> Self {
        Self {
            db: Mutex::new(conn),
            db_path,
            terminal_sessions: Mutex::new(HashMap::new()),
            command_runs: Mutex::new(HashMap::new()),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppHealth {
    status: &'static str,
    version: &'static str,
    storage: &'static str,
}

#[tauri::command]
pub fn app_health(state: State<'_, AppState>) -> AppResult<AppHealth> {
    with_conn(state, |conn| {
        db::storage_ready(conn)?;

        Ok(AppHealth {
            status: "ok",
            version: env!("CARGO_PKG_VERSION"),
            storage: "sqlite-ready",
        })
    })
}

#[tauri::command]
pub fn projects_list(
    state: State<'_, AppState>,
    filter: Option<ProjectFilter>,
) -> AppResult<Vec<Project>> {
    with_conn(state, |conn| {
        db::list_projects(conn, filter.unwrap_or_default())
    })
}

#[tauri::command]
pub fn project_get(state: State<'_, AppState>, id: String) -> AppResult<Option<Project>> {
    with_conn(state, |conn| db::get_project(conn, &id))
}

#[tauri::command]
pub fn project_save(state: State<'_, AppState>, input: ProjectInput) -> AppResult<Project> {
    with_conn(state, |conn| db::save_project(conn, input))
}

#[tauri::command]
pub fn project_delete(state: State<'_, AppState>, id: String) -> AppResult<()> {
    with_conn(state, |conn| db::delete_project(conn, &id))
}

#[tauri::command]
pub fn servers_list(state: State<'_, AppState>) -> AppResult<Vec<Server>> {
    with_conn(state, db::list_servers)
}

#[tauri::command]
pub fn server_save(state: State<'_, AppState>, input: ServerInput) -> AppResult<Server> {
    with_conn(state, |conn| db::save_server(conn, input))
}

#[tauri::command]
pub fn server_delete(state: State<'_, AppState>, id: String) -> AppResult<()> {
    with_conn(state, |conn| db::delete_server(conn, &id))
}

#[tauri::command]
pub fn domains_list(
    state: State<'_, AppState>,
    project_id: Option<String>,
) -> AppResult<Vec<DomainItem>> {
    with_conn(state, |conn| match project_id.and_then(|id| {
        let trimmed = id.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    }) {
        Some(project_id) => db::list_domains_for_project(conn, &project_id),
        None => db::list_domains(conn),
    })
}

#[tauri::command]
pub fn domain_save(state: State<'_, AppState>, input: DomainItemInput) -> AppResult<DomainItem> {
    with_conn(state, |conn| db::save_domain_item(conn, input))
}

#[tauri::command]
pub fn domain_delete(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let id = require_text("domain id", id)?;

    with_conn(state, |conn| db::delete_domain_item(conn, &id))
}

#[tauri::command]
pub fn payments_list(
    state: State<'_, AppState>,
    project_id: Option<String>,
) -> AppResult<Vec<PaymentItem>> {
    with_conn(state, |conn| match project_id.and_then(|id| {
        let trimmed = id.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    }) {
        Some(project_id) => {
            let project = db::get_project(conn, &project_id)?
                .ok_or_else(|| AppError::not_found("project", &project_id))?;

            db::list_payments_for_project(conn, &project_id, &project.server_id)
        }
        None => db::list_payments(conn),
    })
}

#[tauri::command]
pub fn payment_save(
    state: State<'_, AppState>,
    input: PaymentItemInput,
) -> AppResult<PaymentItem> {
    with_conn(state, |conn| db::save_payment_item(conn, input))
}

#[tauri::command]
pub fn payment_delete(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let id = require_text("payment id", id)?;

    with_conn(state, |conn| db::delete_payment_item(conn, &id))
}

#[tauri::command]
pub fn server_accept_fingerprint(
    state: State<'_, AppState>,
    id: String,
    fingerprint: String,
) -> AppResult<Server> {
    let id = require_text("server id", id)?;
    let fingerprint = require_text("fingerprint", fingerprint)?;

    with_conn(state, |conn| {
        db::save_server_fingerprint(conn, &id, &fingerprint)?;
        db::get_server(conn, &id)?.ok_or_else(|| AppError::not_found("server", &id))
    })
}

#[tauri::command]
pub fn credentials_save_ref(input: CredentialRefInput) -> AppResult<CredentialRefResult> {
    credentials::save_ref(input)
}

#[tauri::command]
pub fn credentials_delete_ref(id: String) -> AppResult<CredentialRefResult> {
    credentials::delete_ref(id)
}

#[tauri::command]
pub fn credentials_has_ref(id: String) -> AppResult<bool> {
    credentials::has_ref(&id)
}

#[tauri::command]
pub async fn server_test_connection(
    state: State<'_, AppState>,
    id: Option<String>,
    input: Option<ServerInput>,
) -> AppResult<ServerConnectionTestResult> {
    let db_path = state.db_path.clone();

    run_db_task(db_path, move |conn| ssh::test_connection(&conn, id, input)).await
}

#[tauri::command]
pub async fn health_run_project_check(
    state: State<'_, AppState>,
    project_id: String,
) -> AppResult<ProjectHealthResult> {
    let project_id = require_text("project id", project_id)?;
    let db_path = state.db_path.clone();

    run_db_task(db_path, move |conn| health::run_project_check(&conn, &project_id)).await
}

#[tauri::command]
pub async fn health_run_all_checks(
    state: State<'_, AppState>,
) -> AppResult<Vec<ProjectHealthResult>> {
    let db_path = state.db_path.clone();

    run_db_task(db_path, move |conn| health::run_all_checks(&conn)).await
}

#[tauri::command]
pub fn health_get_latest(
    state: State<'_, AppState>,
    project_id: String,
) -> AppResult<Option<ProjectHealthResult>> {
    let project_id = require_text("project id", project_id)?;

    with_conn(state, |conn| health::latest(conn, &project_id))
}

#[tauri::command]
pub async fn remote_list_dir(
    state: State<'_, AppState>,
    project_id: String,
    path: Option<String>,
) -> AppResult<Vec<RemoteFileEntry>> {
    let project_id = require_text("project id", project_id)?;
    let db_path = state.db_path.clone();

    run_db_task(db_path, move |conn| {
        remote_files::list_dir(&conn, &project_id, path)
    })
    .await
}

#[tauri::command]
pub async fn remote_read_file(
    state: State<'_, AppState>,
    project_id: String,
    path: String,
) -> AppResult<RemoteFileContent> {
    let project_id = require_text("project id", project_id)?;
    let path = require_text("path", path)?;
    let db_path = state.db_path.clone();

    run_db_task(db_path, move |conn| {
        remote_files::read_file(&conn, &project_id, path)
    })
    .await
}

#[tauri::command]
pub async fn remote_write_file(
    state: State<'_, AppState>,
    project_id: String,
    path: String,
    content: String,
    expected_version: Option<String>,
) -> AppResult<RemoteWriteResult> {
    let project_id = require_text("project id", project_id)?;
    let path = require_text("path", path)?;
    let db_path = state.db_path.clone();

    run_db_task(db_path, move |conn| {
        remote_files::write_file(&conn, &project_id, path, content, expected_version)
    })
    .await
}

#[tauri::command]
pub fn terminal_open(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    cols: Option<u32>,
    rows: Option<u32>,
) -> AppResult<crate::models::TerminalSessionInfo> {
    let project_id = require_text("project id", project_id)?;

    with_conn(state, |conn| {
        terminal::open(app, conn, &project_id, cols, rows)
    })
}

#[tauri::command]
pub fn terminal_write(
    state: State<'_, AppState>,
    session_id: String,
    data: String,
) -> AppResult<()> {
    let session_id = require_text("session id", session_id)?;

    terminal::write(&state.terminal_sessions, &session_id, data)
}

#[tauri::command]
pub fn terminal_resize(
    state: State<'_, AppState>,
    session_id: String,
    cols: u32,
    rows: u32,
) -> AppResult<()> {
    let session_id = require_text("session id", session_id)?;

    terminal::resize(&state.terminal_sessions, &session_id, cols, rows)
}

#[tauri::command]
pub fn terminal_close(state: State<'_, AppState>, session_id: String) -> AppResult<()> {
    let session_id = require_text("session id", session_id)?;

    terminal::close(&state.terminal_sessions, &session_id)
}

#[tauri::command]
pub fn presets_list(
    state: State<'_, AppState>,
    project_id: Option<String>,
) -> AppResult<Vec<CommandPreset>> {
    with_conn(state, |conn| presets::list(conn, project_id))
}

#[tauri::command]
pub fn preset_save(
    state: State<'_, AppState>,
    input: CommandPresetInput,
) -> AppResult<CommandPreset> {
    with_conn(state, |conn| presets::save(conn, input))
}

#[tauri::command]
pub fn preset_delete(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let id = require_text("preset id", id)?;

    with_conn(state, |conn| presets::delete(conn, &id))
}

#[tauri::command]
pub fn preset_preview(
    state: State<'_, AppState>,
    project_id: String,
    preset_id: String,
) -> AppResult<CommandPreview> {
    let project_id = require_text("project id", project_id)?;
    let preset_id = require_text("preset id", preset_id)?;

    with_conn(state, |conn| {
        presets::preview(conn, &project_id, &preset_id)
    })
}

#[tauri::command]
pub fn preset_run(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    preset_id: String,
) -> AppResult<CommandRun> {
    let project_id = require_text("project id", project_id)?;
    let preset_id = require_text("preset id", preset_id)?;

    with_conn(state, |conn| {
        presets::run(app, conn, &project_id, &preset_id)
    })
}

#[tauri::command]
pub fn command_runs_list(
    state: State<'_, AppState>,
    project_id: String,
) -> AppResult<Vec<CommandRun>> {
    let project_id = require_text("project id", project_id)?;

    with_conn(state, |conn| presets::list_runs(conn, &project_id))
}

#[tauri::command]
pub fn command_run_cancel(state: State<'_, AppState>, run_id: String) -> AppResult<()> {
    let run_id = require_text("run id", run_id)?;

    presets::cancel(&state.command_runs, &run_id)
}

#[tauri::command]
pub fn config_export_yaml(state: State<'_, AppState>) -> AppResult<String> {
    with_conn(state, config_io::export_yaml)
}

#[tauri::command]
pub fn config_import_yaml_preview(
    state: State<'_, AppState>,
    yaml: String,
) -> AppResult<ConfigImportPreview> {
    with_conn(state, |conn| config_io::preview_import(conn, &yaml))
}

#[tauri::command]
pub fn config_import_yaml_apply(
    app: AppHandle,
    state: State<'_, AppState>,
    import_plan: ConfigImportPreview,
) -> AppResult<ConfigImportApplyResult> {
    let backup_path = db::backup_database(&app)?;
    let mut result = with_conn(state, |conn| config_io::apply_import(conn, import_plan))?;
    result.backup_path = Some(backup_path);

    Ok(result)
}

fn with_conn<T>(
    state: State<'_, AppState>,
    action: impl FnOnce(&Connection) -> AppResult<T>,
) -> AppResult<T> {
    let conn = state
        .db
        .lock()
        .map_err(|_| AppError::new("db_lock_error", "Database lock was poisoned"))?;

    action(&conn)
}

async fn run_db_task<T>(
    db_path: PathBuf,
    action: impl FnOnce(Connection) -> AppResult<T> + Send + 'static,
) -> AppResult<T>
where
    T: Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || {
        let conn = db::open_existing(&db_path)?;

        action(conn)
    })
    .await
    .map_err(|error| AppError::new("task_join_error", error.to_string()))?
}

fn require_text(field: &str, value: String) -> AppResult<String> {
    let value = value.trim().to_string();

    if value.is_empty() {
        Err(AppError::validation(format!("{field} is required")))
    } else {
        Ok(value)
    }
}
