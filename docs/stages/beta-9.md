# Strigis Reader 0.1.0-beta.9 · private prerelease

2026-12-22 · build 17 · application revision `9eba5d4a26e2` · branch `codex/release-0.1.0-beta.9`

## Scope

This build includes the [collection changes](collections.md) from the local beta.8 packages and two follow-up changes. The Strigis logo stays visible as a Home link in the collapsed sidebar. Book details show the last saved reading position as a bar with a percentage. A higher furthest position appears separately. Marking a book unread hides the bar. Reset still requires confirmation and removes both positions.

The catalog stays at schema 10 and the backup format stays at v1. Beta.7 users can upgrade in place. Profiles from before beta.6 need a backup before the one-way upgrade. Collection ownership, remote file handling and sync scope are unchanged.

## Distribution boundaries

The private release targets Windows x64 and Android ARM64. The Windows builds have no Authenticode signature. The Android App Bundle remains local. A physical tablet upgrade, screen reader acceptance and testing against independent live servers remain pending. See the [acceptance checklist](../ACCEPTANCE.md).

The dependency inventory remains at 681 entries. The license collector found dedicated texts for 527 entries. The remaining 154 have declared licenses, including Android dependencies, Rust crates, platform alternatives and build tools. A wider distribution requires further notice review. No original books, signing credentials or local diagnostics belong in the release.

## Automated verification

- All 100 Edge Playwright cases passed on a separate copy of the production frontend. Coverage includes German and English progress, reset and backtracking, collection changes, sidebar resizing, reader and network workflows. Browser tests use synthetic data.
- All 65 Rust tests passed, including normally ignored integration and performance checks. All 30 Vitest and seven packaging tests passed.
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks, Gradle runtime dependency resolution and local documentation references passed. The pnpm audit and OSV inventory check reported no advisories.

## Package verification

The Windows installer payload and portable binary carry the release application revision. The APK contains the tested frontend and uses the beta.7 certificate. The local bundle passed validation. The notices ZIP includes five MPL Rust source archives. Archive checks found no user profile paths or signing material. Vite chunk-size and Gradle and Java deprecation warnings remain.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.9-android-arm64-signed.apk | `593e8e193e57ca65961986c2eda32cb2c8f534e87078fc77d22075af4ac4c81f` |
| Strigis-Reader-0.1.0-beta.9-windows-x64-portable.zip | `ff20f744102b8e3c3f0a650d507ed483652d50ee1965334ac37da4f408c81aef` |
| Strigis-Reader-0.1.0-beta.9-windows-x64-setup.exe | `97d301fef2711a503f191d2ae28557a5bee46ff1646b306b40903167a02ad1ee` |
