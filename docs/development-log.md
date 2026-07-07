# Development Log

## Completed

### Stage 1. Product Specification

- Added MVP product specification.
- Added screen list and Tauri API contract.
- Added initial YAML configuration schema.
- Added README with MVP scope.

### Stage 2. Project Bootstrap

- Added Tauri v2 + React + TypeScript structure.
- Added Vite config on `127.0.0.1:1421` to avoid the existing local app on
  `1420`.
- Added base operational layout with sidebar, metrics, project table, detail
  panel, and quick actions.
- Added minimal Tauri `app_health` command.
- Added Windows icon required by Tauri resource generation.
- Verified frontend build, Rust check, browser preview, mobile layout, and
  desktop build without bundle.

### Stage 3. SQLite And Core Models

- Chose `rusqlite` with bundled SQLite.
- Added migrations for `servers`, `projects`, and `app_meta`.
- Added repository functions for server/project CRUD.
- Added demo seed data on first app startup.
- Added Tauri commands:
  - `projects_list`
  - `project_get`
  - `project_save`
  - `project_delete`
  - `servers_list`
  - `server_save`
  - `server_delete`
- Connected frontend project/server queries to Tauri commands with web-preview
  fallback data.
- Added Rust unit tests for save/list, filtering, and delete protection.

### Stage 4. Projects Table UI

- Added controlled project search plus status, server, and tag filters.
- Added project create, edit, and delete workflows.
- Added server list, details, create, edit, and delete workflows.
- Added guarded delete confirmation inside the detail panel.
- Added user-facing loading, empty, and error states.
- Added in-memory web-preview CRUD fallback matching the Tauri command API.
- Verified desktop and mobile layouts in the in-app browser.

### Frontend Architecture

- Restructured the React frontend toward Feature-Sliced Design:
  - `app` for providers, global model, styles, and root orchestration.
  - `entities` for project/server types, options, mock data, status UI, and API.
  - `features` for project and server form workflows.
  - `pages` for Projects and Servers screens.
  - `widgets` for the application shell.
  - `shared` for cross-cutting API helpers, UI primitives, and utilities.
- Removed the previous top-level `App.tsx`, `types.ts`, `api`, `data`, and
  `store` files after migrating their responsibilities.

### Stage 5. Keychain And SSH

- Added OS keychain-backed credential reference commands:
  - `credentials_save_ref`
  - `credentials_delete_ref`
  - `credentials_has_ref`
- Added `server_test_connection` Tauri command.
- Added TCP SSH reachability and SSH banner detection with a five-second timeout.
- Added successful SSH reachability timestamp updates for servers.
- Added GUI controls for saving/clearing the current server credential secret in
  the OS keychain.
- Added GUI feedback for SSH reachability, SSH banner, and fingerprint recording
  status.
- Added `russh` with the `ring` crypto backend for real SSH handshake,
  password authentication, and private-key authentication without requiring
  system OpenSSL, Perl, or NASM.
- Added `key_path` server configuration and a SQLite migration for existing
  local databases.
- Added real SHA-256 host fingerprint extraction, first-seen fingerprint
  recording, and changed-fingerprint warnings.
- Added authorization-specific GUI feedback through `authStatus`,
  `authenticated`, and current fingerprint fields.
- Added explicit fingerprint trust flow:
  - `server_accept_fingerprint`
  - `acceptServerFingerprint`
  - guarded `Trust fingerprint` UI action shown only for changed fingerprints.
- Added SSH agent authentication for `agent` servers:
  - `SSH_AUTH_SOCK` on Unix-like systems.
  - `SSH_AUTH_SOCK` named pipes, the standard OpenSSH agent named pipe, and
    Pageant on Windows.
  - Public-key and OpenSSH certificate identities are tried until one succeeds.

### Stage 6. Health Checks

- Added backend health result models and latest-result persistence in SQLite.
- Added Tauri commands:
  - `health_run_project_check`
  - `health_run_all_checks`
  - `health_get_latest`
- Added HTTP health endpoint checks with a five-second timeout through
  `reqwest` and Rustls TLS.
- Reused the SSH connection probe as the SSH reachability portion of project
  health checks.
- Added project status aggregation and automatic `projects.status` updates.
- Added frontend API methods and web-preview health simulation.
- Connected the project detail `Check` action to manual health refresh and
  latest-result display.
- Added unit tests for health status aggregation.
- Added SQLite `domain_items` and `payment_items` tables with demo seed records.
- Added SSL expiry status from domain `ssl_expires_at` values with a 30-day
  warning threshold.
- Added payment due status from payment `due_date` values with a 14-day warning
  threshold.
- Added unit tests for domain/payment health input loading and due-date
  warnings.

### Stage 7. SFTP File Browser

- Added `russh-sftp` transport on top of the existing authenticated SSH session.
- Added Tauri commands:
  - `remote_list_dir`
  - `remote_read_file`
  - `remote_write_file`
- Added remote path normalization that keeps file operations under the project
  `remote_path`.
- Added text/binary detection and a 512 KiB text preview limit.
- Added guarded writes with `expectedVersion` conflict detection.
- Added automatic backups under `.codex-devops-backups` before overwriting a
  remote file.
- Added the Files screen with project selection, directory navigation, text
  preview/editing, save action, and web-preview mock data.
- Added Rust unit tests for remote path normalization and binary detection.

### Stage 8. Interactive SSH Terminal

- Added `@xterm/xterm` and `@xterm/addon-fit` for the terminal UI.
- Added backend terminal session management with one SSH shell channel per
  opened project terminal.
- Added Tauri commands:
  - `terminal_open`
  - `terminal_write`
  - `terminal_resize`
  - `terminal_close`
- Added Tauri events:
  - `terminal_output`
  - `terminal_closed`
- Wired terminal sessions to the existing SSH authentication stack, including
  password, private key, and SSH agent modes.
- Added PTY allocation with `xterm-256color`, resize propagation, stdin writes,
  stdout/stderr forwarding, close handling, and session cleanup.
- Added the Terminal screen with project selection, open/close/reset controls,
  fit-on-resize behavior, and live output rendering.
- Added web-preview terminal mock behavior for local browser validation outside
  the Tauri runtime.
- Restored SSH connection-test semantics so auth failures remain `auth_failed`
  instead of being reported as unreachable.

### Stage 9. Command Presets

- Added SQLite persistence for `command_presets` and `command_runs`.
- Added demo command presets for redeploy, Docker Compose status, and service
  restart.
- Added Tauri commands:
  - `presets_list`
  - `preset_save`
  - `preset_delete`
  - `preset_preview`
  - `preset_run`
  - `command_runs_list`
  - `command_run_cancel`
- Added Tauri events:
  - `command_output`
  - `command_finished`
- Added command template rendering for project/server metadata:
  - `{{project.name}}`
  - `{{project.environment}}`
  - `{{project.remote_path}}`
  - `{{project.repo_url}}`
  - `{{repo.url}}`
  - `{{project.health_url}}`
  - `{{server.name}}`
  - `{{server.host}}`
  - `{{server.user}}`
  - `{{server.port}}`
- Added SSH exec-based command runs with live stdout/stderr events, timeout,
  cancellation, exit status mapping, and output-tail persistence.
- Added the Presets screen with project selection, preset list, editor, preview,
  confirmation flow, live output panel, cancel action, and run history.
- Added web-preview preset simulation for browser validation outside the Tauri
  runtime.
- Added Rust unit tests for preset persistence/filtering and template rendering.

### Stage 10. YAML Import/Export

- Added `serde_yaml` for portable configuration serialization.
- Added YAML export for non-secret configuration:
  - servers with `credential_ref_label` instead of secret values.
  - projects.
  - command presets.
  - payment records.
  - domain records.
- Added Tauri commands:
  - `config_export_yaml`
  - `config_import_yaml_preview`
  - `config_import_yaml_apply`
- Added import preview with create/update/conflict/warning/error summary.
- Added validation for schema version, duplicate ids, linked server/project/
  payment references, project-scoped presets, and missing local credential refs.
- Added import apply flow that saves servers, projects, presets, payments, and
  domains through the existing SQLite repository layer.
- Added project merge support for YAML projects without ids by matching project
  name plus server host when the linked server already exists locally.
- Added the Import screen with YAML editor, export, preview, apply, summary, and
  change list.
- Added web-preview import/export simulation for browser validation.
- Added Rust unit tests for export secret shape and import preview/apply.

### Stage 11. Security Hardening

- Added a shared redaction helper for common secret-looking values such as
  `password=...`, `token: ...`, `api_key=...`, and authorization bearer/basic
  values.
- Redacted live command output before emitting `command_output` events.
- Redacted command output tails before persisting run history in SQLite.
- Redacted failed command messages before showing them in events/history.
- Redacted command previews shown to the UI while preserving raw rendered
  commands only inside the short-lived execution path.
- Blocked command preset persistence when the command template or working
  directory contains literal secret-looking values.
- Added strict YAML parsing with unknown-field rejection so unsupported secret
  fields such as `password` are not silently accepted.
- Added import-preview validation for command presets that contain literal
  secret-looking values.
- Added automatic SQLite backup before `config_import_yaml_apply`; the backup
  path is returned to the UI after a successful import.
- Added Rust unit tests for redaction, preset secret rejection, unknown YAML
  fields, and import/export safety cases.

### Stage 12. Tests

- Added Vitest, Testing Library, jsdom, and `npm test` for frontend unit and
  component testing.
- Added frontend unit tests for project health status aggregation and summary
  selection.
- Extracted web-preview health aggregation into the project model layer so the
  behavior can be tested without API/UI coupling.
- Added component tests for the Projects page table, selected project health
  probes, empty filtered state, and controlled filter callbacks.
- Added component tests for the Import screen export, preview, apply flow, and
  backup path rendering.
- Extended Rust health aggregation tests for payment-before-SSL precedence and
  unknown/ok fallback behavior.
- Re-ran backend tests, frontend tests, frontend build, and browser smoke for
  Projects plus Import export/preview/apply.

### Stage 13. Packaging and Release

- Generated a full Tauri icon set from `public/brand/opsdock-icon-square.svg`.
- Added explicit bundle metadata in `tauri.conf.json`, including Windows NSIS
  and MSI targets, app category, descriptions, publisher, icon paths, and
  downgrade prevention.
- Renamed the app to OpsDock and wired the OpsDock icon/wordmark into the
  desktop UI, favicon, native icons, database filename, keychain service, and
  release metadata.
- Built Windows installers:
  - NSIS setup executable.
  - MSI installer.
- Verified the release binary uses the `Windows GUI` subsystem so launching it
  does not open an extra console window.
- Added release checklist documentation.
- Added release notes for version `0.1.0` with artifact paths, sizes, hashes,
  test results, and known limitations.
- Moved long-running SSH, SFTP, and health-check commands to blocking worker
  tasks with per-task SQLite connections so Files and Test SSH no longer hold
  the shared UI command database lock while network operations are in flight.
- Rebuilt release binary and installer artifacts after the freeze fix.

## Next

### Stage 13 Follow-Up. Release Hardening

- Add file picker integration for opening/saving YAML files.
- Add richer conflict resolution controls before apply.
- Add explicit restore-from-backup UI.
- Add frontend tests for project/server forms and command presets.
- Add E2E smoke coverage for project/server/files/terminal/presets/import.
- Add optional integration tests with a local SSH server fixture.
- Validate installer install/uninstall on a clean Windows profile.
- Add code signing for Windows installers.
