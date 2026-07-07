use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub name: String,
    pub environment: String,
    pub server_id: String,
    pub remote_path: String,
    pub repo_url: Option<String>,
    pub health_url: Option<String>,
    pub status: String,
    pub tags: Vec<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInput {
    pub id: Option<String>,
    pub name: String,
    pub environment: String,
    pub server_id: String,
    pub remote_path: String,
    pub repo_url: Option<String>,
    pub health_url: Option<String>,
    pub status: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectFilter {
    pub search: Option<String>,
    pub status: Option<String>,
    pub server_id: Option<String>,
    pub tag: Option<String>,
}

impl Default for ProjectFilter {
    fn default() -> Self {
        Self {
            search: None,
            status: None,
            server_id: None,
            tag: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Server {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: i64,
    pub user: String,
    pub auth_method: String,
    pub key_path: Option<String>,
    pub credential_ref: Option<String>,
    pub fingerprint: Option<String>,
    pub notes: Option<String>,
    pub last_successful_check_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerInput {
    pub id: Option<String>,
    pub name: String,
    pub host: String,
    pub port: Option<i64>,
    pub user: String,
    pub auth_method: Option<String>,
    pub key_path: Option<String>,
    pub credential_ref: Option<String>,
    pub fingerprint: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentItem {
    pub id: String,
    pub project_id: Option<String>,
    pub server_id: Option<String>,
    pub name: String,
    pub item_type: String,
    pub due_date: String,
    pub amount: Option<f64>,
    pub currency: Option<String>,
    pub provider: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentItemInput {
    pub id: Option<String>,
    pub project_id: Option<String>,
    pub server_id: Option<String>,
    pub name: String,
    pub item_type: String,
    pub due_date: String,
    pub amount: Option<f64>,
    pub currency: Option<String>,
    pub provider: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainItem {
    pub id: String,
    pub project_id: String,
    pub hostname: String,
    pub ssl_expires_at: Option<String>,
    pub registrar: Option<String>,
    pub payment_item_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainItemInput {
    pub id: Option<String>,
    pub project_id: String,
    pub hostname: String,
    pub ssl_expires_at: Option<String>,
    pub registrar: Option<String>,
    pub payment_item_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialRefInput {
    pub credential_ref: String,
    pub secret: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CredentialRefResult {
    pub credential_ref: String,
    pub saved: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerConnectionTestResult {
    pub server_id: Option<String>,
    pub host: String,
    pub port: i64,
    pub reachable: bool,
    pub authenticated: bool,
    pub status: String,
    pub message: String,
    pub ssh_banner: Option<String>,
    pub fingerprint: Option<String>,
    pub fingerprint_status: String,
    pub stored_fingerprint: Option<String>,
    pub auth_status: String,
    pub checked_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthProbeResult {
    pub name: String,
    pub status: String,
    pub message: String,
    pub checked: bool,
    pub status_code: Option<u16>,
    pub duration_ms: Option<u128>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectHealthResult {
    pub project_id: String,
    pub status: String,
    pub summary: String,
    pub http: HealthProbeResult,
    pub ssh: HealthProbeResult,
    pub ssl: HealthProbeResult,
    pub payment: HealthProbeResult,
    pub checked_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteFileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_file: bool,
    pub size: Option<u64>,
    pub modified_at: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteFileContent {
    pub project_id: String,
    pub path: String,
    pub content: Option<String>,
    pub binary: bool,
    pub size: u64,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteWriteResult {
    pub project_id: String,
    pub path: String,
    pub version: String,
    pub backup_path: Option<String>,
    pub saved_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalSessionInfo {
    pub session_id: String,
    pub project_id: String,
    pub server_id: String,
    pub cols: u32,
    pub rows: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalOutputEvent {
    pub session_id: String,
    pub stream: String,
    pub data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalClosedEvent {
    pub session_id: String,
    pub exit_status: Option<u32>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandPreset {
    pub id: String,
    pub name: String,
    pub scope: String,
    pub project_id: Option<String>,
    pub command_template: String,
    pub working_directory: Option<String>,
    pub timeout_seconds: Option<u32>,
    pub confirmation_required: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandPresetInput {
    pub id: Option<String>,
    pub name: String,
    pub scope: Option<String>,
    pub project_id: Option<String>,
    pub command_template: String,
    pub working_directory: Option<String>,
    pub timeout_seconds: Option<u32>,
    pub confirmation_required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandPreview {
    pub project_id: String,
    pub preset_id: String,
    pub command: String,
    pub working_directory: Option<String>,
    pub confirmation_required: bool,
    pub timeout_seconds: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandRun {
    pub id: String,
    pub project_id: String,
    pub preset_id: Option<String>,
    pub command_preview: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub exit_code: Option<i64>,
    pub status: String,
    pub output_tail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandOutputEvent {
    pub run_id: String,
    pub stream: String,
    pub data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandFinishedEvent {
    pub run_id: String,
    pub status: String,
    pub exit_code: Option<i64>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigImportChange {
    pub entity: String,
    pub id: String,
    pub name: String,
    pub action: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigImportSummary {
    pub creates: usize,
    pub updates: usize,
    pub conflicts: usize,
    pub warnings: usize,
    pub errors: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigImportPreview {
    pub valid: bool,
    pub schema_version: i64,
    pub summary: ConfigImportSummary,
    pub changes: Vec<ConfigImportChange>,
    pub yaml: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigImportApplyResult {
    pub applied_at: String,
    pub summary: ConfigImportSummary,
    pub backup_path: Option<String>,
}
