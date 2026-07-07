use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{
    CommandFinishedEvent, CommandOutputEvent, CommandPreset, CommandPresetInput, CommandPreview,
    CommandRun, Project, Server,
};
use crate::security;
use crate::ssh;
use rusqlite::Connection;
use russh::ChannelMsg;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::oneshot;

const COMMAND_OUTPUT_EVENT: &str = "command_output";
const COMMAND_FINISHED_EVENT: &str = "command_finished";
const OUTPUT_TAIL_LIMIT: usize = 16 * 1024;

pub type CommandRuns = Mutex<HashMap<String, oneshot::Sender<()>>>;

pub fn list(conn: &Connection, project_id: Option<String>) -> AppResult<Vec<CommandPreset>> {
    db::list_command_presets(conn, project_id)
}

pub fn save(conn: &Connection, input: CommandPresetInput) -> AppResult<CommandPreset> {
    db::save_command_preset(conn, input)
}

pub fn delete(conn: &Connection, id: &str) -> AppResult<()> {
    db::delete_command_preset(conn, id)
}

pub fn preview(conn: &Connection, project_id: &str, preset_id: &str) -> AppResult<CommandPreview> {
    let mut preview = render_preview(conn, project_id, preset_id)?;
    preview.command = security::redact_sensitive(&preview.command);
    preview.working_directory = preview
        .working_directory
        .map(|directory| security::redact_sensitive(&directory));

    Ok(preview)
}

fn render_preview(
    conn: &Connection,
    project_id: &str,
    preset_id: &str,
) -> AppResult<CommandPreview> {
    let context = load_context(conn, project_id, preset_id)?;
    let command = render_template(&context.preset.command_template, &context)?;
    let working_directory = context
        .preset
        .working_directory
        .as_deref()
        .map(|template| render_template(template, &context))
        .transpose()?;

    Ok(CommandPreview {
        project_id: context.project.id,
        preset_id: context.preset.id,
        command,
        working_directory,
        confirmation_required: context.preset.confirmation_required,
        timeout_seconds: context.preset.timeout_seconds,
    })
}

pub fn run(
    app: AppHandle,
    conn: &Connection,
    project_id: &str,
    preset_id: &str,
) -> AppResult<CommandRun> {
    let context = load_context(conn, project_id, preset_id)?;
    let preview = render_preview(conn, project_id, preset_id)?;
    let redacted_command_preview = security::redact_sensitive(&preview.command);
    let command_to_execute =
        command_with_working_directory(&preview.command, preview.working_directory.as_deref());
    let run = db::insert_command_run(
        conn,
        &preview.project_id,
        Some(&preview.preset_id),
        &redacted_command_preview,
    )?;
    let (cancel_sender, cancel_receiver) = oneshot::channel();

    app.state::<crate::commands::AppState>()
        .command_runs
        .lock()
        .map_err(|_| AppError::new("command_lock_error", "Command run lock was poisoned"))?
        .insert(run.id.clone(), cancel_sender);

    tauri::async_runtime::spawn(run_command_task(
        app.clone(),
        run.clone(),
        context.server,
        command_to_execute,
        preview.timeout_seconds,
        cancel_receiver,
    ));

    Ok(run)
}

pub fn list_runs(conn: &Connection, project_id: &str) -> AppResult<Vec<CommandRun>> {
    db::list_command_runs(conn, project_id)
}

pub fn cancel(runs: &CommandRuns, run_id: &str) -> AppResult<()> {
    let sender = runs
        .lock()
        .map_err(|_| AppError::new("command_lock_error", "Command run lock was poisoned"))?
        .remove(run_id)
        .ok_or_else(|| AppError::not_found("command run", run_id))?;

    let _ = sender.send(());
    Ok(())
}

async fn run_command_task(
    app: AppHandle,
    run: CommandRun,
    server: Server,
    command: String,
    timeout_seconds: Option<u32>,
    cancel_receiver: oneshot::Receiver<()>,
) {
    let result = execute_command(
        &app,
        &run.id,
        server,
        command,
        timeout_seconds,
        cancel_receiver,
    )
    .await;
    let (status, exit_code, output_tail, message) = match result {
        Ok(result) => (
            result.status,
            result.exit_code,
            Some(result.output_tail),
            result.message,
        ),
        Err(error) => {
            let message = security::redact_sensitive(&error.message);
            emit_output(&app, &run.id, "stderr", &format!("{message}\r\n"));
            (
                "failed".to_string(),
                None,
                Some(message.clone()),
                Some(message),
            )
        }
    };

    if let Ok(conn) = db::open(&app) {
        let _ = db::finish_command_run(&conn, &run.id, &status, exit_code, output_tail);
    }

    if let Ok(mut runs) = app.state::<crate::commands::AppState>().command_runs.lock() {
        runs.remove(&run.id);
    }

    let _ = app.emit(
        COMMAND_FINISHED_EVENT,
        CommandFinishedEvent {
            run_id: run.id,
            status,
            exit_code,
            message,
        },
    );
}

async fn execute_command(
    app: &AppHandle,
    run_id: &str,
    server: Server,
    command: String,
    timeout_seconds: Option<u32>,
    mut cancel_receiver: oneshot::Receiver<()>,
) -> AppResult<CommandExecutionResult> {
    let session = ssh::connect_authenticated(server).await?;
    let mut channel = session.channel_open_session().await.map_err(ssh_error)?;
    let timeout = tokio::time::sleep(Duration::from_secs(timeout_seconds.unwrap_or(300).into()));
    tokio::pin!(timeout);

    channel
        .exec(true, command.into_bytes())
        .await
        .map_err(ssh_error)?;

    let mut exit_code = None;
    let mut output_tail = String::new();

    loop {
        tokio::select! {
            _ = &mut cancel_receiver => {
                let _ = channel.close().await;
                let _ = session.disconnect(russh::Disconnect::ByApplication, "", "en").await;
                return Ok(CommandExecutionResult {
                    status: "cancelled".to_string(),
                    exit_code: None,
                    output_tail,
                    message: Some("Command run was cancelled".to_string()),
                });
            }
            _ = &mut timeout => {
                let _ = channel.close().await;
                let _ = session.disconnect(russh::Disconnect::ByApplication, "", "en").await;
                return Ok(CommandExecutionResult {
                    status: "timeout".to_string(),
                    exit_code: None,
                    output_tail,
                    message: Some("Command run reached its timeout".to_string()),
                });
            }
            message = channel.wait() => {
                match message {
                    Some(ChannelMsg::Data { data }) => {
                        let text = String::from_utf8_lossy(&data);
                        let text = security::redact_sensitive(&text);
                        append_tail(&mut output_tail, &text);
                        emit_output(app, run_id, "stdout", &text);
                    }
                    Some(ChannelMsg::ExtendedData { data, .. }) => {
                        let text = String::from_utf8_lossy(&data);
                        let text = security::redact_sensitive(&text);
                        append_tail(&mut output_tail, &text);
                        emit_output(app, run_id, "stderr", &text);
                    }
                    Some(ChannelMsg::ExitStatus { exit_status }) => {
                        exit_code = Some(i64::from(exit_status));
                    }
                    Some(ChannelMsg::Eof) | Some(ChannelMsg::Close) | None => {
                        break;
                    }
                    _ => {}
                }
            }
        }
    }

    let _ = session
        .disconnect(russh::Disconnect::ByApplication, "", "en")
        .await;

    let status = match exit_code {
        Some(0) => "success",
        _ => "failed",
    };

    Ok(CommandExecutionResult {
        status: status.to_string(),
        exit_code,
        output_tail,
        message: None,
    })
}

fn emit_output(app: &AppHandle, run_id: &str, stream: &str, data: &str) {
    let _ = app.emit(
        COMMAND_OUTPUT_EVENT,
        CommandOutputEvent {
            run_id: run_id.to_string(),
            stream: stream.to_string(),
            data: data.to_string(),
        },
    );
}

struct CommandExecutionResult {
    status: String,
    exit_code: Option<i64>,
    output_tail: String,
    message: Option<String>,
}

struct PresetContext {
    preset: CommandPreset,
    project: Project,
    server: Server,
}

fn load_context(conn: &Connection, project_id: &str, preset_id: &str) -> AppResult<PresetContext> {
    let project = db::get_project(conn, project_id)?
        .ok_or_else(|| AppError::not_found("project", project_id))?;
    let server = db::get_server(conn, &project.server_id)?
        .ok_or_else(|| AppError::not_found("server", &project.server_id))?;
    let preset = db::get_command_preset(conn, preset_id)?
        .ok_or_else(|| AppError::not_found("preset", preset_id))?;

    if preset.scope == "project" && preset.project_id.as_deref() != Some(project_id) {
        return Err(AppError::validation(
            "Preset is scoped to a different project",
        ));
    }

    Ok(PresetContext {
        preset,
        project,
        server,
    })
}

fn render_template(template: &str, context: &PresetContext) -> AppResult<String> {
    let mut rendered = template
        .replace("{{project.name}}", &context.project.name)
        .replace("{{project.environment}}", &context.project.environment)
        .replace("{{project.remote_path}}", &context.project.remote_path)
        .replace(
            "{{project.repo_url}}",
            context.project.repo_url.as_deref().unwrap_or_default(),
        )
        .replace(
            "{{repo.url}}",
            context.project.repo_url.as_deref().unwrap_or_default(),
        )
        .replace(
            "{{project.health_url}}",
            context.project.health_url.as_deref().unwrap_or_default(),
        )
        .replace("{{server.name}}", &context.server.name)
        .replace("{{server.host}}", &context.server.host)
        .replace("{{server.user}}", &context.server.user)
        .replace("{{server.port}}", &context.server.port.to_string());

    if rendered.contains("{{") && rendered.contains("}}") {
        rendered.truncate(120);
        return Err(AppError::validation(format!(
            "Command contains an unsupported template variable near '{rendered}'"
        )));
    }

    Ok(rendered)
}

fn command_with_working_directory(command: &str, working_directory: Option<&str>) -> String {
    match working_directory.and_then(non_empty_ref) {
        Some(directory) => format!("cd {} && {}", shell_quote(directory), command),
        None => command.to_string(),
    }
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn append_tail(output_tail: &mut String, data: &str) {
    output_tail.push_str(data);

    if output_tail.len() > OUTPUT_TAIL_LIMIT {
        let overflow = output_tail.len() - OUTPUT_TAIL_LIMIT;
        output_tail.replace_range(0..overflow, "");
    }
}

fn non_empty_ref(value: &str) -> Option<&str> {
    if value.trim().is_empty() {
        None
    } else {
        Some(value)
    }
}

fn ssh_error(error: russh::Error) -> AppError {
    AppError::new("ssh_error", error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_supported_template_variables() {
        let context = PresetContext {
            preset: CommandPreset {
                id: "preset".to_string(),
                name: "Test".to_string(),
                scope: "global".to_string(),
                project_id: None,
                command_template: String::new(),
                working_directory: None,
                timeout_seconds: None,
                confirmation_required: false,
                created_at: String::new(),
                updated_at: String::new(),
            },
            project: Project {
                id: "project".to_string(),
                name: "API".to_string(),
                environment: "production".to_string(),
                server_id: "server".to_string(),
                remote_path: "/srv/api".to_string(),
                repo_url: Some("https://example.test/repo.git".to_string()),
                health_url: None,
                status: "ok".to_string(),
                tags: vec![],
                notes: None,
                created_at: String::new(),
                updated_at: String::new(),
            },
            server: Server {
                id: "server".to_string(),
                name: "VPS".to_string(),
                host: "203.0.113.10".to_string(),
                port: 22,
                user: "deploy".to_string(),
                auth_method: "agent".to_string(),
                key_path: None,
                credential_ref: None,
                fingerprint: None,
                notes: None,
                last_successful_check_at: None,
                created_at: String::new(),
                updated_at: String::new(),
            },
        };

        let rendered = render_template(
            "cd {{project.remote_path}} && git -C {{repo.url}} remote -v",
            &context,
        )
        .expect("template renders");

        assert_eq!(
            rendered,
            "cd /srv/api && git -C https://example.test/repo.git remote -v"
        );
    }

    #[test]
    fn rejects_unknown_template_variables() {
        let conn = db::open_in_memory().expect("database opens");
        let server = db::save_server(
            &conn,
            crate::models::ServerInput {
                id: Some("srv".to_string()),
                name: "VPS".to_string(),
                host: "203.0.113.10".to_string(),
                port: Some(22),
                user: "deploy".to_string(),
                auth_method: Some("agent".to_string()),
                key_path: None,
                credential_ref: None,
                fingerprint: None,
                notes: None,
            },
        )
        .expect("server saves");
        let project = db::save_project(
            &conn,
            crate::models::ProjectInput {
                id: Some("project".to_string()),
                name: "API".to_string(),
                environment: "production".to_string(),
                server_id: server.id.clone(),
                remote_path: "/srv/api".to_string(),
                repo_url: None,
                health_url: None,
                status: Some("ok".to_string()),
                tags: vec![],
                notes: None,
            },
        )
        .expect("project saves");
        let preset = db::save_command_preset(
            &conn,
            CommandPresetInput {
                id: Some("preset".to_string()),
                name: "Bad".to_string(),
                scope: Some("global".to_string()),
                project_id: None,
                command_template: "echo {{secret.value}}".to_string(),
                working_directory: None,
                timeout_seconds: None,
                confirmation_required: false,
            },
        )
        .expect("preset saves");

        let error = preview(&conn, &project.id, &preset.id).expect_err("preview fails");
        assert_eq!(error.code, "validation_error");
    }

    #[test]
    fn public_preview_redacts_secret_looking_values() {
        let conn = db::open_in_memory().expect("database opens");
        let server = db::save_server(
            &conn,
            crate::models::ServerInput {
                id: Some("srv".to_string()),
                name: "VPS".to_string(),
                host: "203.0.113.10".to_string(),
                port: Some(22),
                user: "deploy".to_string(),
                auth_method: Some("agent".to_string()),
                key_path: None,
                credential_ref: None,
                fingerprint: None,
                notes: None,
            },
        )
        .expect("server saves");
        let project = db::save_project(
            &conn,
            crate::models::ProjectInput {
                id: Some("project".to_string()),
                name: "API".to_string(),
                environment: "production".to_string(),
                server_id: server.id.clone(),
                remote_path: "/srv/api".to_string(),
                repo_url: None,
                health_url: None,
                status: Some("ok".to_string()),
                tags: vec![],
                notes: None,
            },
        )
        .expect("project saves");
        let preset = CommandPreset {
            id: "preset".to_string(),
            name: "Preview".to_string(),
            scope: "global".to_string(),
            project_id: None,
            command_template: "deploy token=abc123".to_string(),
            working_directory: None,
            timeout_seconds: None,
            confirmation_required: false,
            created_at: String::new(),
            updated_at: String::new(),
        };
        let context = PresetContext {
            preset,
            project: project.clone(),
            server,
        };
        let rendered =
            render_template(&context.preset.command_template, &context).expect("template renders");

        assert_eq!(
            security::redact_sensitive(&rendered),
            "deploy token=[REDACTED]"
        );
        assert!(!security::redact_sensitive(&rendered).contains("abc123"));
    }
}
