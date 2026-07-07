# Tauri API Contract

All commands return serializable JSON values and use structured error responses.

## Error Shape

```ts
type AppError = {
  code: string;
  message: string;
  details?: unknown;
};
```

## Projects

```text
projects_list(filter)
project_get(id)
project_save(input)
project_delete(id)
```

## Servers and Credentials

```text
servers_list()
server_save(input)
server_delete(id)
server_test_connection(id | input)
server_accept_fingerprint(id, fingerprint)
credentials_save_ref(input)
credentials_delete_ref(id)
```

`server_test_connection` performs an SSH handshake, records the first observed
SHA-256 host fingerprint, warns on fingerprint changes, and attempts
authentication for password, private-key, and SSH agent modes. Secrets are read
from the OS keychain by `credentialRef`; private-key auth uses `keyPath` plus an
optional keychain passphrase. Agent auth uses `SSH_AUTH_SOCK`, the standard
Windows OpenSSH named pipe, or Pageant depending on the platform.

`server_accept_fingerprint` updates only the trusted host fingerprint for the
selected server after the user has reviewed a changed fingerprint warning.

## Health Checks

```text
health_run_project_check(project_id)
health_run_all_checks()
health_get_latest(project_id)
```

`health_run_project_check` performs the currently wired MVP checks for a single
project: HTTP GET against `healthUrl`, SSH reachability/authentication through
the linked server, SSL expiry from `domain_items.ssl_expires_at`, and payment
warnings from `payment_items.due_date`. SSL warns at 30 days or less; payments
warn at 14 days or less, including overdue items. The command stores the latest
result and updates `projects.status`.

`health_run_all_checks` runs the same flow for every project. `health_get_latest`
returns the latest stored result for a project or `null`.

## Remote Files

```text
remote_list_dir(project_id, path)
remote_read_file(project_id, path)
remote_write_file(project_id, path, content, expected_version)
```

Remote file commands open an SFTP subsystem through the linked project's server.
Paths are interpreted relative to the project's `remotePath` and cannot traverse
above that root. `remote_read_file` returns UTF-8 text for editable files and
marks binary or oversized files as protected from text editing.

`remote_write_file` checks `expected_version` against the current remote
metadata before writing. When the version matches, it writes a backup copy under
`.codex-devops-backups` and then overwrites the target file.

## Terminal

```text
terminal_open(project_id, cols?, rows?)
terminal_write(session_id, data)
terminal_resize(session_id, cols, rows)
terminal_close(session_id)
```

Events:

```text
terminal_output
terminal_closed
```

`terminal_open` resolves the project and linked server, authenticates through
the existing SSH stack, opens a session channel, requests an `xterm-256color`
PTY, and starts an interactive shell. `cols` and `rows` are optional and are
clamped to reasonable terminal bounds.

`terminal_write` forwards raw xterm input to stdin. `terminal_resize` forwards
PTY window changes. `terminal_close` closes the session if it is still active
and removes it from the in-memory session registry.

`terminal_output` carries `{ sessionId, stream, data }` where `stream` is
`stdout`, `stderr`, or `system`. `terminal_closed` carries `{ sessionId,
exitStatus, message }` after the SSH shell exits, is closed by the user, or
fails during setup.

## Presets

```text
presets_list(project_id?)
preset_save(input)
preset_delete(id)
preset_preview(project_id, preset_id)
preset_run(project_id, preset_id)
command_runs_list(project_id)
command_run_cancel(run_id)
```

Events:

```text
command_output
command_finished
```

`presets_list` returns global presets plus project-scoped presets for the
selected project when `project_id` is provided. `preset_save` accepts name,
scope, optional `projectId`, command template, optional working directory,
timeout, and confirmation flag. Project-scoped presets must reference an
existing project.

`preset_preview` renders supported project/server template variables without
executing anything. Supported variables are `{{project.name}}`,
`{{project.environment}}`, `{{project.remote_path}}`, `{{project.repo_url}}`,
`{{repo.url}}`, `{{project.health_url}}`, `{{server.name}}`,
`{{server.host}}`, `{{server.user}}`, and `{{server.port}}`.
Preview output is redacted for common literal secret-looking values before it is
returned to the UI.

`preset_run` creates a `command_runs` record, opens an authenticated SSH exec
channel on the linked project server, streams stdout/stderr through
`command_output`, and stores status, exit code, finish time, and a bounded output
tail. Working directories are executed as a shell `cd ... && command` prefix
after template rendering. Live output and persisted output tails are redacted
before leaving the backend. Preset persistence rejects command templates or
working directories that contain literal secret-looking values.

`command_run_cancel` requests cancellation for an active in-memory run.
`command_finished` carries `{ runId, status, exitCode, message }` where status
is `success`, `failed`, `cancelled`, or `timeout`.

## Import/Export

```text
config_export_yaml()
config_import_yaml_preview(yaml)
config_import_yaml_apply(import_plan)
```

`config_export_yaml` serializes non-secret portable configuration using schema
version `1`. The export includes servers, projects, command presets, payment
records, and domain records. Server secrets are never exported; the portable
field is `credential_ref_label`.

`config_import_yaml_preview` parses YAML, validates schema version and linked
references, then returns `{ valid, schemaVersion, summary, changes, yaml }`.
Changes are classified as `create`, `update`, `warning`, `conflict`, or `error`.
Warnings include credential reference labels that do not yet exist in the OS
keychain.

`config_import_yaml_apply` accepts the preview object returned by the preview
command and applies only valid plans. It saves servers, projects, command
presets, payments, and domains through SQLite. Projects with no stable id are
matched by project name plus linked server host when possible. Before applying a
valid plan, the app creates a SQLite backup and returns `backupPath` in the
apply result.
