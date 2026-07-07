# Product Specification

## Goal

Build a local desktop application that helps a single operator track and manage
deployed projects on VPS servers through SSH.

The first version focuses on operational visibility and controlled actions:
project inventory, server inventory, status checks, remote file access, terminal
sessions, and repeatable command presets.

## Primary Users

- Solo developer or small team operator maintaining VPS-hosted projects.
- Technical owner who needs quick access to deployment status, files, logs, and
  routine commands.

## Core User Stories

- As an operator, I can add a VPS server and test SSH access before attaching
  projects to it.
- As an operator, I can add a project with environment, domains, repository,
  health URL, remote path, tags, and payment information.
- As an operator, I can filter and search projects by status, server, payment
  state, tag, domain, repository, or name.
- As an operator, I can run project health checks and see an aggregated status.
- As an operator, I can browse project files over SFTP and edit text files with
  a remote backup created before saving.
- As an operator, I can open an SSH terminal for a project server.
- As an operator, I can define command presets, preview rendered commands, and
  run them with live output and history.
- As an operator, I can export/import non-secret configuration as YAML.

## MVP Entities

### Project

Fields:

- id
- name
- environment
- server_id
- remote_path
- repo_url
- health_url
- status
- tags
- notes
- created_at
- updated_at

### Server

Fields:

- id
- name
- host
- port
- user
- auth_method
- key_path
- credential_ref
- fingerprint
- notes
- last_successful_check_at
- created_at
- updated_at

### Command Preset

Fields:

- id
- name
- scope
- project_id
- command_template
- working_directory
- timeout_seconds
- confirmation_required
- created_at
- updated_at

### Command Run

Fields:

- id
- project_id
- preset_id
- command_preview
- started_at
- finished_at
- exit_code
- status
- output_tail

### Payment Item

Fields:

- id
- project_id
- server_id
- name
- type
- due_date
- amount
- currency
- provider
- notes

### Domain Item

Fields:

- id
- project_id
- hostname
- ssl_expires_at
- registrar
- payment_item_id

## Status Model

Project status values:

- unknown: no checks have run yet.
- ok: project is reachable and has no critical warnings.
- warning: non-critical issue exists.
- down: health endpoint check failed.
- ssh_unreachable: server cannot be reached over SSH.
- payment_due: hosting, domain, SSL, or other payment is near due or overdue.
- ssl_expiring: SSL certificate is near expiration.

Status aggregation priority:

1. ssh_unreachable
2. down
3. payment_due
4. ssl_expiring
5. warning
6. ok
7. unknown

## MVP Screens

- Projects table
- Project details
- Server settings
- Remote file browser
- Terminal
- Command presets
- Command run history
- Import/export
- Settings

## Security Rules

- Secrets are never stored in SQLite.
- Secrets are never exported to YAML.
- Secrets are never written to command history or logs.
- YAML exports use credential reference labels only.
- Remote file writes create a backup before replacing the original file.
- Remote file writes verify the expected version before saving.
- SSH fingerprint changes require explicit user acknowledgement.

## Post-MVP

- Docker Compose UI.
- systemd log view.
- GitHub/GitLab integration.
- Notifications.
- Multi-step workflow presets.
- Rollback commands.
- Multi-user mode.
- Plugin system.
- Kubernetes and cloud provider integrations.
