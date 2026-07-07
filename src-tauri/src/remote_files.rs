use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{Project, RemoteFileContent, RemoteFileEntry, RemoteWriteResult, Server};
use crate::ssh;
use rusqlite::Connection;
use russh_sftp::client::SftpSession;
use russh_sftp::protocol::{FileAttributes, OpenFlags};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use tokio::io::AsyncWriteExt;

const MAX_TEXT_FILE_BYTES: u64 = 512 * 1024;
const BACKUP_DIR: &str = ".codex-devops-backups";

pub fn list_dir(
    conn: &Connection,
    project_id: &str,
    path: Option<String>,
) -> AppResult<Vec<RemoteFileEntry>> {
    let project = require_project(conn, project_id)?;
    let server = require_server(conn, &project.server_id)?;

    tauri::async_runtime::block_on(async {
        with_sftp(server, |sftp| async move {
            let target = remote_path(&project.remote_path, path.as_deref())?;
            let display_parent = display_path(path.as_deref())?;
            let mut entries = Vec::new();

            for entry in sftp.read_dir(target).await.map_err(sftp_error)? {
                let name = entry.file_name();
                let metadata = entry.metadata();
                entries.push(entry_from_metadata(
                    name.clone(),
                    join_display_path(&display_parent, &name),
                    &metadata,
                ));
            }

            entries.sort_by(|left, right| {
                right
                    .is_dir
                    .cmp(&left.is_dir)
                    .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
            });

            Ok(entries)
        })
        .await
    })
}

pub fn read_file(
    conn: &Connection,
    project_id: &str,
    path: String,
) -> AppResult<RemoteFileContent> {
    let project = require_project(conn, project_id)?;
    let server = require_server(conn, &project.server_id)?;

    tauri::async_runtime::block_on(async {
        with_sftp(server, |sftp| async move {
            let display = display_path(Some(&path))?;
            let target = remote_path(&project.remote_path, Some(&display))?;
            let metadata = sftp.metadata(target.clone()).await.map_err(sftp_error)?;

            if metadata.is_dir() {
                return Err(AppError::validation(
                    "Directories cannot be opened as files",
                ));
            }

            let size = metadata.len();
            let version = version_for(&metadata);

            if size > MAX_TEXT_FILE_BYTES {
                return Ok(RemoteFileContent {
                    project_id: project.id,
                    path: display,
                    content: None,
                    binary: true,
                    size,
                    version,
                });
            }

            let bytes = sftp.read(target).await.map_err(sftp_error)?;
            let binary = is_binary(&bytes);
            let content = if binary {
                None
            } else {
                Some(String::from_utf8(bytes).map_err(|error| {
                    AppError::new("utf8_error", format!("Remote file is not UTF-8: {error}"))
                })?)
            };

            Ok(RemoteFileContent {
                project_id: project.id,
                path: display,
                content,
                binary,
                size,
                version,
            })
        })
        .await
    })
}

pub fn write_file(
    conn: &Connection,
    project_id: &str,
    path: String,
    content: String,
    expected_version: Option<String>,
) -> AppResult<RemoteWriteResult> {
    let project = require_project(conn, project_id)?;
    let server = require_server(conn, &project.server_id)?;

    tauri::async_runtime::block_on(async {
        with_sftp(server, |sftp| async move {
            let display = display_path(Some(&path))?;
            let target = remote_path(&project.remote_path, Some(&display))?;
            let before = sftp.metadata(target.clone()).await.map_err(sftp_error)?;
            let current_version = version_for(&before);

            if let Some(expected_version) = expected_version.as_deref() {
                if expected_version != current_version {
                    return Err(AppError::new(
                        "remote_file_conflict",
                        "Remote file changed since it was opened",
                    ));
                }
            }

            let backup_path = backup_existing(&sftp, &project.remote_path, &display).await?;
            let mut file = sftp
                .open_with_flags(
                    target.clone(),
                    OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE,
                )
                .await
                .map_err(sftp_error)?;
            file.write_all(content.as_bytes()).await?;
            file.flush().await?;
            let _ = file.sync_all().await;
            file.shutdown().await?;

            let after = sftp.metadata(target).await.map_err(sftp_error)?;
            let saved_at = now_rfc3339()?;

            Ok(RemoteWriteResult {
                project_id: project.id,
                path: display,
                version: version_for(&after),
                backup_path,
                saved_at,
            })
        })
        .await
    })
}

async fn with_sftp<T, F, Fut>(server: Server, action: F) -> AppResult<T>
where
    F: FnOnce(SftpSession) -> Fut,
    Fut: std::future::Future<Output = AppResult<T>>,
{
    let session = ssh::connect_authenticated(server).await?;
    let channel = session.channel_open_session().await.map_err(ssh_error)?;
    channel
        .request_subsystem(true, "sftp")
        .await
        .map_err(ssh_error)?;
    let sftp = SftpSession::new(channel.into_stream())
        .await
        .map_err(sftp_error)?;
    let result = action(sftp).await;

    let _ = session
        .disconnect(russh::Disconnect::ByApplication, "", "en")
        .await;

    result
}

async fn backup_existing(
    sftp: &SftpSession,
    root: &str,
    display_path_value: &str,
) -> AppResult<Option<String>> {
    let backup_display = format!(
        "/{}/{}.{}.bak",
        BACKUP_DIR,
        display_path_value.trim_start_matches('/'),
        OffsetDateTime::now_utc().unix_timestamp()
    );
    let backup_remote = remote_path(root, Some(&backup_display))?;
    let backup_parent = backup_display
        .rsplit_once('/')
        .map(|(parent, _)| parent)
        .unwrap_or("/");

    ensure_remote_dirs(sftp, root, backup_parent).await?;

    let current_remote = remote_path(root, Some(display_path_value))?;
    let bytes = sftp.read(current_remote).await.map_err(sftp_error)?;
    let mut file = sftp
        .open_with_flags(
            backup_remote,
            OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE,
        )
        .await
        .map_err(sftp_error)?;
    file.write_all(&bytes).await?;
    file.flush().await?;
    file.shutdown().await?;

    Ok(Some(backup_display))
}

async fn ensure_remote_dirs(sftp: &SftpSession, root: &str, display_dir: &str) -> AppResult<()> {
    let mut current = String::from("/");

    for part in display_dir.split('/').filter(|part| !part.is_empty()) {
        current = join_display_path(&current, part);
        let remote = remote_path(root, Some(&current))?;

        if !sftp.try_exists(remote.clone()).await.map_err(sftp_error)? {
            sftp.create_dir(remote).await.map_err(sftp_error)?;
        }
    }

    Ok(())
}

fn require_project(conn: &Connection, project_id: &str) -> AppResult<Project> {
    db::get_project(conn, project_id)?.ok_or_else(|| AppError::not_found("project", project_id))
}

fn require_server(conn: &Connection, server_id: &str) -> AppResult<Server> {
    db::get_server(conn, server_id)?.ok_or_else(|| AppError::not_found("server", server_id))
}

fn entry_from_metadata(name: String, path: String, metadata: &FileAttributes) -> RemoteFileEntry {
    RemoteFileEntry {
        name,
        path,
        is_dir: metadata.is_dir(),
        is_file: metadata.is_regular(),
        size: metadata.size,
        modified_at: metadata.mtime.and_then(format_unix_time),
        version: Some(version_for(metadata)),
    }
}

fn format_unix_time(value: u32) -> Option<String> {
    OffsetDateTime::from_unix_timestamp(i64::from(value))
        .ok()
        .and_then(|time| time.format(&Rfc3339).ok())
}

fn version_for(metadata: &FileAttributes) -> String {
    format!(
        "{}:{}:{}",
        metadata.size.unwrap_or(0),
        metadata.mtime.unwrap_or(0),
        metadata.permissions.unwrap_or(0)
    )
}

fn remote_path(root: &str, path: Option<&str>) -> AppResult<String> {
    let root = root.trim().trim_end_matches('/');

    if root.is_empty() {
        return Err(AppError::validation("Project remote path is required"));
    }

    let display = display_path(path)?;

    if display == "/" {
        Ok(root.to_string())
    } else {
        Ok(format!("{root}/{}", display.trim_start_matches('/')))
    }
}

fn display_path(path: Option<&str>) -> AppResult<String> {
    let raw = path.unwrap_or("/").trim();

    if raw.is_empty() || raw == "." || raw == "/" {
        return Ok("/".to_string());
    }

    if raw.contains('\0') {
        return Err(AppError::validation(
            "Remote path contains invalid characters",
        ));
    }

    let mut parts = Vec::new();

    for part in raw.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                return Err(AppError::validation(
                    "Remote paths cannot traverse above the project root",
                ))
            }
            value => parts.push(value),
        }
    }

    Ok(format!("/{}", parts.join("/")))
}

fn join_display_path(parent: &str, child: &str) -> String {
    if parent == "/" {
        format!("/{child}")
    } else {
        format!("{}/{}", parent.trim_end_matches('/'), child)
    }
}

fn is_binary(bytes: &[u8]) -> bool {
    bytes.contains(&0) || std::str::from_utf8(bytes).is_err()
}

fn sftp_error(error: russh_sftp::client::error::Error) -> AppError {
    AppError::new("sftp_error", error.to_string())
}

fn ssh_error(error: russh::Error) -> AppError {
    AppError::new("ssh_error", error.to_string())
}

fn now_rfc3339() -> AppResult<String> {
    Ok(OffsetDateTime::now_utc().format(&Rfc3339)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_remote_paths_under_project_root() {
        assert_eq!(remote_path("/srv/app", None).unwrap(), "/srv/app");
        assert_eq!(
            remote_path("/srv/app/", Some("/config/app.env")).unwrap(),
            "/srv/app/config/app.env"
        );
    }

    #[test]
    fn rejects_remote_path_traversal() {
        let error = remote_path("/srv/app", Some("../etc/passwd")).unwrap_err();
        assert_eq!(error.code, "validation_error");
    }

    #[test]
    fn detects_binary_content() {
        assert!(!is_binary(b"hello\nworld"));
        assert!(is_binary(b"hello\0world"));
    }
}
