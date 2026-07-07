use crate::credentials;
use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{Server, ServerConnectionTestResult, ServerInput};
use rusqlite::Connection;
use russh::client;
use russh::keys::agent::client::{AgentClient, AgentStream};
use russh::keys::agent::AgentIdentity;
use russh::keys::{load_secret_key, ssh_key, HashAlg, PrivateKeyWithHashAlg};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

const SSH_TIMEOUT: Duration = Duration::from_secs(5);

pub fn test_connection(
    conn: &Connection,
    id: Option<String>,
    input: Option<ServerInput>,
) -> AppResult<ServerConnectionTestResult> {
    let server = resolve_server(conn, id, input)?;
    let checked_at = now_rfc3339()?;

    match tauri::async_runtime::block_on(test_connection_async(server.clone())) {
        Ok(probe) => {
            let stored_fingerprint = server.fingerprint.clone();
            let fingerprint_status =
                compare_fingerprint(stored_fingerprint.as_deref(), probe.fingerprint.as_deref());

            if fingerprint_status == "recorded" {
                if let Some(fingerprint) = probe.fingerprint.as_deref() {
                    db::save_server_fingerprint(conn, &server.id, fingerprint)?;
                }
            }

            if probe.authenticated && fingerprint_status != "changed" {
                db::mark_server_check_success(conn, &server.id, &checked_at)?;
            }

            let status = if fingerprint_status == "changed" {
                "fingerprint_changed"
            } else if probe.authenticated {
                "ok"
            } else {
                "auth_failed"
            };
            let message = connection_message(status, &server, probe.auth_error.as_ref());

            Ok(ServerConnectionTestResult {
                server_id: Some(server.id),
                host: server.host,
                port: server.port,
                reachable: true,
                authenticated: probe.authenticated,
                status: status.to_string(),
                message,
                ssh_banner: probe.auth_banner,
                fingerprint: probe.fingerprint,
                fingerprint_status,
                stored_fingerprint,
                auth_status: probe.auth_status,
                checked_at,
            })
        }
        Err(error) => Ok(ServerConnectionTestResult {
            server_id: Some(server.id),
            host: server.host,
            port: server.port,
            reachable: false,
            authenticated: false,
            status: "unreachable".to_string(),
            message: format!("SSH handshake failed: {}", error.message),
            ssh_banner: None,
            fingerprint: None,
            fingerprint_status: server
                .fingerprint
                .as_ref()
                .map(|_| "unchanged")
                .unwrap_or("not_recorded")
                .to_string(),
            stored_fingerprint: server.fingerprint,
            auth_status: "not_attempted".to_string(),
            checked_at,
        }),
    }
}

async fn test_connection_async(server: Server) -> AppResult<SshProbe> {
    let fingerprint = Arc::new(Mutex::new(None));
    let auth_banner = Arc::new(Mutex::new(None));
    let mut session =
        connect_raw_with_tracking(&server, Arc::clone(&fingerprint), Arc::clone(&auth_banner))
            .await?;
    let auth_result = authenticate(&mut session, &server).await;
    let authenticated = auth_result.is_ok();
    let auth_status = auth_result
        .as_ref()
        .map(|_| "authenticated".to_string())
        .unwrap_or_else(|error| error.code.clone());

    let _ = session
        .disconnect(russh::Disconnect::ByApplication, "", "en")
        .await;

    Ok(SshProbe {
        authenticated,
        auth_error: auth_result.err(),
        auth_banner: lock_clone(&auth_banner),
        fingerprint: lock_clone(&fingerprint),
        auth_status,
    })
}

pub(crate) async fn connect_authenticated(server: Server) -> AppResult<client::Handle<TestClient>> {
    let mut session = connect_raw_with_tracking(
        &server,
        Arc::new(Mutex::new(None)),
        Arc::new(Mutex::new(None)),
    )
    .await?;
    let auth_result = authenticate(&mut session, &server).await;

    if let Err(error) = auth_result {
        let _ = session
            .disconnect(russh::Disconnect::ByApplication, "", "en")
            .await;

        return Err(error);
    }

    Ok(session)
}

async fn connect_raw_with_tracking(
    server: &Server,
    fingerprint: Arc<Mutex<Option<String>>>,
    auth_banner: Arc<Mutex<Option<String>>>,
) -> AppResult<client::Handle<TestClient>> {
    let host = server.host.clone();
    let port = u16::try_from(server.port).map_err(|_| AppError::validation("Invalid SSH port"))?;
    let handler = TestClient {
        auth_banner: Arc::clone(&auth_banner),
        fingerprint: Arc::clone(&fingerprint),
    };
    let config = Arc::new(client::Config {
        inactivity_timeout: Some(SSH_TIMEOUT),
        nodelay: true,
        ..Default::default()
    });

    client::connect(config, (host.as_str(), port), handler)
        .await
        .map_err(ssh_error)
}

async fn authenticate(session: &mut client::Handle<TestClient>, server: &Server) -> AppResult<()> {
    match server.auth_method.as_str() {
        "password" => {
            let password = secret_for(server)?.ok_or_else(|| {
                AppError::new(
                    "missing_credential",
                    "Password auth requires a credential ref saved in the OS keychain",
                )
            })?;
            let result = session
                .authenticate_password(server.user.clone(), password)
                .await
                .map_err(ssh_error)?;

            auth_result_to_app(result, "Password authentication failed")
        }
        "key" => {
            let key_path = server
                .key_path
                .as_deref()
                .ok_or_else(|| AppError::validation("Key auth requires a private key path"))?;
            let passphrase = secret_for(server)?;
            let key = load_secret_key(Path::new(key_path), passphrase.as_deref())
                .map_err(|error| AppError::new("ssh_key_error", error.to_string()))?;
            let hash_alg = session
                .best_supported_rsa_hash()
                .await
                .map_err(ssh_error)?
                .flatten();
            let result = session
                .authenticate_publickey(
                    server.user.clone(),
                    PrivateKeyWithHashAlg::new(Arc::new(key), hash_alg),
                )
                .await
                .map_err(ssh_error)?;

            auth_result_to_app(result, "Public key authentication failed")
        }
        "agent" => authenticate_agent(session, server).await,
        _ => Err(AppError::validation("Unsupported SSH auth method")),
    }
}

async fn authenticate_agent(
    session: &mut client::Handle<TestClient>,
    server: &Server,
) -> AppResult<()> {
    let mut agent = connect_agent().await?;
    let identities = agent.request_identities().await.map_err(agent_error)?;

    if identities.is_empty() {
        return Err(AppError::new(
            "agent_no_identities",
            "SSH agent is available but has no loaded identities",
        ));
    }

    let hash_alg = session
        .best_supported_rsa_hash()
        .await
        .map_err(ssh_error)?
        .flatten();
    let identity_count = identities.len();
    let mut last_error = None;

    for identity in identities {
        let auth_result = match &identity {
            AgentIdentity::PublicKey { key, .. } => {
                session
                    .authenticate_publickey_with(
                        server.user.clone(),
                        key.clone(),
                        hash_alg,
                        &mut agent,
                    )
                    .await
            }
            AgentIdentity::Certificate { certificate, .. } => {
                session
                    .authenticate_certificate_with(
                        server.user.clone(),
                        certificate.clone(),
                        hash_alg,
                        &mut agent,
                    )
                    .await
            }
        };

        match auth_result {
            Ok(result) if result.success() => return Ok(()),
            Ok(_) => {
                last_error = Some(format!("identity '{}' was rejected", identity.comment()));
            }
            Err(error) => {
                last_error = Some(error.to_string());
            }
        }
    }

    Err(AppError::new(
        "auth_failed",
        format!(
            "Agent authentication failed with {identity_count} identities{}",
            last_error
                .map(|error| format!(": {error}"))
                .unwrap_or_default()
        ),
    ))
}

async fn connect_agent() -> AppResult<AgentClient<Box<dyn AgentStream + Send + Unpin>>> {
    #[cfg(unix)]
    {
        AgentClient::connect_env()
            .await
            .map(AgentClient::dynamic)
            .map_err(agent_error)
    }

    #[cfg(windows)]
    {
        if let Ok(path) = std::env::var("SSH_AUTH_SOCK") {
            if !path.trim().is_empty() {
                if let Ok(agent) = AgentClient::connect_named_pipe(path).await {
                    return Ok(agent.dynamic());
                }
            }
        }

        if let Ok(agent) = AgentClient::connect_named_pipe(r"\\.\pipe\openssh-ssh-agent").await {
            return Ok(agent.dynamic());
        }

        AgentClient::connect_pageant()
            .await
            .map(AgentClient::dynamic)
            .map_err(agent_error)
    }
}

fn auth_result_to_app(result: client::AuthResult, failure_message: &str) -> AppResult<()> {
    if result.success() {
        Ok(())
    } else {
        Err(AppError::new("auth_failed", failure_message))
    }
}

fn secret_for(server: &Server) -> AppResult<Option<String>> {
    match server.credential_ref.as_deref().and_then(non_empty_ref) {
        Some(credential_ref) => credentials::get_ref_secret(credential_ref),
        None => Ok(None),
    }
}

#[derive(Clone)]
pub(crate) struct TestClient {
    auth_banner: Arc<Mutex<Option<String>>>,
    fingerprint: Arc<Mutex<Option<String>>>,
}

impl client::Handler for TestClient {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server_public_key: &ssh_key::PublicKey,
    ) -> Result<bool, Self::Error> {
        if let Ok(mut fingerprint) = self.fingerprint.lock() {
            *fingerprint = Some(server_public_key.fingerprint(HashAlg::Sha256).to_string());
        }

        Ok(true)
    }

    async fn auth_banner(
        &mut self,
        banner: &str,
        _session: &mut client::Session,
    ) -> Result<(), Self::Error> {
        if let Ok(mut auth_banner) = self.auth_banner.lock() {
            *auth_banner = Some(banner.trim().to_string());
        }

        Ok(())
    }
}

struct SshProbe {
    authenticated: bool,
    auth_error: Option<AppError>,
    auth_banner: Option<String>,
    fingerprint: Option<String>,
    auth_status: String,
}

fn compare_fingerprint(stored: Option<&str>, current: Option<&str>) -> String {
    match (
        stored.and_then(non_empty_ref),
        current.and_then(non_empty_ref),
    ) {
        (Some(stored), Some(current)) if stored == current => "unchanged".to_string(),
        (Some(_), Some(_)) => "changed".to_string(),
        (None, Some(_)) => "recorded".to_string(),
        (Some(_), None) => "unavailable".to_string(),
        (None, None) => "not_recorded".to_string(),
    }
}

fn connection_message(status: &str, server: &Server, auth_error: Option<&AppError>) -> String {
    match status {
        "ok" => "SSH authentication succeeded and the fingerprint check passed".to_string(),
        "fingerprint_changed" => {
            "SSH fingerprint changed. Review the host identity before saving the new fingerprint"
                .to_string()
        }
        "auth_failed" => auth_error
            .map(|error| {
                format!(
                    "SSH authentication failed for {}: {}",
                    server.user, error.message
                )
            })
            .unwrap_or_else(|| format!("SSH authentication failed for {}", server.user)),
        _ => "SSH connection test completed".to_string(),
    }
}

fn resolve_server(
    conn: &Connection,
    id: Option<String>,
    input: Option<ServerInput>,
) -> AppResult<Server> {
    if let Some(id) = id.and_then(optional_text) {
        return db::get_server(conn, &id)?.ok_or_else(|| AppError::not_found("server", &id));
    }

    if let Some(input) = input {
        return Ok(Server {
            id: input.id.unwrap_or_default(),
            name: input.name,
            host: input.host,
            port: input.port.unwrap_or(22),
            user: input.user,
            auth_method: input.auth_method.unwrap_or_else(|| "key".to_string()),
            key_path: input.key_path,
            credential_ref: input.credential_ref,
            fingerprint: input.fingerprint,
            notes: input.notes,
            last_successful_check_at: None,
            created_at: String::new(),
            updated_at: String::new(),
        });
    }

    Err(AppError::validation(
        "Server id or server input is required",
    ))
}

fn optional_text(value: String) -> Option<String> {
    let value = value.trim().to_string();

    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

fn non_empty_ref(value: &str) -> Option<&str> {
    if value.trim().is_empty() {
        None
    } else {
        Some(value)
    }
}

fn lock_clone(lock: &Arc<Mutex<Option<String>>>) -> Option<String> {
    lock.lock().ok().and_then(|value| value.clone())
}

fn ssh_error(error: russh::Error) -> AppError {
    AppError::new("ssh_error", error.to_string())
}

fn agent_error(error: russh::keys::Error) -> AppError {
    AppError::new("ssh_agent_error", error.to_string())
}

fn now_rfc3339() -> AppResult<String> {
    Ok(OffsetDateTime::now_utc().format(&Rfc3339)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_fingerprints() {
        assert_eq!(
            compare_fingerprint(Some("SHA256:one"), Some("SHA256:one")),
            "unchanged"
        );
        assert_eq!(
            compare_fingerprint(Some("SHA256:one"), Some("SHA256:two")),
            "changed"
        );
        assert_eq!(compare_fingerprint(None, Some("SHA256:one")), "recorded");
    }
}
