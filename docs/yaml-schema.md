# YAML Configuration Schema

The YAML export contains portable non-secret configuration. Secret material is
represented only by human-readable credential reference labels.

## Example

```yaml
schema_version: 1
servers:
  - id: srv-main
    name: Main production VPS
    host: 203.0.113.10
    port: 22
    user: deploy
    auth_method: key
    key_path: C:\Users\you\.ssh\id_ed25519
    credential_ref_label: main-production-key
    fingerprint: SHA256:example
    notes: Production host
projects:
  - id: project-api
    name: API
    environment: production
    server_id: srv-main
    remote_path: /srv/api
    repo_url: https://github.com/example/api
    health_url: https://api.example.com/health
    tags: [api, production]
    domains: [api.example.com]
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
```

## Top-Level Fields

- schema_version: integer, required.
- servers: array, required.
- projects: array, required.
- command_presets: array, optional.
- payments: array, optional.
- domains: array, optional.

Dates used by health checks are stored as `YYYY-MM-DD`.

## Merge Rules

- If a stable id exists, update by id.
- If a project id is missing, match by project name and server host.
- Import preview must show creates, updates, conflicts, and unresolved
  credential references.
- Unresolved credential references are imported as requiring configuration.
- Apply is allowed only when preview has no errors or conflicts.
- Unknown YAML fields are rejected instead of being ignored.
- Command preset templates and working directories must not contain literal
  secret-looking values such as `password=...`, `token: ...`, or `api_key=...`.
- The current UI imports pasted YAML and exports YAML into the editor; native
  open/save file picker integration is a follow-up.

## Secret Handling

Do not export:

- SSH private keys.
- SSH passphrases.
- Passwords.
- Tokens.
- Raw OS keychain identifiers that expose secret values.
