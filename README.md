# OpsDock

A local desktop application for managing deployed projects on VPS servers over SSH.

The MVP is a single-user Tauri + React application with local SQLite storage, OS
keychain-backed secrets, YAML import/export, remote project status checks, SFTP
file editing, an SSH terminal, and command presets.

## Development Stages

1. Product specification, screens, API contract, and YAML schema.
2. Tauri v2 + React + TypeScript bootstrap.
3. SQLite persistence and core models.
4. Projects table and editing UI.
5. Keychain and SSH connection checks.
6. Health checks and aggregated project status.
7. SFTP file browser and guarded remote editing.
8. Interactive SSH terminal.
9. Command presets and run history.
10. YAML import/export.
11. Security hardening.
12. Tests.
13. Packaging and release.

## MVP Boundaries

Included:

- Projects and servers CRUD.
- SSH credential references with secrets stored outside the database.
- Manual HTTP, SSH, SSL expiry, and payment due health checks with aggregated
  project status.
- SFTP file browsing and text file editing with backup/conflict protection.
- xterm.js-powered SSH terminal.
- Command presets with preview, confirmation, live output, and run history.
- YAML export/import without secrets.

Excluded from MVP:

- Kubernetes.
- Multi-user/team mode.
- Cloud synchronization.
- Full CI/CD platform features.
- Web version.
- Full remote IDE features such as global server search, chmod/chown, diff tabs.

## Scripts

- `npm run dev` - start the Vite web preview on `127.0.0.1:1421`.
- `npm test` - run frontend unit and component tests with Vitest.
- `npm run build` - type-check and build the React frontend.
- `npm run release:check` - run frontend tests, frontend production build, and
  Rust tests.
- `npm run tauri -- build --no-bundle` - build the desktop executable without
  creating an installer.
- `npm run tauri:build:mac` - build local macOS `.app` and `.dmg` bundles.
- `npm run tauri:build:windows` - build local Windows NSIS and MSI installers.
- `npm run tauri:build:linux` - build local Linux DEB and AppImage bundles.
- `cargo check` from `src-tauri` - check the Rust/Tauri backend.
- `cargo test` from `src-tauri` - run Rust unit tests.

Remote file editing uses SFTP over the configured SSH connection. Text saves are
guarded by metadata versions and create backups under `.codex-devops-backups`.
Command presets render project/server variables, run over the configured SSH
connection, stream live output, and store bounded run history in SQLite.
Command output and history are redacted for common secret-looking values, and
YAML import creates a SQLite backup before applying changes.

## Release

GitHub Actions builds unsigned release bundles for macOS, Windows, and Linux.
Push a version tag such as `v0.1.0`, or run the `Release` workflow manually, and
GitHub will create a draft release with platform artifacts attached.

Expected artifacts:

- macOS: universal `.dmg` and `.app` bundle.
- Windows: NSIS setup `.exe` and `.msi` installer.
- Linux: `.deb` package and `.AppImage`.

Before publishing the draft release, run `npm run release:check` locally and
review `docs/release-checklist.md`.

The bundles are unsigned for now, so macOS Gatekeeper and Windows SmartScreen may
show warnings until code signing is configured.
