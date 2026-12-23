# Strigis Reader 0.1.0-beta.21 · private prerelease

2026-12-23 · build 29 · application revision `b0968f535ab4` · branch `codex/release-0.1.0-beta.21`

## Scope

The [statistics image feature](statistics-images.md) adds JPEG previews for global, filtered and individual reading statistics with local resolution settings, save dialogs and native sharing. Schema 13, backup format v1 and third-party versions remain unchanged.

## Verification

- All 82 Rust tests passed, including the loopback HTTPS fixture, the scaled workloads and JPEG dimension and format checks.
- All 44 frontend unit tests, 166 desktop and phone browser scenarios and seven release checks passed. Browser scenarios use simulated native commands and synthetic records. Tests decoded the JPEG to verify cover pixels and dimensions, checked fallback artwork, and compared the native payload with the preview.
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks, Gradle runtime dependency resolution and local documentation references passed. The pnpm audit and OSV inventory check reported no advisories.
- The portable Windows application migrated a disposable schema 12 profile, indexed two libraries, respected the startup opt-out on relaunch and passed both database integrity checks.

## Package checks

The portable ZIP and installer contain unsigned Windows x64 binaries for the application revision. The Android ARM64 release APK passed identity, ABI, alignment and signature checks. Its certificate matches beta.20 and its version code increases from 28 to 29. The Android App Bundle passed validation and stays local. The tested frontend matched the final build byte for byte. Every frontend asset name was present in the APK. Inspection found no signing key files or user profile paths in the distribution.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.21-android-arm64-signed.apk | `c68ac2b04c61423e9fca66befcb9a872ddb15d09b93352f7168f0022381e2c74` |
| Strigis-Reader-0.1.0-beta.21-windows-x64-portable.zip | `ba30a0a56764332f96b40eb5791db5f379b18f26630de4ff56682340d2a06132` |
| Strigis-Reader-0.1.0-beta.21-windows-x64-setup.exe | `63a6ef2c0296c7846912cfed464bfe765e9ecbe0f4b36da4df6632e1b6376647` |

## Limitations

This private prerelease relies on local verification. GitHub Actions reported a billing or spending limit on the preceding release. The Windows linker reports import library creation, Vite reports stream compatibility and chunk size warnings, and Gradle reports deprecated APIs and Java 8 source and target options. Sharing to a receiving application, physical Android devices, installer upgrades, assistive technology and live cloud services still need acceptance testing. The inventory covers 681 packages with extracted license texts for 527. Review the remaining 154 before wider distribution. See the [acceptance checklist](../ACCEPTANCE.md).
