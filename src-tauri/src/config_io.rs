use crate::credentials;
use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{
    CommandPresetInput, ConfigImportApplyResult, ConfigImportChange, ConfigImportPreview,
    ConfigImportSummary, DomainItemInput, PaymentItemInput, ProjectFilter, ProjectInput,
    ServerInput,
};
use crate::security;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

const SUPPORTED_SCHEMA_VERSION: i64 = 1;

pub fn export_yaml(conn: &Connection) -> AppResult<String> {
    let servers = db::list_servers(conn)?
        .into_iter()
        .map(|server| YamlServer {
            id: server.id,
            name: server.name,
            host: server.host,
            port: server.port,
            user: server.user,
            auth_method: server.auth_method,
            key_path: server.key_path,
            credential_ref_label: server.credential_ref,
            fingerprint: server.fingerprint,
            notes: server.notes,
        })
        .collect();
    let projects = db::list_projects(conn, ProjectFilter::default())?
        .into_iter()
        .map(|project| YamlProject {
            id: Some(project.id),
            name: project.name,
            environment: project.environment,
            server_id: project.server_id,
            remote_path: project.remote_path,
            repo_url: project.repo_url,
            health_url: project.health_url,
            status: Some(project.status),
            tags: project.tags,
            notes: project.notes,
        })
        .collect();
    let command_presets = db::list_command_presets(conn, None)?
        .into_iter()
        .map(|preset| YamlCommandPreset {
            id: preset.id,
            name: preset.name,
            scope: preset.scope,
            project_id: preset.project_id,
            command_template: preset.command_template,
            working_directory: preset.working_directory,
            timeout_seconds: preset.timeout_seconds,
            confirmation_required: preset.confirmation_required,
        })
        .collect();
    let payments = db::list_payments(conn)?
        .into_iter()
        .map(|payment| YamlPayment {
            id: payment.id,
            project_id: payment.project_id,
            server_id: payment.server_id,
            name: payment.name,
            item_type: payment.item_type,
            due_date: payment.due_date,
            amount: payment.amount,
            currency: payment.currency,
            provider: payment.provider,
            notes: payment.notes,
        })
        .collect();
    let domains = db::list_domains(conn)?
        .into_iter()
        .map(|domain| YamlDomain {
            id: domain.id,
            project_id: domain.project_id,
            hostname: domain.hostname,
            ssl_expires_at: domain.ssl_expires_at,
            registrar: domain.registrar,
            payment_item_id: domain.payment_item_id,
        })
        .collect();
    let config = YamlConfig {
        schema_version: SUPPORTED_SCHEMA_VERSION,
        servers,
        projects,
        command_presets,
        payments,
        domains,
    };

    serde_yaml::to_string(&config)
        .map_err(|error| AppError::new("yaml_export_error", error.to_string()))
}

pub fn preview_import(conn: &Connection, yaml: &str) -> AppResult<ConfigImportPreview> {
    let yaml = require_yaml(yaml)?;
    let config = parse_config(&yaml)?;
    let mut changes = Vec::new();

    validate_schema_version(&mut changes, config.schema_version);
    preview_servers(conn, &config, &mut changes)?;
    preview_projects(conn, &config, &mut changes)?;
    preview_presets(conn, &config, &mut changes)?;
    preview_payments(conn, &config, &mut changes)?;
    preview_domains(conn, &config, &mut changes)?;

    let summary = summarize_changes(&changes);

    Ok(ConfigImportPreview {
        valid: summary.errors == 0 && summary.conflicts == 0,
        schema_version: config.schema_version,
        summary,
        changes,
        yaml,
    })
}

pub fn apply_import(
    conn: &Connection,
    preview: ConfigImportPreview,
) -> AppResult<ConfigImportApplyResult> {
    if !preview.valid {
        return Err(AppError::validation(
            "Import preview contains errors or conflicts",
        ));
    }

    let config = parse_config(&preview.yaml)?;
    let tx = conn.unchecked_transaction()?;

    for server in &config.servers {
        db::save_server(&tx, server.to_input())?;
    }

    for project in &config.projects {
        db::save_project(&tx, project.to_input(&tx)?)?;
    }

    for preset in &config.command_presets {
        db::save_command_preset(&tx, preset.to_input())?;
    }

    for payment in &config.payments {
        db::save_payment_item(&tx, payment.to_input())?;
    }

    for domain in &config.domains {
        db::save_domain_item(&tx, domain.to_input())?;
    }

    tx.commit()?;

    Ok(ConfigImportApplyResult {
        applied_at: now_rfc3339()?,
        summary: preview.summary,
        backup_path: None,
    })
}

fn preview_servers(
    conn: &Connection,
    config: &YamlConfig,
    changes: &mut Vec<ConfigImportChange>,
) -> AppResult<()> {
    let mut ids = HashSet::new();

    for server in &config.servers {
        if !ids.insert(server.id.clone()) {
            push_change(
                changes,
                "server",
                &server.id,
                &server.name,
                "conflict",
                "Duplicate server id in YAML",
            );
            continue;
        }

        if let Some(label) = server
            .credential_ref_label
            .as_deref()
            .and_then(non_empty_ref)
        {
            if !credentials::has_ref(label)? {
                push_change(
                    changes,
                    "server",
                    &server.id,
                    &server.name,
                    "warning",
                    "Credential reference label is not configured in the OS keychain",
                );
            }
        }

        let action = if db::get_server(conn, &server.id)?.is_some() {
            "update"
        } else {
            "create"
        };
        push_change(
            changes,
            "server",
            &server.id,
            &server.name,
            action,
            "Server is ready to import",
        );
    }

    Ok(())
}

fn preview_projects(
    conn: &Connection,
    config: &YamlConfig,
    changes: &mut Vec<ConfigImportChange>,
) -> AppResult<()> {
    let mut ids = HashSet::new();

    for project in &config.projects {
        let id = project
            .resolved_id(conn)?
            .unwrap_or_else(|| format!("{}@{}", project.name, project.server_id));

        if !ids.insert(id.clone()) {
            push_change(
                changes,
                "project",
                &id,
                &project.name,
                "conflict",
                "Duplicate project identity in YAML",
            );
            continue;
        }

        if !config
            .servers
            .iter()
            .any(|server| server.id == project.server_id)
            && db::get_server(conn, &project.server_id)?.is_none()
        {
            push_change(
                changes,
                "project",
                &id,
                &project.name,
                "error",
                "Linked server is missing from YAML and local storage",
            );
            continue;
        }

        let action = match project.id.as_deref().and_then(non_empty_ref) {
            Some(id) if db::get_project(conn, id)?.is_some() => "update",
            Some(_) => "create",
            None if project.resolved_id(conn)?.is_some() => "update",
            None => "create",
        };
        push_change(
            changes,
            "project",
            &id,
            &project.name,
            action,
            "Project is ready to import",
        );
    }

    Ok(())
}

fn preview_presets(
    conn: &Connection,
    config: &YamlConfig,
    changes: &mut Vec<ConfigImportChange>,
) -> AppResult<()> {
    let mut ids = HashSet::new();

    for preset in &config.command_presets {
        if !ids.insert(preset.id.clone()) {
            push_change(
                changes,
                "preset",
                &preset.id,
                &preset.name,
                "conflict",
                "Duplicate preset id in YAML",
            );
            continue;
        }

        if preset.scope == "project" {
            let missing_project = preset
                .project_id
                .as_deref()
                .map(|project_id| {
                    !config.projects.iter().any(|project| {
                        project.id.as_deref() == Some(project_id) || project.server_id == project_id
                    }) && db::get_project(conn, project_id)
                        .map(|project| project.is_none())
                        .unwrap_or(true)
                })
                .unwrap_or(true);

            if missing_project {
                push_change(
                    changes,
                    "preset",
                    &preset.id,
                    &preset.name,
                    "error",
                    "Project-scoped preset references a missing project",
                );
                continue;
            }
        }

        if security::has_sensitive_value(&preset.command_template)
            || preset
                .working_directory
                .as_deref()
                .map(security::has_sensitive_value)
                .unwrap_or(false)
        {
            push_change(
                changes,
                "preset",
                &preset.id,
                &preset.name,
                "error",
                "Preset contains a literal secret-looking value",
            );
            continue;
        }

        let action = if db::get_command_preset(conn, &preset.id)?.is_some() {
            "update"
        } else {
            "create"
        };
        push_change(
            changes,
            "preset",
            &preset.id,
            &preset.name,
            action,
            "Preset is ready to import",
        );
    }

    Ok(())
}

fn preview_payments(
    conn: &Connection,
    config: &YamlConfig,
    changes: &mut Vec<ConfigImportChange>,
) -> AppResult<()> {
    let mut ids = HashSet::new();

    for payment in &config.payments {
        if !ids.insert(payment.id.clone()) {
            push_change(
                changes,
                "payment",
                &payment.id,
                &payment.name,
                "conflict",
                "Duplicate payment id in YAML",
            );
            continue;
        }

        if let Some(project_id) = payment.project_id.as_deref() {
            if !config
                .projects
                .iter()
                .any(|project| project.id.as_deref() == Some(project_id))
                && db::get_project(conn, project_id)?.is_none()
            {
                push_change(
                    changes,
                    "payment",
                    &payment.id,
                    &payment.name,
                    "error",
                    "Linked project is missing",
                );
                continue;
            }
        }

        if let Some(server_id) = payment.server_id.as_deref() {
            if !config.servers.iter().any(|server| server.id == server_id)
                && db::get_server(conn, server_id)?.is_none()
            {
                push_change(
                    changes,
                    "payment",
                    &payment.id,
                    &payment.name,
                    "error",
                    "Linked server is missing",
                );
                continue;
            }
        }

        let action = if db::get_payment_item(conn, &payment.id)?.is_some() {
            "update"
        } else {
            "create"
        };
        push_change(
            changes,
            "payment",
            &payment.id,
            &payment.name,
            action,
            "Payment is ready to import",
        );
    }

    Ok(())
}

fn preview_domains(
    conn: &Connection,
    config: &YamlConfig,
    changes: &mut Vec<ConfigImportChange>,
) -> AppResult<()> {
    let mut ids = HashSet::new();

    for domain in &config.domains {
        if !ids.insert(domain.id.clone()) {
            push_change(
                changes,
                "domain",
                &domain.id,
                &domain.hostname,
                "conflict",
                "Duplicate domain id in YAML",
            );
            continue;
        }

        if !config
            .projects
            .iter()
            .any(|project| project.id.as_deref() == Some(&domain.project_id))
            && db::get_project(conn, &domain.project_id)?.is_none()
        {
            push_change(
                changes,
                "domain",
                &domain.id,
                &domain.hostname,
                "error",
                "Linked project is missing",
            );
            continue;
        }

        if let Some(payment_id) = domain.payment_item_id.as_deref() {
            if !config
                .payments
                .iter()
                .any(|payment| payment.id == payment_id)
                && db::get_payment_item(conn, payment_id)?.is_none()
            {
                push_change(
                    changes,
                    "domain",
                    &domain.id,
                    &domain.hostname,
                    "error",
                    "Linked payment is missing",
                );
                continue;
            }
        }

        let action = if db::get_domain_item(conn, &domain.id)?.is_some() {
            "update"
        } else {
            "create"
        };
        push_change(
            changes,
            "domain",
            &domain.id,
            &domain.hostname,
            action,
            "Domain is ready to import",
        );
    }

    Ok(())
}

fn validate_schema_version(changes: &mut Vec<ConfigImportChange>, schema_version: i64) {
    if schema_version != SUPPORTED_SCHEMA_VERSION {
        push_change(
            changes,
            "config",
            "schema_version",
            "Schema version",
            "error",
            "Unsupported YAML schema version",
        );
    }
}

fn parse_config(yaml: &str) -> AppResult<YamlConfig> {
    serde_yaml::from_str(yaml)
        .map_err(|error| AppError::validation(format!("Invalid YAML: {error}")))
}

fn summarize_changes(changes: &[ConfigImportChange]) -> ConfigImportSummary {
    ConfigImportSummary {
        creates: count_action(changes, "create"),
        updates: count_action(changes, "update"),
        conflicts: count_action(changes, "conflict"),
        warnings: count_action(changes, "warning"),
        errors: count_action(changes, "error"),
    }
}

fn count_action(changes: &[ConfigImportChange], action: &str) -> usize {
    changes
        .iter()
        .filter(|change| change.action == action)
        .count()
}

fn push_change(
    changes: &mut Vec<ConfigImportChange>,
    entity: &str,
    id: &str,
    name: &str,
    action: &str,
    message: &str,
) {
    changes.push(ConfigImportChange {
        entity: entity.to_string(),
        id: id.to_string(),
        name: name.to_string(),
        action: action.to_string(),
        message: message.to_string(),
    });
}

fn require_yaml(yaml: &str) -> AppResult<String> {
    let yaml = yaml.trim().to_string();

    if yaml.is_empty() {
        Err(AppError::validation("YAML content is required"))
    } else {
        Ok(yaml)
    }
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct YamlConfig {
    schema_version: i64,
    #[serde(default)]
    servers: Vec<YamlServer>,
    #[serde(default)]
    projects: Vec<YamlProject>,
    #[serde(default)]
    command_presets: Vec<YamlCommandPreset>,
    #[serde(default)]
    payments: Vec<YamlPayment>,
    #[serde(default)]
    domains: Vec<YamlDomain>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct YamlServer {
    id: String,
    name: String,
    host: String,
    port: i64,
    user: String,
    auth_method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    key_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    credential_ref_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fingerprint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    notes: Option<String>,
}

impl YamlServer {
    fn to_input(&self) -> ServerInput {
        ServerInput {
            id: Some(self.id.clone()),
            name: self.name.clone(),
            host: self.host.clone(),
            port: Some(self.port),
            user: self.user.clone(),
            auth_method: Some(self.auth_method.clone()),
            key_path: self.key_path.clone(),
            credential_ref: self.credential_ref_label.clone(),
            fingerprint: self.fingerprint.clone(),
            notes: self.notes.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct YamlProject {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    name: String,
    environment: String,
    server_id: String,
    remote_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    repo_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    health_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    notes: Option<String>,
}

impl YamlProject {
    fn resolved_id(&self, conn: &Connection) -> AppResult<Option<String>> {
        if let Some(id) = self.id.as_deref().and_then(non_empty_ref) {
            return Ok(Some(id.to_string()));
        }

        let server = match db::get_server(conn, &self.server_id)? {
            Some(server) => server,
            None => return Ok(None),
        };
        let projects = db::list_projects(conn, ProjectFilter::default())?;

        Ok(projects
            .into_iter()
            .find(|project| {
                project.name == self.name
                    && db::get_server(conn, &project.server_id)
                        .ok()
                        .flatten()
                        .map(|project_server| project_server.host == server.host)
                        .unwrap_or(false)
            })
            .map(|project| project.id))
    }

    fn to_input(&self, conn: &Connection) -> AppResult<ProjectInput> {
        Ok(ProjectInput {
            id: self.resolved_id(conn)?.or_else(|| self.id.clone()),
            name: self.name.clone(),
            environment: self.environment.clone(),
            server_id: self.server_id.clone(),
            remote_path: self.remote_path.clone(),
            repo_url: self.repo_url.clone(),
            health_url: self.health_url.clone(),
            status: self.status.clone(),
            tags: self.tags.clone(),
            notes: self.notes.clone(),
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct YamlCommandPreset {
    id: String,
    name: String,
    scope: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    project_id: Option<String>,
    command_template: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    working_directory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    timeout_seconds: Option<u32>,
    confirmation_required: bool,
}

impl YamlCommandPreset {
    fn to_input(&self) -> CommandPresetInput {
        CommandPresetInput {
            id: Some(self.id.clone()),
            name: self.name.clone(),
            scope: Some(self.scope.clone()),
            project_id: self.project_id.clone(),
            command_template: self.command_template.clone(),
            working_directory: self.working_directory.clone(),
            timeout_seconds: self.timeout_seconds,
            confirmation_required: self.confirmation_required,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct YamlPayment {
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    project_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    server_id: Option<String>,
    name: String,
    #[serde(rename = "type")]
    item_type: String,
    due_date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    currency: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    notes: Option<String>,
}

impl YamlPayment {
    fn to_input(&self) -> PaymentItemInput {
        PaymentItemInput {
            id: Some(self.id.clone()),
            project_id: self.project_id.clone(),
            server_id: self.server_id.clone(),
            name: self.name.clone(),
            item_type: self.item_type.clone(),
            due_date: self.due_date.clone(),
            amount: self.amount,
            currency: self.currency.clone(),
            provider: self.provider.clone(),
            notes: self.notes.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct YamlDomain {
    id: String,
    project_id: String,
    hostname: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    ssl_expires_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    registrar: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    payment_item_id: Option<String>,
}

impl YamlDomain {
    fn to_input(&self) -> DomainItemInput {
        DomainItemInput {
            id: Some(self.id.clone()),
            project_id: self.project_id.clone(),
            hostname: self.hostname.clone(),
            ssl_expires_at: self.ssl_expires_at.clone(),
            registrar: self.registrar.clone(),
            payment_item_id: self.payment_item_id.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_yaml_without_secret_values() {
        let conn = db::open_in_memory().expect("database opens");
        db::save_server(
            &conn,
            ServerInput {
                id: Some("srv".to_string()),
                name: "VPS".to_string(),
                host: "203.0.113.10".to_string(),
                port: Some(22),
                user: "deploy".to_string(),
                auth_method: Some("key".to_string()),
                key_path: Some("C:/Users/me/.ssh/id_ed25519".to_string()),
                credential_ref: Some("main-key".to_string()),
                fingerprint: Some("SHA256:example".to_string()),
                notes: None,
            },
        )
        .expect("server saves");

        let yaml = export_yaml(&conn).expect("yaml exports");

        assert!(yaml.contains("credential_ref_label: main-key"));
        assert!(!yaml.contains("credential_ref:"));
        assert!(!yaml.contains("password"));
    }

    #[test]
    fn previews_and_applies_yaml_import() {
        let conn = db::open_in_memory().expect("database opens");
        let yaml = r#"
schema_version: 1
servers:
  - id: srv
    name: VPS
    host: 203.0.113.10
    port: 22
    user: deploy
    auth_method: agent
projects:
  - id: project-api
    name: API
    environment: production
    server_id: srv
    remote_path: /srv/api
    tags: [api]
command_presets:
  - id: preset-ps
    name: PS
    scope: project
    project_id: project-api
    command_template: docker compose ps
    confirmation_required: false
payments: []
domains: []
"#;

        let preview = preview_import(&conn, yaml).expect("preview imports");

        assert!(preview.valid);
        assert_eq!(preview.summary.creates, 3);

        apply_import(&conn, preview).expect("import applies");

        assert!(db::get_server(&conn, "srv")
            .expect("server loads")
            .is_some());
        assert!(db::get_project(&conn, "project-api")
            .expect("project loads")
            .is_some());
        assert!(db::get_command_preset(&conn, "preset-ps")
            .expect("preset loads")
            .is_some());
    }

    #[test]
    fn rejects_unknown_secret_fields_in_yaml() {
        let conn = db::open_in_memory().expect("database opens");
        let yaml = r#"
schema_version: 1
servers:
  - id: srv
    name: VPS
    host: 203.0.113.10
    port: 22
    user: deploy
    auth_method: agent
    password: hunter2
projects: []
"#;

        let error = preview_import(&conn, yaml).expect_err("preview fails");

        assert_eq!(error.code, "validation_error");
        assert!(!error.message.contains("hunter2"));
    }
}
