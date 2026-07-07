# OpsDock 0.1.0

Initial MVP release.

## Highlights

- Local SQLite storage for projects, servers, health results, command presets,
  command runs, payment items, and domain records.
- OS keychain-backed SSH credential references.
- SSH connection checks with fingerprint tracking.
- Manual HTTP, SSH, SSL expiry, and payment due health checks with aggregated
  project status.
- SFTP file browser with guarded text editing and remote backups.
- Interactive xterm.js SSH terminal.
- Command presets with template preview, confirmation, live output, cancel, and
  run history.
- YAML export/import for non-secret configuration with preview/apply.
- Secret-looking command output and history redaction.
- Automatic SQLite backup before YAML import apply.
- SSH/SFTP operations run outside the UI/IPC database lock to avoid freezing the
  desktop window while testing SSH or opening remote files.

## Test Results

- `cargo test`: 26 passed.
- `npm test`: 11 passed.
- `npm run build`: passed.
- `npm audit --omit=dev`: passed with 0 vulnerabilities.
- Browser smoke: Projects render and Import export/preview/apply passes.
- GitHub `Release` workflow builds macOS, Windows, and Linux bundles.

## Artifacts

- macOS: universal `.dmg` and `.app` bundle.
- Windows: NSIS setup `.exe` and `.msi` installer.
- Linux: `.deb` package and `.AppImage`.

## Publishing

Push tag `v0.1.0` or run the GitHub `Release` workflow manually with tag
`v0.1.0`, then verify and publish the generated draft release.

## Known Limitations

- Bundles are unsigned and may trigger macOS Gatekeeper or Windows SmartScreen
  warnings.
- Restore-from-backup UI is not implemented yet.
- Local Docker SSH integration fixture is not implemented yet.
- JavaScript bundle currently triggers a non-blocking Vite chunk-size warning.
