# Strigis Reader 0.1.0-beta.24 · private prerelease

2026-12-23 · build 32 · application revision `f6a320930ffa` · branch `codex/settings-network-backups`

## Scope

[Settings, network backups and daily logs](settings-and-logs.md) covers the new navigation, manual backups in saved DAV folders and local daily diagnostics. Schema 14 increases cache limits. Close the app and back up the full profile before upgrading. An older build cannot open the migrated database. Selective backup format v1 and third-party versions are unchanged.

## Verification

- All 88 Rust tests including normally ignored fixtures, 45 Vitest tests, 184 Playwright desktop and phone scenarios and seven release checks passed. Browser tests use a simulated native bridge. The native HTTPS fixture wrote and read a copy below a selected Nextcloud folder.
- Actionlint, Biome, vue-tsc, Vite, rustfmt, locked Clippy, version and documentation checks passed. Gradle runtime dependency resolution, pnpm audit and the OSV inventory check passed with no inventory changes or reported advisories.
- An overlapping Vite build was blocked. The browser suite ran against a separate copy of the release frontend.
- The portable Windows ZIP started and closed successfully with an isolated schema 13 profile. Startup migrated to schema 14, preserved 85 MiB and five cached reader sections, passed SQLite integrity checks, created a daily log and expired a synthetic old log.
- The [GitHub Actions branch run](https://github.com/CoSciBlog/Strigis-Reader/actions/runs/51302409479) could not start due to an account billing or spending limit. Verification was performed locally.

## Package checks

The x64 portable ZIP and installer contain unsigned Windows binaries. The Android ARM64 release APK passed identity, alignment and signature checks. Its certificate matches beta.23 and its version code increases from 31 to 32. The validated Android App Bundle stays local. The tested frontend matched the final build byte for byte. All frontend asset names were present in the APK. Inspection found no signing key files or user profile paths in the distribution.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.24-android-arm64-signed.apk | `8d737e5e3809fdc329e8f73072b4c65fdc769b4f8f37bab123329602fb9a1122` |
| Strigis-Reader-0.1.0-beta.24-windows-x64-portable.zip | `7aad98e8ad14369cf2dfcfda8ec99c5552da656a4a238d02614156d5531f7efa` |
| Strigis-Reader-0.1.0-beta.24-windows-x64-setup.exe | `fbe2cf681d8269b6d71898bbeec2730a7141a9376b673b7bc9a30bb82ff3b350` |

## Remaining checks

Live cloud accounts, installation over a previous Android release on physical hardware, Windows installer upgrades, accessibility and foldable devices remain unverified. Keep this release in the private testing channel.
