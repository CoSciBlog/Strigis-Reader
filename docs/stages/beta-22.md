# Strigis Reader 0.1.0-beta.22 · private prerelease

2026-12-23 · build 30 · application revision `53dd1f8b288a` · branch `codex/release-0.1.0-beta.22`

## Scope

[Large scans and library creation](large-scans.md) covers the removal of the aggregate network entry cutoff, larger folder budgets and queued initial indexing. Schema 13, backup format v1 and third-party versions remain unchanged.

## Verification

- All 84 Rust tests passed, including the loopback HTTPS fixture, the scaled workloads, concurrent library creation, deep local paths, large DAV responses and a partial network scan beyond 50,000 entries.
- All 44 frontend unit tests, 170 desktop and phone browser scenarios and seven release checks passed. Browser scenarios use simulated native commands and synthetic records. Tests created libraries during both startup and manual indexing, checked queue order across navigation and cancellation, and verified partial scan reporting.
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks, Gradle runtime dependency resolution and local documentation references passed. The pnpm audit and OSV inventory check reported no advisories.
- The portable Windows application migrated a disposable schema 12 profile, indexed 5,003 synthetic TXT files across two libraries, added one new book on relaunch, respected the other library’s startup opt-out and passed both database integrity checks.

## Package checks

The portable ZIP and installer contain unsigned Windows x64 binaries for the application revision. The Android ARM64 release APK passed identity, ABI, alignment and signature checks. Its certificate matches beta.21 and its version code increases from 29 to 30. The Android App Bundle passed validation and stays local. The tested frontend matched the final build byte for byte. Every frontend asset name was present in the APK. Inspection found no signing key files or user profile paths in the distribution.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.22-android-arm64-signed.apk | `92384e4c82a721387458eaa2f359f190eb334ad665d000633adc5f56f9b3aa65` |
| Strigis-Reader-0.1.0-beta.22-windows-x64-portable.zip | `3d7ae43828441ba7f74e14c3d42077624d19ef464a90a5a417a49213b1ff73a1` |
| Strigis-Reader-0.1.0-beta.22-windows-x64-setup.exe | `a6ed51071e0180399ab745a66c0a870f273e477ef49f443f265c5bff07d2d83f` |

## Limitations

This private prerelease relies on local verification. GitHub Actions reported a billing or spending limit on the preceding release. Vite reports chunk size warnings and Gradle reports deprecated APIs and Java 8 source and target options. The original Nextcloud instance, physical Android devices, installer upgrades, assistive technology and live cloud services still need acceptance testing. The inventory covers 681 packages with extracted license texts for 527. Review the remaining 154 before wider distribution. See the [acceptance checklist](../ACCEPTANCE.md).
