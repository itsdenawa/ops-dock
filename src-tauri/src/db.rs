use crate::error::{AppError, AppResult};
use crate::models::{
    CommandPreset, CommandPresetInput, CommandRun, DomainItem, DomainItemInput, PaymentItem,
    PaymentItemInput, Project, ProjectFilter, ProjectHealthResult, ProjectInput, Server,
    ServerInput,
};
use crate::security;
use rusqlite::types::Type;
use rusqlite::{params, Connection, OptionalExtension, Row};
use std::fs;
use std::path::Path;
use tauri::{AppHandle, Manager};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use uuid::Uuid;

const PROJECT_SELECT: &str = "
    SELECT id, name, environment, server_id, remote_path, repo_url, health_url,
           status, tags_json, notes, created_at, updated_at
    FROM projects
";

const SERVER_SELECT: &str = "
    SELECT id, name, host, port, ssh_user, auth_method, key_path, credential_ref,
           fingerprint, notes, last_successful_check_at, created_at, updated_at
    FROM servers
";

const DOMAIN_SELECT: &str = "
    SELECT id, project_id, hostname, ssl_expires_at, registrar, payment_item_id
    FROM domain_items
";

const PAYMENT_SELECT: &str = "
    SELECT id, project_id, server_id, name, item_type, due_date, amount,
           currency, provider, notes
    FROM payment_items
";

const COMMAND_PRESET_SELECT: &str = "
    SELECT id, name, scope, project_id, command_template, working_directory,
           timeout_seconds, confirmation_required, created_at, updated_at
    FROM command_presets
";

const COMMAND_RUN_SELECT: &str = "
    SELECT id, project_id, preset_id, command_preview, started_at, finished_at,
           exit_code, status, output_tail
    FROM command_runs
";

pub fn open(app: &AppHandle) -> AppResult<Connection> {
    let database_path = database_path(app)?;
    let conn = open_path(&database_path)?;

    seed_demo_data(&conn)?;

    Ok(conn)
}

pub fn open_existing(path: impl AsRef<Path>) -> AppResult<Connection> {
    open_path(path.as_ref())
}

fn open_path(path: &Path) -> AppResult<Connection> {
    let conn = Connection::open(path)?;
    configure(&conn)?;
    migrate(&conn)?;

    Ok(conn)
}

pub fn backup_database(app: &AppHandle) -> AppResult<String> {
    let source = database_path(app)?;
    let backup_dir = app.path().app_data_dir()?.join("backups");
    fs::create_dir_all(&backup_dir)?;

    let backup_path = backup_dir.join(format!(
        "ops-dock-{}.sqlite3",
        OffsetDateTime::now_utc().unix_timestamp()
    ));

    fs::copy(&source, &backup_path)?;

    Ok(backup_path.to_string_lossy().to_string())
}

pub fn database_path(app: &AppHandle) -> AppResult<std::path::PathBuf> {
    let app_data_dir = app.path().app_data_dir()?;
    fs::create_dir_all(&app_data_dir)?;

    Ok(app_data_dir.join("ops-dock.sqlite3"))
}

#[cfg(test)]
pub fn open_in_memory() -> AppResult<Connection> {
    let conn = Connection::open_in_memory()?;
    configure(&conn)?;
    migrate(&conn)?;

    Ok(conn)
}

pub fn migrate(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS app_meta (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS servers (
            id TEXT PRIMARY KEY NOT NULL,
            name TEXT NOT NULL,
            host TEXT NOT NULL,
            port INTEGER NOT NULL DEFAULT 22,
            ssh_user TEXT NOT NULL,
            auth_method TEXT NOT NULL,
            key_path TEXT,
            credential_ref TEXT,
            fingerprint TEXT,
            notes TEXT,
            last_successful_check_at TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS projects (
            id TEXT PRIMARY KEY NOT NULL,
            name TEXT NOT NULL,
            environment TEXT NOT NULL,
            server_id TEXT NOT NULL,
            remote_path TEXT NOT NULL,
            repo_url TEXT,
            health_url TEXT,
            status TEXT NOT NULL,
            tags_json TEXT NOT NULL DEFAULT '[]',
            notes TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY(server_id) REFERENCES servers(id) ON DELETE RESTRICT
        );

        CREATE INDEX IF NOT EXISTS idx_projects_server_id ON projects(server_id);
        CREATE INDEX IF NOT EXISTS idx_projects_status ON projects(status);

        CREATE TABLE IF NOT EXISTS health_checks (
            project_id TEXT PRIMARY KEY NOT NULL,
            status TEXT NOT NULL,
            summary TEXT NOT NULL,
            details_json TEXT NOT NULL,
            checked_at TEXT NOT NULL,
            FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS payment_items (
            id TEXT PRIMARY KEY NOT NULL,
            project_id TEXT,
            server_id TEXT,
            name TEXT NOT NULL,
            item_type TEXT NOT NULL,
            due_date TEXT NOT NULL,
            amount REAL,
            currency TEXT,
            provider TEXT,
            notes TEXT,
            FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE,
            FOREIGN KEY(server_id) REFERENCES servers(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS domain_items (
            id TEXT PRIMARY KEY NOT NULL,
            project_id TEXT NOT NULL,
            hostname TEXT NOT NULL,
            ssl_expires_at TEXT,
            registrar TEXT,
            payment_item_id TEXT,
            FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE,
            FOREIGN KEY(payment_item_id) REFERENCES payment_items(id) ON DELETE SET NULL
        );

        CREATE INDEX IF NOT EXISTS idx_payment_items_project_id ON payment_items(project_id);
        CREATE INDEX IF NOT EXISTS idx_payment_items_server_id ON payment_items(server_id);
        CREATE INDEX IF NOT EXISTS idx_payment_items_due_date ON payment_items(due_date);
        CREATE INDEX IF NOT EXISTS idx_domain_items_project_id ON domain_items(project_id);

        CREATE TABLE IF NOT EXISTS command_presets (
            id TEXT PRIMARY KEY NOT NULL,
            name TEXT NOT NULL,
            scope TEXT NOT NULL,
            project_id TEXT,
            command_template TEXT NOT NULL,
            working_directory TEXT,
            timeout_seconds INTEGER,
            confirmation_required INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS command_runs (
            id TEXT PRIMARY KEY NOT NULL,
            project_id TEXT NOT NULL,
            preset_id TEXT,
            command_preview TEXT NOT NULL,
            started_at TEXT NOT NULL,
            finished_at TEXT,
            exit_code INTEGER,
            status TEXT NOT NULL,
            output_tail TEXT,
            FOREIGN KEY(project_id) REFERENCES projects(id) ON DELETE CASCADE,
            FOREIGN KEY(preset_id) REFERENCES command_presets(id) ON DELETE SET NULL
        );

        CREATE INDEX IF NOT EXISTS idx_command_presets_project_id
            ON command_presets(project_id);
        CREATE INDEX IF NOT EXISTS idx_command_runs_project_id
            ON command_runs(project_id, started_at DESC);
        CREATE INDEX IF NOT EXISTS idx_command_runs_status ON command_runs(status);
        ",
    )?;
    ensure_servers_key_path(conn)?;

    Ok(())
}

pub fn list_projects(conn: &Connection, filter: ProjectFilter) -> AppResult<Vec<Project>> {
    let mut stmt = conn.prepare(&format!("{PROJECT_SELECT} ORDER BY name COLLATE NOCASE"))?;
    let rows = stmt.query_map([], row_to_project)?;
    let mut projects = rows.collect::<Result<Vec<_>, _>>()?;

    projects.retain(|project| project_matches_filter(project, &filter));

    Ok(projects)
}

pub fn get_project(conn: &Connection, id: &str) -> AppResult<Option<Project>> {
    conn.query_row(
        &format!("{PROJECT_SELECT} WHERE id = ?1"),
        params![id],
        row_to_project,
    )
    .optional()
    .map_err(AppError::from)
}

pub fn save_project(conn: &Connection, input: ProjectInput) -> AppResult<Project> {
    let id = normalize_id(input.id);
    let name = require_text("project name", input.name)?;
    let environment = require_text("environment", input.environment)?;
    let server_id = require_text("server", input.server_id)?;
    let remote_path = require_text("remote path", input.remote_path)?;
    let repo_url = optional_text(input.repo_url);
    let health_url = optional_text(input.health_url);
    let status = normalize_status(input.status)?;
    let tags = normalize_tags(input.tags);
    let tags_json = serde_json::to_string(&tags)?;
    let notes = optional_text(input.notes);
    let now = now_rfc3339()?;

    if get_server(conn, &server_id)?.is_none() {
        return Err(AppError::not_found("server", &server_id));
    }

    let created_at = conn
        .query_row(
            "SELECT created_at FROM projects WHERE id = ?1",
            params![id],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        .unwrap_or_else(|| now.clone());

    conn.execute(
        "
        INSERT INTO projects (
            id, name, environment, server_id, remote_path, repo_url, health_url,
            status, tags_json, notes, created_at, updated_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
        ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            environment = excluded.environment,
            server_id = excluded.server_id,
            remote_path = excluded.remote_path,
            repo_url = excluded.repo_url,
            health_url = excluded.health_url,
            status = excluded.status,
            tags_json = excluded.tags_json,
            notes = excluded.notes,
            updated_at = excluded.updated_at
        ",
        params![
            id,
            name,
            environment,
            server_id,
            remote_path,
            repo_url,
            health_url,
            status,
            tags_json,
            notes,
            created_at,
            now
        ],
    )?;

    get_project(conn, &id)?.ok_or_else(|| AppError::not_found("project", &id))
}

pub fn delete_project(conn: &Connection, id: &str) -> AppResult<()> {
    let changed = conn.execute("DELETE FROM projects WHERE id = ?1", params![id])?;

    if changed == 0 {
        return Err(AppError::not_found("project", id));
    }

    Ok(())
}

pub fn list_servers(conn: &Connection) -> AppResult<Vec<Server>> {
    let mut stmt = conn.prepare(&format!("{SERVER_SELECT} ORDER BY name COLLATE NOCASE"))?;
    let rows = stmt.query_map([], row_to_server)?;

    rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
}

pub fn get_server(conn: &Connection, id: &str) -> AppResult<Option<Server>> {
    conn.query_row(
        &format!("{SERVER_SELECT} WHERE id = ?1"),
        params![id],
        row_to_server,
    )
    .optional()
    .map_err(AppError::from)
}

pub fn list_domains_for_project(conn: &Connection, project_id: &str) -> AppResult<Vec<DomainItem>> {
    let mut stmt = conn.prepare(&format!(
        "{DOMAIN_SELECT} WHERE project_id = ?1 ORDER BY hostname COLLATE NOCASE"
    ))?;
    let rows = stmt.query_map(params![project_id], row_to_domain_item)?;

    rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
}

pub fn list_domains(conn: &Connection) -> AppResult<Vec<DomainItem>> {
    let mut stmt = conn.prepare(&format!("{DOMAIN_SELECT} ORDER BY hostname COLLATE NOCASE"))?;
    let rows = stmt.query_map([], row_to_domain_item)?;

    rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
}

pub fn list_payments_for_project(
    conn: &Connection,
    project_id: &str,
    server_id: &str,
) -> AppResult<Vec<PaymentItem>> {
    let mut stmt = conn.prepare(&format!(
        "{PAYMENT_SELECT}
         WHERE project_id = ?1 OR server_id = ?2
         ORDER BY due_date, name COLLATE NOCASE"
    ))?;
    let rows = stmt.query_map(params![project_id, server_id], row_to_payment_item)?;

    rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
}

pub fn list_payments(conn: &Connection) -> AppResult<Vec<PaymentItem>> {
    let mut stmt = conn.prepare(&format!(
        "{PAYMENT_SELECT} ORDER BY due_date, name COLLATE NOCASE"
    ))?;
    let rows = stmt.query_map([], row_to_payment_item)?;

    rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
}

pub fn save_server(conn: &Connection, input: ServerInput) -> AppResult<Server> {
    let id = normalize_id(input.id);
    let name = require_text("server name", input.name)?;
    let host = require_text("host", input.host)?;
    let port = normalize_port(input.port)?;
    let user = require_text("SSH user", input.user)?;
    let auth_method = normalize_auth_method(input.auth_method)?;
    let key_path = optional_text(input.key_path);
    let credential_ref = optional_text(input.credential_ref);
    let fingerprint = optional_text(input.fingerprint);
    let notes = optional_text(input.notes);
    let now = now_rfc3339()?;

    let created_at = conn
        .query_row(
            "SELECT created_at FROM servers WHERE id = ?1",
            params![id],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        .unwrap_or_else(|| now.clone());

    conn.execute(
        "
        INSERT INTO servers (
            id, name, host, port, ssh_user, auth_method, key_path, credential_ref,
            fingerprint, notes, created_at, updated_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
        ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            host = excluded.host,
            port = excluded.port,
            ssh_user = excluded.ssh_user,
            auth_method = excluded.auth_method,
            key_path = excluded.key_path,
            credential_ref = excluded.credential_ref,
            fingerprint = excluded.fingerprint,
            notes = excluded.notes,
            updated_at = excluded.updated_at
        ",
        params![
            id,
            name,
            host,
            port,
            user,
            auth_method,
            key_path,
            credential_ref,
            fingerprint,
            notes,
            created_at,
            now
        ],
    )?;

    get_server(conn, &id)?.ok_or_else(|| AppError::not_found("server", &id))
}

pub fn delete_server(conn: &Connection, id: &str) -> AppResult<()> {
    let linked_projects: i64 = conn.query_row(
        "SELECT COUNT(*) FROM projects WHERE server_id = ?1",
        params![id],
        |row| row.get(0),
    )?;

    if linked_projects > 0 {
        return Err(AppError::new(
            "server_in_use",
            "Server has linked projects and cannot be deleted",
        ));
    }

    let changed = conn.execute("DELETE FROM servers WHERE id = ?1", params![id])?;

    if changed == 0 {
        return Err(AppError::not_found("server", id));
    }

    Ok(())
}

pub fn mark_server_check_success(conn: &Connection, id: &str, checked_at: &str) -> AppResult<()> {
    conn.execute(
        "
        UPDATE servers
        SET last_successful_check_at = ?2,
            updated_at = ?2
        WHERE id = ?1
        ",
        params![id, checked_at],
    )?;

    Ok(())
}

pub fn save_server_fingerprint(conn: &Connection, id: &str, fingerprint: &str) -> AppResult<()> {
    let now = now_rfc3339()?;

    let changed = conn.execute(
        "
        UPDATE servers
        SET fingerprint = ?2,
            updated_at = ?3
        WHERE id = ?1
        ",
        params![id, fingerprint, now],
    )?;

    if changed == 0 {
        return Err(AppError::not_found("server", id));
    }

    Ok(())
}

pub fn save_project_health_result(
    conn: &Connection,
    result: &ProjectHealthResult,
) -> AppResult<()> {
    let details_json = serde_json::to_string(result)?;

    conn.execute(
        "
        INSERT INTO health_checks (project_id, status, summary, details_json, checked_at)
        VALUES (?1, ?2, ?3, ?4, ?5)
        ON CONFLICT(project_id) DO UPDATE SET
            status = excluded.status,
            summary = excluded.summary,
            details_json = excluded.details_json,
            checked_at = excluded.checked_at
        ",
        params![
            result.project_id,
            result.status,
            result.summary,
            details_json,
            result.checked_at
        ],
    )?;

    update_project_status(conn, &result.project_id, &result.status, &result.checked_at)
}

pub fn save_payment_item(conn: &Connection, input: PaymentItemInput) -> AppResult<PaymentItem> {
    let id = normalize_id(input.id);
    let project_id = optional_text(input.project_id);
    let server_id = optional_text(input.server_id);
    let name = require_text("payment name", input.name)?;
    let item_type = normalize_payment_type(input.item_type)?;
    let due_date = require_text("payment due date", input.due_date)?;
    let currency = optional_text(input.currency);
    let provider = optional_text(input.provider);
    let notes = optional_text(input.notes);

    if let Some(project_id) = project_id.as_deref() {
        if get_project(conn, project_id)?.is_none() {
            return Err(AppError::not_found("project", project_id));
        }
    }

    if let Some(server_id) = server_id.as_deref() {
        if get_server(conn, server_id)?.is_none() {
            return Err(AppError::not_found("server", server_id));
        }
    }

    conn.execute(
        "
        INSERT INTO payment_items (
            id, project_id, server_id, name, item_type, due_date, amount,
            currency, provider, notes
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
        ON CONFLICT(id) DO UPDATE SET
            project_id = excluded.project_id,
            server_id = excluded.server_id,
            name = excluded.name,
            item_type = excluded.item_type,
            due_date = excluded.due_date,
            amount = excluded.amount,
            currency = excluded.currency,
            provider = excluded.provider,
            notes = excluded.notes
        ",
        params![
            id,
            project_id,
            server_id,
            name,
            item_type,
            due_date,
            input.amount,
            currency,
            provider,
            notes
        ],
    )?;

    get_payment_item(conn, &id)?.ok_or_else(|| AppError::not_found("payment", &id))
}

pub fn get_payment_item(conn: &Connection, id: &str) -> AppResult<Option<PaymentItem>> {
    conn.query_row(
        &format!("{PAYMENT_SELECT} WHERE id = ?1"),
        params![id],
        row_to_payment_item,
    )
    .optional()
    .map_err(AppError::from)
}

pub fn delete_payment_item(conn: &Connection, id: &str) -> AppResult<()> {
    let changed = conn.execute("DELETE FROM payment_items WHERE id = ?1", params![id])?;

    if changed == 0 {
        return Err(AppError::not_found("payment", id));
    }

    Ok(())
}

pub fn save_domain_item(conn: &Connection, input: DomainItemInput) -> AppResult<DomainItem> {
    let id = normalize_id(input.id);
    let project_id = require_text("domain project", input.project_id)?;
    let hostname = require_text("domain hostname", input.hostname)?;
    let ssl_expires_at = optional_text(input.ssl_expires_at);
    let registrar = optional_text(input.registrar);
    let payment_item_id = optional_text(input.payment_item_id);

    if get_project(conn, &project_id)?.is_none() {
        return Err(AppError::not_found("project", &project_id));
    }

    if let Some(payment_item_id) = payment_item_id.as_deref() {
        if get_payment_item(conn, payment_item_id)?.is_none() {
            return Err(AppError::not_found("payment", payment_item_id));
        }
    }

    conn.execute(
        "
        INSERT INTO domain_items (
            id, project_id, hostname, ssl_expires_at, registrar, payment_item_id
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6)
        ON CONFLICT(id) DO UPDATE SET
            project_id = excluded.project_id,
            hostname = excluded.hostname,
            ssl_expires_at = excluded.ssl_expires_at,
            registrar = excluded.registrar,
            payment_item_id = excluded.payment_item_id
        ",
        params![
            id,
            project_id,
            hostname,
            ssl_expires_at,
            registrar,
            payment_item_id
        ],
    )?;

    get_domain_item(conn, &id)?.ok_or_else(|| AppError::not_found("domain", &id))
}

pub fn get_domain_item(conn: &Connection, id: &str) -> AppResult<Option<DomainItem>> {
    conn.query_row(
        &format!("{DOMAIN_SELECT} WHERE id = ?1"),
        params![id],
        row_to_domain_item,
    )
    .optional()
    .map_err(AppError::from)
}

pub fn delete_domain_item(conn: &Connection, id: &str) -> AppResult<()> {
    let changed = conn.execute("DELETE FROM domain_items WHERE id = ?1", params![id])?;

    if changed == 0 {
        return Err(AppError::not_found("domain", id));
    }

    Ok(())
}

pub fn get_project_health_result(
    conn: &Connection,
    project_id: &str,
) -> AppResult<Option<ProjectHealthResult>> {
    conn.query_row(
        "SELECT details_json FROM health_checks WHERE project_id = ?1",
        params![project_id],
        |row| row.get::<_, String>(0),
    )
    .optional()?
    .map(|json| serde_json::from_str(&json).map_err(AppError::from))
    .transpose()
}

pub fn list_command_presets(
    conn: &Connection,
    project_id: Option<String>,
) -> AppResult<Vec<CommandPreset>> {
    match optional_text(project_id) {
        Some(project_id) => {
            let mut stmt = conn.prepare(&format!(
                "{COMMAND_PRESET_SELECT}
                 WHERE scope = 'global' OR project_id = ?1
                 ORDER BY scope, name COLLATE NOCASE"
            ))?;
            let rows = stmt.query_map(params![project_id], row_to_command_preset)?;

            rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
        }
        None => {
            let mut stmt = conn.prepare(&format!(
                "{COMMAND_PRESET_SELECT} ORDER BY scope, name COLLATE NOCASE"
            ))?;
            let rows = stmt.query_map([], row_to_command_preset)?;

            rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
        }
    }
}

pub fn get_command_preset(conn: &Connection, id: &str) -> AppResult<Option<CommandPreset>> {
    conn.query_row(
        &format!("{COMMAND_PRESET_SELECT} WHERE id = ?1"),
        params![id],
        row_to_command_preset,
    )
    .optional()
    .map_err(AppError::from)
}

pub fn save_command_preset(
    conn: &Connection,
    input: CommandPresetInput,
) -> AppResult<CommandPreset> {
    let id = normalize_id(input.id);
    let name = require_text("preset name", input.name)?;
    let scope = normalize_preset_scope(input.scope)?;
    let mut project_id = optional_text(input.project_id);
    let command_template = require_text("command template", input.command_template)?;
    let working_directory = optional_text(input.working_directory);
    let timeout_seconds = normalize_timeout(input.timeout_seconds)?;
    let confirmation_required = input.confirmation_required;
    let now = now_rfc3339()?;

    if scope == "project" {
        let required_project_id = project_id
            .clone()
            .ok_or_else(|| AppError::validation("Project scope requires a project"))?;

        if get_project(conn, &required_project_id)?.is_none() {
            return Err(AppError::not_found("project", &required_project_id));
        }
    } else {
        project_id = None;
    }

    if security::has_sensitive_value(&command_template)
        || working_directory
            .as_deref()
            .map(security::has_sensitive_value)
            .unwrap_or(false)
    {
        return Err(AppError::validation(
            "Command presets cannot store literal secret-looking values",
        ));
    }

    let created_at = conn
        .query_row(
            "SELECT created_at FROM command_presets WHERE id = ?1",
            params![id],
            |row| row.get::<_, String>(0),
        )
        .optional()?
        .unwrap_or_else(|| now.clone());

    conn.execute(
        "
        INSERT INTO command_presets (
            id, name, scope, project_id, command_template, working_directory,
            timeout_seconds, confirmation_required, created_at, updated_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
        ON CONFLICT(id) DO UPDATE SET
            name = excluded.name,
            scope = excluded.scope,
            project_id = excluded.project_id,
            command_template = excluded.command_template,
            working_directory = excluded.working_directory,
            timeout_seconds = excluded.timeout_seconds,
            confirmation_required = excluded.confirmation_required,
            updated_at = excluded.updated_at
        ",
        params![
            id,
            name,
            scope,
            project_id,
            command_template,
            working_directory,
            timeout_seconds,
            confirmation_required,
            created_at,
            now
        ],
    )?;

    get_command_preset(conn, &id)?.ok_or_else(|| AppError::not_found("preset", &id))
}

pub fn delete_command_preset(conn: &Connection, id: &str) -> AppResult<()> {
    let changed = conn.execute("DELETE FROM command_presets WHERE id = ?1", params![id])?;

    if changed == 0 {
        return Err(AppError::not_found("preset", id));
    }

    Ok(())
}

pub fn insert_command_run(
    conn: &Connection,
    project_id: &str,
    preset_id: Option<&str>,
    command_preview: &str,
) -> AppResult<CommandRun> {
    if get_project(conn, project_id)?.is_none() {
        return Err(AppError::not_found("project", project_id));
    }

    let id = Uuid::new_v4().to_string();
    let started_at = now_rfc3339()?;

    conn.execute(
        "
        INSERT INTO command_runs (
            id, project_id, preset_id, command_preview, started_at, status
        )
        VALUES (?1, ?2, ?3, ?4, ?5, 'running')
        ",
        params![id, project_id, preset_id, command_preview, started_at],
    )?;

    get_command_run(conn, &id)?.ok_or_else(|| AppError::not_found("command run", &id))
}

pub fn get_command_run(conn: &Connection, id: &str) -> AppResult<Option<CommandRun>> {
    conn.query_row(
        &format!("{COMMAND_RUN_SELECT} WHERE id = ?1"),
        params![id],
        row_to_command_run,
    )
    .optional()
    .map_err(AppError::from)
}

pub fn list_command_runs(conn: &Connection, project_id: &str) -> AppResult<Vec<CommandRun>> {
    let mut stmt = conn.prepare(&format!(
        "{COMMAND_RUN_SELECT}
         WHERE project_id = ?1
         ORDER BY started_at DESC
         LIMIT 50"
    ))?;
    let rows = stmt.query_map(params![project_id], row_to_command_run)?;

    rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
}

pub fn finish_command_run(
    conn: &Connection,
    run_id: &str,
    status: &str,
    exit_code: Option<i64>,
    output_tail: Option<String>,
) -> AppResult<()> {
    let finished_at = now_rfc3339()?;
    let changed = conn.execute(
        "
        UPDATE command_runs
        SET finished_at = ?2,
            exit_code = ?3,
            status = ?4,
            output_tail = ?5
        WHERE id = ?1
        ",
        params![run_id, finished_at, exit_code, status, output_tail],
    )?;

    if changed == 0 {
        return Err(AppError::not_found("command run", run_id));
    }

    Ok(())
}

pub fn update_project_status(
    conn: &Connection,
    project_id: &str,
    status: &str,
    updated_at: &str,
) -> AppResult<()> {
    let changed = conn.execute(
        "
        UPDATE projects
        SET status = ?2,
            updated_at = ?3
        WHERE id = ?1
        ",
        params![project_id, status, updated_at],
    )?;

    if changed == 0 {
        return Err(AppError::not_found("project", project_id));
    }

    Ok(())
}

pub fn storage_ready(conn: &Connection) -> AppResult<()> {
    conn.query_row("SELECT COUNT(*) FROM app_meta", [], |_row| Ok(()))?;
    Ok(())
}

fn configure(conn: &Connection) -> AppResult<()> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    Ok(())
}

fn ensure_servers_key_path(conn: &Connection) -> AppResult<()> {
    let has_key_path = conn
        .prepare("PRAGMA table_info(servers)")?
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?
        .iter()
        .any(|column| column == "key_path");

    if !has_key_path {
        conn.execute("ALTER TABLE servers ADD COLUMN key_path TEXT", [])?;
    }

    Ok(())
}

fn seed_demo_data(conn: &Connection) -> AppResult<()> {
    let seeded = conn
        .query_row(
            "SELECT value FROM app_meta WHERE key = 'demo_seeded'",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()?;

    let server_count: i64 = conn.query_row("SELECT COUNT(*) FROM servers", [], |row| row.get(0))?;
    let project_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM projects", [], |row| row.get(0))?;
    let payment_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM payment_items", [], |row| row.get(0))?;
    let domain_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM domain_items", [], |row| row.get(0))?;
    let preset_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM command_presets", [], |row| row.get(0))?;
    let created_at = "2026-06-06T18:00:00Z";

    if seeded.is_none() && server_count == 0 {
        conn.execute(
            "
            INSERT INTO servers (
                id, name, host, port, ssh_user, auth_method, key_path, credential_ref,
                fingerprint, last_successful_check_at, created_at, updated_at
            )
            VALUES
                ('srv-prod', 'Production VPS', '203.0.113.10', 22, 'deploy',
                 'key', NULL, 'main-production-key', 'SHA256:pending',
                 '2026-06-06T18:20:00Z', ?1, ?1),
                ('srv-stage', 'Staging VPS', '198.51.100.22', 22, 'deploy',
                 'agent', NULL, NULL, NULL, NULL, ?1, ?1)
            ",
            params![created_at],
        )?;
    }

    if seeded.is_none() && project_count == 0 {
        conn.execute(
            "
            INSERT INTO projects (
                id, name, environment, server_id, remote_path, repo_url, health_url,
                status, tags_json, created_at, updated_at
            )
            VALUES
                ('project-api', 'API', 'production', 'srv-prod', '/srv/api',
                 'https://github.com/example/api', 'https://api.example.com/health',
                 'ok', '[\"api\",\"customer\"]', ?1, '2026-06-06T18:20:00Z'),
                ('project-web', 'Web Portal', 'production', 'srv-prod', '/srv/web',
                 'https://github.com/example/web', 'https://example.com/health',
                 'ssl_expiring', '[\"frontend\",\"ssl\"]', ?1, '2026-06-06T18:12:00Z'),
                ('project-worker', 'Queue Worker', 'staging', 'srv-stage', '/srv/worker',
                 'https://github.com/example/worker', NULL,
                 'payment_due', '[\"worker\",\"billing\"]', ?1, '2026-06-06T18:11:00Z')
            ",
            params![created_at],
        )?;
    }

    if payment_count == 0 {
        if get_server(conn, "srv-prod")?.is_some() {
            conn.execute(
                "
                INSERT INTO payment_items (
                    id, project_id, server_id, name, item_type, due_date, amount,
                    currency, provider, notes
                )
                VALUES (
                    'pay-prod-hosting', NULL, 'srv-prod', 'Production VPS hosting',
                    'hosting', '2026-07-20', 24.00, 'USD', 'ExampleHost', NULL
                )
                ",
                [],
            )?;
        }

        if get_project(conn, "project-worker")?.is_some() {
            conn.execute(
                "
                INSERT INTO payment_items (
                    id, project_id, server_id, name, item_type, due_date, amount,
                    currency, provider, notes
                )
                VALUES (
                    'pay-worker-hosting', 'project-worker', NULL, 'Worker staging host',
                    'hosting', '2026-06-09', 12.00, 'USD', 'ExampleHost',
                    'Demo payment due soon'
                )
                ",
                [],
            )?;
        }
    }

    if domain_count == 0 {
        if get_project(conn, "project-api")?.is_some() {
            conn.execute(
                "
                INSERT INTO domain_items (
                    id, project_id, hostname, ssl_expires_at, registrar, payment_item_id
                )
                VALUES (
                    'dom-api', 'project-api', 'api.example.com', '2026-09-30',
                    'Example Registrar', NULL
                )
                ",
                [],
            )?;
        }

        if get_project(conn, "project-web")?.is_some() {
            conn.execute(
                "
                INSERT INTO domain_items (
                    id, project_id, hostname, ssl_expires_at, registrar, payment_item_id
                )
                VALUES (
                    'dom-web', 'project-web', 'example.com', '2026-06-17',
                    'Example Registrar', NULL
                )
                ",
                [],
            )?;
        }
    }

    if preset_count == 0 {
        conn.execute(
            "
            INSERT INTO command_presets (
                id, name, scope, project_id, command_template, working_directory,
                timeout_seconds, confirmation_required, created_at, updated_at
            )
            VALUES
                ('preset-redeploy-api', 'Redeploy API', 'project', 'project-api',
                 'git pull && docker compose up -d --build',
                 '{{project.remote_path}}', 600, 1, ?1, ?1),
                ('preset-compose-ps', 'Docker Compose PS', 'global', NULL,
                 'docker compose ps', '{{project.remote_path}}', 60, 0, ?1, ?1),
                ('preset-service-restart', 'Restart service', 'global', NULL,
                 'sudo systemctl restart {{project.name}}',
                 NULL, 120, 1, ?1, ?1)
            ",
            params![created_at],
        )?;
    }

    conn.execute(
        "
        INSERT INTO app_meta (key, value)
        VALUES ('demo_seeded', 'true')
        ON CONFLICT(key) DO UPDATE SET value = excluded.value
        ",
        [],
    )?;

    Ok(())
}

fn row_to_project(row: &Row<'_>) -> rusqlite::Result<Project> {
    let tags_json: String = row.get(8)?;
    let tags = serde_json::from_str(&tags_json).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(8, Type::Text, Box::new(error))
    })?;

    Ok(Project {
        id: row.get(0)?,
        name: row.get(1)?,
        environment: row.get(2)?,
        server_id: row.get(3)?,
        remote_path: row.get(4)?,
        repo_url: row.get(5)?,
        health_url: row.get(6)?,
        status: row.get(7)?,
        tags,
        notes: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

fn row_to_server(row: &Row<'_>) -> rusqlite::Result<Server> {
    Ok(Server {
        id: row.get(0)?,
        name: row.get(1)?,
        host: row.get(2)?,
        port: row.get(3)?,
        user: row.get(4)?,
        auth_method: row.get(5)?,
        key_path: row.get(6)?,
        credential_ref: row.get(7)?,
        fingerprint: row.get(8)?,
        notes: row.get(9)?,
        last_successful_check_at: row.get(10)?,
        created_at: row.get(11)?,
        updated_at: row.get(12)?,
    })
}

fn row_to_domain_item(row: &Row<'_>) -> rusqlite::Result<DomainItem> {
    Ok(DomainItem {
        id: row.get(0)?,
        project_id: row.get(1)?,
        hostname: row.get(2)?,
        ssl_expires_at: row.get(3)?,
        registrar: row.get(4)?,
        payment_item_id: row.get(5)?,
    })
}

fn row_to_payment_item(row: &Row<'_>) -> rusqlite::Result<PaymentItem> {
    Ok(PaymentItem {
        id: row.get(0)?,
        project_id: row.get(1)?,
        server_id: row.get(2)?,
        name: row.get(3)?,
        item_type: row.get(4)?,
        due_date: row.get(5)?,
        amount: row.get(6)?,
        currency: row.get(7)?,
        provider: row.get(8)?,
        notes: row.get(9)?,
    })
}

fn row_to_command_preset(row: &Row<'_>) -> rusqlite::Result<CommandPreset> {
    Ok(CommandPreset {
        id: row.get(0)?,
        name: row.get(1)?,
        scope: row.get(2)?,
        project_id: row.get(3)?,
        command_template: row.get(4)?,
        working_directory: row.get(5)?,
        timeout_seconds: row.get(6)?,
        confirmation_required: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

fn row_to_command_run(row: &Row<'_>) -> rusqlite::Result<CommandRun> {
    Ok(CommandRun {
        id: row.get(0)?,
        project_id: row.get(1)?,
        preset_id: row.get(2)?,
        command_preview: row.get(3)?,
        started_at: row.get(4)?,
        finished_at: row.get(5)?,
        exit_code: row.get(6)?,
        status: row.get(7)?,
        output_tail: row.get(8)?,
    })
}

fn project_matches_filter(project: &Project, filter: &ProjectFilter) -> bool {
    if let Some(status) = filter.status.as_deref().and_then(non_empty_ref) {
        if status != "all" && project.status != status {
            return false;
        }
    }

    if let Some(server_id) = filter.server_id.as_deref().and_then(non_empty_ref) {
        if server_id != "all" && project.server_id != server_id {
            return false;
        }
    }

    if let Some(tag) = filter.tag.as_deref().and_then(non_empty_ref) {
        if !project.tags.iter().any(|project_tag| project_tag == tag) {
            return false;
        }
    }

    if let Some(search) = filter.search.as_deref().and_then(non_empty_ref) {
        let search = search.to_lowercase();
        let text = format!(
            "{} {} {} {} {} {}",
            project.name,
            project.environment,
            project.remote_path,
            project.repo_url.as_deref().unwrap_or_default(),
            project.health_url.as_deref().unwrap_or_default(),
            project.tags.join(" ")
        )
        .to_lowercase();

        return text.contains(&search);
    }

    true
}

fn normalize_id(id: Option<String>) -> String {
    optional_text(id).unwrap_or_else(|| Uuid::new_v4().to_string())
}

fn normalize_port(port: Option<i64>) -> AppResult<i64> {
    let port = port.unwrap_or(22);

    if !(1..=65535).contains(&port) {
        return Err(AppError::validation("SSH port must be between 1 and 65535"));
    }

    Ok(port)
}

fn normalize_auth_method(auth_method: Option<String>) -> AppResult<String> {
    let auth_method = optional_text(auth_method).unwrap_or_else(|| "key".to_string());

    match auth_method.as_str() {
        "key" | "agent" | "password" => Ok(auth_method),
        _ => Err(AppError::validation("Unsupported SSH auth method")),
    }
}

fn normalize_status(status: Option<String>) -> AppResult<String> {
    let status = optional_text(status).unwrap_or_else(|| "unknown".to_string());

    match status.as_str() {
        "unknown" | "ok" | "warning" | "down" | "ssh_unreachable" | "payment_due"
        | "ssl_expiring" => Ok(status),
        _ => Err(AppError::validation("Unsupported project status")),
    }
}

fn normalize_preset_scope(scope: Option<String>) -> AppResult<String> {
    let scope = optional_text(scope).unwrap_or_else(|| "global".to_string());

    match scope.as_str() {
        "global" | "project" => Ok(scope),
        _ => Err(AppError::validation("Unsupported preset scope")),
    }
}

fn normalize_timeout(timeout_seconds: Option<u32>) -> AppResult<Option<u32>> {
    match timeout_seconds {
        Some(timeout) if timeout == 0 => Err(AppError::validation("Timeout must be positive")),
        Some(timeout) if timeout > 86_400 => {
            Err(AppError::validation("Timeout cannot exceed 86400 seconds"))
        }
        value => Ok(value),
    }
}

fn normalize_payment_type(item_type: String) -> AppResult<String> {
    let item_type = require_text("payment type", item_type)?;

    match item_type.as_str() {
        "hosting" | "domain" | "ssl" | "other" => Ok(item_type),
        _ => Err(AppError::validation("Unsupported payment type")),
    }
}

fn normalize_tags(tags: Vec<String>) -> Vec<String> {
    let mut normalized = Vec::new();

    for tag in tags {
        let tag = tag.trim().to_string();

        if !tag.is_empty() && !normalized.contains(&tag) {
            normalized.push(tag);
        }
    }

    normalized
}

fn require_text(field: &str, value: String) -> AppResult<String> {
    optional_text(Some(value)).ok_or_else(|| AppError::validation(format!("{field} is required")))
}

fn optional_text(value: Option<String>) -> Option<String> {
    value.and_then(|value| {
        let value = value.trim().to_string();

        if value.is_empty() {
            None
        } else {
            Some(value)
        }
    })
}

fn non_empty_ref(value: &str) -> Option<&str> {
    if value.trim().is_empty() {
        None
    } else {
        Some(value)
    }
}

fn now_rfc3339() -> AppResult<String> {
    Ok(OffsetDateTime::now_utc().format(&Rfc3339)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_lists_servers_and_projects() {
        let conn = open_in_memory().expect("database opens");

        let server = save_server(&conn, test_server_input(None)).expect("server saves");
        let project =
            save_project(&conn, test_project_input(None, &server.id)).expect("project saves");

        let servers = list_servers(&conn).expect("servers list");
        let projects = list_projects(&conn, ProjectFilter::default()).expect("projects list");

        assert_eq!(servers.len(), 1);
        assert_eq!(projects.len(), 1);
        assert_eq!(project.server_id, server.id);
    }

    #[test]
    fn filters_projects_by_status_and_search() {
        let conn = open_in_memory().expect("database opens");
        let server = save_server(&conn, test_server_input(None)).expect("server saves");

        save_project(&conn, test_project_input(Some("api"), &server.id)).expect("project saves");

        let filtered = list_projects(
            &conn,
            ProjectFilter {
                search: Some("api".to_string()),
                status: Some("ok".to_string()),
                server_id: None,
                tag: None,
            },
        )
        .expect("projects list");

        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].name, "API");
    }

    #[test]
    fn all_server_filter_keeps_projects_visible() {
        let conn = open_in_memory().expect("database opens");
        let server = save_server(&conn, test_server_input(None)).expect("server saves");

        save_project(&conn, test_project_input(Some("api"), &server.id))
            .expect("project saves");

        let filtered = list_projects(
            &conn,
            ProjectFilter {
                search: None,
                status: None,
                server_id: Some("all".to_string()),
                tag: None,
            },
        )
        .expect("projects list");

        assert_eq!(filtered.len(), 1);
    }

    #[test]
    fn prevents_deleting_server_with_projects() {
        let conn = open_in_memory().expect("database opens");
        let server = save_server(&conn, test_server_input(None)).expect("server saves");
        let project =
            save_project(&conn, test_project_input(None, &server.id)).expect("project saves");

        let error = delete_server(&conn, &server.id).expect_err("server delete fails");
        assert_eq!(error.code, "server_in_use");

        delete_project(&conn, &project.id).expect("project deletes");
        delete_server(&conn, &server.id).expect("server deletes");
    }

    #[test]
    fn lists_domain_and_payment_records_for_project_health() {
        let conn = open_in_memory().expect("database opens");
        let server = save_server(&conn, test_server_input(Some("srv"))).expect("server saves");
        let project = save_project(&conn, test_project_input(Some("api"), &server.id))
            .expect("project saves");

        conn.execute(
            "
            INSERT INTO domain_items (id, project_id, hostname, ssl_expires_at)
            VALUES ('dom', ?1, 'api.example.test', '2026-06-20')
            ",
            params![project.id],
        )
        .expect("domain inserts");
        conn.execute(
            "
            INSERT INTO payment_items (id, project_id, name, item_type, due_date)
            VALUES ('pay', ?1, 'Hosting', 'hosting', '2026-06-10')
            ",
            params![project.id],
        )
        .expect("payment inserts");

        let domains = list_domains_for_project(&conn, &project.id).expect("domains list");
        let payments =
            list_payments_for_project(&conn, &project.id, &server.id).expect("payments list");

        assert_eq!(domains[0].hostname, "api.example.test");
        assert_eq!(payments[0].name, "Hosting");
    }

    #[test]
    fn saves_and_filters_command_presets() {
        let conn = open_in_memory().expect("database opens");
        let server = save_server(&conn, test_server_input(Some("srv"))).expect("server saves");
        let project = save_project(&conn, test_project_input(Some("api"), &server.id))
            .expect("project saves");

        save_command_preset(
            &conn,
            CommandPresetInput {
                id: Some("global".to_string()),
                name: "Docker PS".to_string(),
                scope: Some("global".to_string()),
                project_id: None,
                command_template: "docker compose ps".to_string(),
                working_directory: Some("{{project.remote_path}}".to_string()),
                timeout_seconds: Some(30),
                confirmation_required: false,
            },
        )
        .expect("global preset saves");
        save_command_preset(
            &conn,
            CommandPresetInput {
                id: Some("project".to_string()),
                name: "Redeploy".to_string(),
                scope: Some("project".to_string()),
                project_id: Some(project.id.clone()),
                command_template: "git pull".to_string(),
                working_directory: Some("{{project.remote_path}}".to_string()),
                timeout_seconds: Some(300),
                confirmation_required: true,
            },
        )
        .expect("project preset saves");

        let presets = list_command_presets(&conn, Some(project.id)).expect("project presets list");

        assert_eq!(presets.len(), 2);
        assert!(presets.iter().any(|preset| preset.id == "global"));
        assert!(presets.iter().any(|preset| preset.id == "project"));
    }

    #[test]
    fn rejects_secret_looking_command_presets() {
        let conn = open_in_memory().expect("database opens");

        let error = save_command_preset(
            &conn,
            CommandPresetInput {
                id: Some("leaky".to_string()),
                name: "Leaky".to_string(),
                scope: Some("global".to_string()),
                project_id: None,
                command_template: "deploy token=abc123".to_string(),
                working_directory: None,
                timeout_seconds: Some(30),
                confirmation_required: true,
            },
        )
        .expect_err("preset is rejected");

        assert_eq!(error.code, "validation_error");
    }

    fn test_server_input(id: Option<&str>) -> ServerInput {
        ServerInput {
            id: id.map(ToString::to_string),
            name: "Production VPS".to_string(),
            host: "203.0.113.10".to_string(),
            port: Some(22),
            user: "deploy".to_string(),
            auth_method: Some("key".to_string()),
            key_path: None,
            credential_ref: Some("production-key".to_string()),
            fingerprint: None,
            notes: None,
        }
    }

    fn test_project_input(id: Option<&str>, server_id: &str) -> ProjectInput {
        ProjectInput {
            id: id.map(ToString::to_string),
            name: "API".to_string(),
            environment: "production".to_string(),
            server_id: server_id.to_string(),
            remote_path: "/srv/api".to_string(),
            repo_url: Some("https://github.com/example/api".to_string()),
            health_url: Some("https://api.example.com/health".to_string()),
            status: Some("ok".to_string()),
            tags: vec!["api".to_string(), "production".to_string()],
            notes: None,
        }
    }
}
