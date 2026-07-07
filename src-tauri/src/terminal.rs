use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{Server, TerminalClosedEvent, TerminalOutputEvent, TerminalSessionInfo};
use crate::ssh;
use rusqlite::Connection;
use russh::{ChannelMsg, Pty};
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::mpsc;
use uuid::Uuid;

const TERMINAL_OUTPUT_EVENT: &str = "terminal_output";
const TERMINAL_CLOSED_EVENT: &str = "terminal_closed";

pub type TerminalSessions = Mutex<HashMap<String, mpsc::UnboundedSender<TerminalCommand>>>;

#[derive(Debug)]
pub enum TerminalCommand {
    Write(String),
    Resize { cols: u32, rows: u32 },
    Close,
}

pub fn open(
    app: AppHandle,
    conn: &Connection,
    project_id: &str,
    cols: Option<u32>,
    rows: Option<u32>,
) -> AppResult<TerminalSessionInfo> {
    let project = db::get_project(conn, project_id)?
        .ok_or_else(|| AppError::not_found("project", project_id))?;
    let server = db::get_server(conn, &project.server_id)?
        .ok_or_else(|| AppError::not_found("server", &project.server_id))?;
    let session_id = Uuid::new_v4().to_string();
    let cols = cols.unwrap_or(100).clamp(20, 240);
    let rows = rows.unwrap_or(30).clamp(8, 80);
    let (sender, receiver) = mpsc::unbounded_channel();

    app.state::<crate::commands::AppState>()
        .terminal_sessions
        .lock()
        .map_err(|_| AppError::new("terminal_lock_error", "Terminal session lock was poisoned"))?
        .insert(session_id.clone(), sender);

    tauri::async_runtime::spawn(run_terminal_task(
        app.clone(),
        session_id.clone(),
        server.clone(),
        cols,
        rows,
        receiver,
    ));

    Ok(TerminalSessionInfo {
        session_id,
        project_id: project.id,
        server_id: server.id,
        cols,
        rows,
    })
}

pub fn write(sessions: &TerminalSessions, session_id: &str, data: String) -> AppResult<()> {
    send_command(sessions, session_id, TerminalCommand::Write(data))
}

pub fn resize(
    sessions: &TerminalSessions,
    session_id: &str,
    cols: u32,
    rows: u32,
) -> AppResult<()> {
    send_command(
        sessions,
        session_id,
        TerminalCommand::Resize {
            cols: cols.clamp(20, 240),
            rows: rows.clamp(8, 80),
        },
    )
}

pub fn close(sessions: &TerminalSessions, session_id: &str) -> AppResult<()> {
    let sender = sessions
        .lock()
        .map_err(|_| AppError::new("terminal_lock_error", "Terminal session lock was poisoned"))?
        .remove(session_id);

    if let Some(sender) = sender {
        let _ = sender.send(TerminalCommand::Close);
    }

    Ok(())
}

fn send_command(
    sessions: &TerminalSessions,
    session_id: &str,
    command: TerminalCommand,
) -> AppResult<()> {
    let sender = sessions
        .lock()
        .map_err(|_| AppError::new("terminal_lock_error", "Terminal session lock was poisoned"))?
        .get(session_id)
        .cloned()
        .ok_or_else(|| AppError::not_found("terminal session", session_id))?;

    sender
        .send(command)
        .map_err(|_| AppError::new("terminal_closed", "Terminal session is closed"))
}

async fn run_terminal_task(
    app: AppHandle,
    session_id: String,
    server: Server,
    cols: u32,
    rows: u32,
    mut receiver: mpsc::UnboundedReceiver<TerminalCommand>,
) {
    let result = async {
        let session = ssh::connect_authenticated(server).await?;
        let mut channel = session.channel_open_session().await.map_err(ssh_error)?;
        channel
            .request_pty(true, "xterm-256color", cols, rows, 0, 0, &[] as &[(Pty, u32)])
            .await
            .map_err(ssh_error)?;
        channel.request_shell(true).await.map_err(ssh_error)?;

        emit_output(&app, &session_id, "system", "Connected\r\n");

        let mut exit_status = None;

        loop {
            tokio::select! {
                command = receiver.recv() => {
                    match command {
                        Some(TerminalCommand::Write(data)) => {
                            channel.data_bytes(data.into_bytes()).await.map_err(ssh_error)?;
                        }
                        Some(TerminalCommand::Resize { cols, rows }) => {
                            channel.window_change(cols, rows, 0, 0).await.map_err(ssh_error)?;
                        }
                        Some(TerminalCommand::Close) | None => {
                            let _ = channel.close().await;
                            break;
                        }
                    }
                }
                message = channel.wait() => {
                    match message {
                        Some(ChannelMsg::Data { data }) => {
                            emit_output(&app, &session_id, "stdout", &String::from_utf8_lossy(&data));
                        }
                        Some(ChannelMsg::ExtendedData { data, .. }) => {
                            emit_output(&app, &session_id, "stderr", &String::from_utf8_lossy(&data));
                        }
                        Some(ChannelMsg::ExitStatus { exit_status: status }) => {
                            exit_status = Some(status);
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

        Ok::<Option<u32>, AppError>(exit_status)
    }
    .await;

    let (exit_status, message) = match result {
        Ok(exit_status) => (exit_status, None),
        Err(error) => (None, Some(error.message)),
    };

    if let Some(message) = message.as_deref() {
        emit_output(&app, &session_id, "stderr", &format!("{message}\r\n"));
    }

    let _ = app.emit(
        TERMINAL_CLOSED_EVENT,
        TerminalClosedEvent {
            session_id: session_id.clone(),
            exit_status,
            message,
        },
    );

    if let Ok(mut sessions) = app
        .state::<crate::commands::AppState>()
        .terminal_sessions
        .lock()
    {
        sessions.remove(&session_id);
    }
}

fn emit_output(app: &AppHandle, session_id: &str, stream: &str, data: &str) {
    let _ = app.emit(
        TERMINAL_OUTPUT_EVENT,
        TerminalOutputEvent {
            session_id: session_id.to_string(),
            stream: stream.to_string(),
            data: data.to_string(),
        },
    );
}

fn ssh_error(error: russh::Error) -> AppError {
    AppError::new("ssh_error", error.to_string())
}
