<p align="center">
  <img src="public/brand/opsdock-icon.svg" alt="OpsDock" width="96" />
</p>

<h1 align="center">OpsDock</h1>

<p align="center">
  A local desktop control panel for managing VPS projects over SSH.
</p>

<p align="center">
  <img alt="macOS" src="https://img.shields.io/badge/macOS-universal-252B38?logo=apple&logoColor=white" />
  <img alt="Windows" src="https://img.shields.io/badge/Windows-x64-3164E8?logo=windows&logoColor=white" />
  <img alt="Linux" src="https://img.shields.io/badge/Linux-DEB%20%7C%20AppImage-1FB8AA?logo=linux&logoColor=white" />
</p>

## Download

| Platform | Builds |
| --- | --- |
| macOS | [DMG](https://github.com/itsdenawa/ops-dock/releases/download/v0.1.0/OpsDock_0.1.0_universal.dmg) · [App bundle](https://github.com/itsdenawa/ops-dock/releases/download/v0.1.0/OpsDock_universal.app.tar.gz) |
| Windows | [Setup EXE](https://github.com/itsdenawa/ops-dock/releases/download/v0.1.0/OpsDock_0.1.0_x64-setup.exe) · [MSI](https://github.com/itsdenawa/ops-dock/releases/download/v0.1.0/OpsDock_0.1.0_x64_en-US.msi) |
| Linux | [AppImage](https://github.com/itsdenawa/ops-dock/releases/download/v0.1.0/OpsDock_0.1.0_amd64.AppImage) · [DEB](https://github.com/itsdenawa/ops-dock/releases/download/v0.1.0/OpsDock_0.1.0_amd64.deb) |

Downloads become public after the draft release is published. Builds are unsigned
for now, so macOS Gatekeeper and Windows SmartScreen may show warnings.

## What You Can Do

- Manage local records for projects, servers, and SSH credential references.
- Store secrets in the OS keychain instead of the app database.
- Run manual HTTP, SSH, SSL expiry, and payment due checks.
- Browse and edit remote text files over SFTP with backup and conflict guards.
- Open interactive SSH terminal sessions.
- Create reusable command presets with variable previews, confirmation, live
  output, cancellation, and run history.
- Import and export non-secret YAML configuration.

## Development

- `npm run dev` - start the Vite preview on `127.0.0.1:1421`.
- `npm test` - run frontend unit and component tests with Vitest.
- `npm run build` - type-check and build the React frontend.
- `npm run release:check` - run frontend tests, frontend production build, and
  Rust tests.
- `npm run tauri -- build --no-bundle` - build the desktop executable without
  creating an installer.
- `npm run tauri:build:mac` - build local macOS `.app` and `.dmg` bundles.
- `npm run tauri:build:windows` - build local Windows NSIS and MSI installers.
- `npm run tauri:build:linux` - build local Linux DEB and AppImage bundles.

## Release Builds

GitHub Actions builds unsigned release bundles for macOS, Windows, and Linux.
Push a version tag such as `v0.1.0`, or run the `Release` workflow manually, and
GitHub will create a draft release with platform artifacts attached.

Before publishing a draft release, run `npm run release:check` locally and review
`docs/release-checklist.md`.
