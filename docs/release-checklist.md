# Release Checklist

Use this checklist before publishing an OpsDock release.

## Preflight

- Confirm `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, and
  `package.json` use the intended release version.
- Run `npm run release:check`.
- Run a browser smoke test for Projects and Import export/preview/apply.
- Push a version tag such as `v0.1.0`, or start the GitHub `Release` workflow
  manually with the intended tag.

## GitHub Release Artifacts

- Confirm the draft release is created for the intended tag.
- Confirm macOS artifacts include a universal `.dmg` and `.app` bundle.
- Confirm Windows artifacts include NSIS setup `.exe` and `.msi` installers.
- Confirm Linux artifacts include `.deb` and `.AppImage` bundles.
- Download each artifact family and confirm file names include version `0.1.0`.

## macOS Verification

- Install or mount the `.dmg` on macOS when available.
- Launch the app and verify Gatekeeper warning text is expected for an unsigned
  build.
- Confirm SQLite storage initializes and the app opens the Projects screen.

## Windows Verification

- Install on a clean Windows profile when available.
- Launch from Start Menu and verify no console window opens.
- Confirm SQLite storage initializes and the app opens the Projects screen.
- Run YAML export/preview/apply and confirm a backup path is shown.

## Linux Verification

- Install the `.deb` on a Debian/Ubuntu profile when available.
- Launch the `.AppImage` on a clean Linux profile when available.
- Confirm SQLite storage initializes and the app opens the Projects screen.

## Release Notes

- Summarize major features and security behavior.
- List known limitations, especially unsigned installer warnings.
- Attach generated macOS, Windows, and Linux artifacts.
- Record test command results.
