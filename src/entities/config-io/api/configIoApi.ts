import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime } from "../../../shared/api/runtime";
import type {
  ConfigImportApplyResult,
  ConfigImportPreview,
} from "../model/types";

export async function exportConfigYaml(): Promise<string> {
  if (!isTauriRuntime()) {
    return sampleYaml;
  }

  return invoke<string>("config_export_yaml");
}

export async function previewConfigImport(
  yaml: string,
): Promise<ConfigImportPreview> {
  if (!isTauriRuntime()) {
    return previewWebYaml(yaml);
  }

  return invoke<ConfigImportPreview>("config_import_yaml_preview", { yaml });
}

export async function applyConfigImport(
  importPlan: ConfigImportPreview,
): Promise<ConfigImportApplyResult> {
  if (!isTauriRuntime()) {
    return {
      appliedAt: new Date().toISOString(),
      summary: importPlan.summary,
      backupPath: "web-preview/backups/ops-dock.sqlite3",
    };
  }

  return invoke<ConfigImportApplyResult>("config_import_yaml_apply", { importPlan });
}

function previewWebYaml(yaml: string): ConfigImportPreview {
  const trimmed = yaml.trim();

  if (!trimmed) {
    throw { code: "validation_error", message: "YAML content is required" };
  }

  const hasSchema = trimmed.includes("schema_version: 1");
  const changes = [
    {
      entity: "server",
      id: "srv-main",
      name: "Main production VPS",
      action: trimmed.includes("srv-main") ? "update" : "create",
      message: "Server is ready to import",
    },
    {
      entity: "project",
      id: "project-api",
      name: "API",
      action: trimmed.includes("project-api") ? "update" : "create",
      message: "Project is ready to import",
    },
  ];

  if (!hasSchema) {
    changes.unshift({
      entity: "config",
      id: "schema_version",
      name: "Schema version",
      action: "error",
      message: "Unsupported or missing YAML schema version",
    });
  }

  const summary = {
    creates: changes.filter((change) => change.action === "create").length,
    updates: changes.filter((change) => change.action === "update").length,
    conflicts: changes.filter((change) => change.action === "conflict").length,
    warnings: changes.filter((change) => change.action === "warning").length,
    errors: changes.filter((change) => change.action === "error").length,
  };

  return {
    valid: summary.errors === 0 && summary.conflicts === 0,
    schemaVersion: hasSchema ? 1 : 0,
    summary,
    changes,
    yaml: trimmed,
  };
}

const sampleYaml = `schema_version: 1
servers:
  - id: srv-main
    name: Main production VPS
    host: 203.0.113.10
    port: 22
    user: deploy
    auth_method: key
    key_path: C:\\Users\\you\\.ssh\\id_ed25519
    credential_ref_label: main-production-key
    fingerprint: SHA256:example
projects:
  - id: project-api
    name: API
    environment: production
    server_id: srv-main
    remote_path: /srv/api
    repo_url: https://github.com/example/api
    health_url: https://api.example.com/health
    tags: [api, production]
command_presets:
  - id: preset-redeploy
    name: Redeploy
    scope: project
    project_id: project-api
    command_template: git pull && docker compose up -d --build
    working_directory: "{{project.remote_path}}"
    timeout_seconds: 600
    confirmation_required: true
payments:
  - id: payment-hosting
    project_id: project-api
    name: VPS hosting
    type: hosting
    due_date: "2026-07-01"
    amount: 12
    currency: USD
    provider: ExampleHost
domains:
  - id: domain-api
    project_id: project-api
    hostname: api.example.com
    ssl_expires_at: "2026-09-01"
    registrar: ExampleRegistrar
    payment_item_id: payment-hosting
`;
