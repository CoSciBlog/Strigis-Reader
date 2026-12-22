# Strigis Reader 0.1.0-beta.13 · private prerelease

2026-12-22 · build 21 · application revision `4d7e379cd957` · branch `codex/release-0.1.0-beta.13`

## Scope

Sync uses a browsable HTTPS WebDAV or Nextcloud folder for all libraries. Existing bindings are paused for explicit review. Schema 13 permits a destination with no library owner. Backup format v1 remains in use. The previous internal filename is retained for existing accounts. A fresh setup uses the fixed v1 name `reading`. Use a new folder to pair a legacy nonstandard name with a new installation.

The reader saves before automatic transfers. Windows bounds final shutdown and Android backgrounding can interrupt the last request. Duplicate content hashes are skipped. Collection memberships follow matching books and empty collections remain local. See [protocol and privacy](../SYNC_PROTOCOL.md) and [upgrade instructions](../../RELEASE_NOTES.md).

This release also includes direct reading, folder and book menus, all four folder layouts, single-source navigation, simplified library controls and decimal MB file sizes.

## Verification


- All 75 Rust tests passed, including the loopback HTTPS fixture, database migration, cross-library transfers and duplicate matching. All 36 frontend unit tests and seven release checks passed.
- All 128 browser scenarios passed in desktop and phone layouts against a snapshot of the production frontend. The initial run identified a null account list in the startup fixture. Returning the empty list used by the native bridge fixed both startup cases on both layouts. The full suite passed on rerun.
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks, Gradle runtime dependency resolution and local documentation references passed. The pnpm audit and OSV inventory check reported no advisories.
- Two portable launches upgraded a synthetic schema 12 database, indexed both libraries, respected the startup opt-out on relaunch and passed SQLite integrity checks. Both closes took under 200 ms without a configured server.

## Limitations

Windows x64 builds are unsigned. The signed ARM64 APK is intended for direct installation. The Android App Bundle stays local. Device testing on a physical Android tablet, Windows installer upgrades, assistive technology and live Nextcloud testing remain pending. The 681-entry inventory includes 527 packages with extracted license texts. Review the remaining 154 before wider distribution. Vite chunk-size, linker and Gradle warnings remain. See the [acceptance checklist](../ACCEPTANCE.md).

## Release package checks

The Windows executables match the application revision. The non-debuggable APK passed signer, manifest, ABI and alignment checks and uses the beta.12 certificate. The local Android bundle passed validation. The final frontend matched the tested copy byte for byte and the APK native library contained every expected frontend asset name. Package checks found no user home path or signing key files.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.13-android-arm64-signed.apk | `ae878e40a664e9dc0126028e43b37ba8bf7267353ea0e973f7dd9b7e25486b96` |
| Strigis-Reader-0.1.0-beta.13-windows-x64-portable.zip | `1d62d4af04f30d5f30b1a854466ef3c2a4e8eebcf065fcbb8a9b8e865610caae` |
| Strigis-Reader-0.1.0-beta.13-windows-x64-setup.exe | `3db7e25bb064f580251c62a53c7491630ef3105b8081dfeaaf0571b19c9a62f2` |
