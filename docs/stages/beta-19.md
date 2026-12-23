# Strigis Reader 0.1.0-beta.19 · private prerelease

2026-12-23 · build 27 · application revision `694755d55ec4` · branch `codex/release-0.1.0-beta.19`

## Scope

[Reading statistics](reading-statistics.md) adds a Home summary, an interactive year and month report, book rankings and individual title reports. Existing activity data works without a migration. Schema 13, backup format v1 and third-party versions remain unchanged.

## Verification

- All 80 Rust tests passed, including the loopback HTTPS fixture, the scaled workloads and statistics projection checks.
- All 42 frontend unit tests, 162 desktop and phone browser scenarios and seven release checks passed. Browser scenarios use simulated native commands and synthetic records.
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks, Gradle runtime dependency resolution and local documentation references passed. The pnpm audit and OSV inventory check reported no advisories.
- The portable Windows application migrated a disposable schema 12 profile, indexed two libraries, respected the startup opt-out on relaunch and passed both database integrity checks.

## Package checks

The portable ZIP and installer contain unsigned Windows x64 binaries for the application revision. The Android ARM64 release APK passed identity, ABI, alignment and signature checks. Its certificate matches beta.18 and its version code increases from 26 to 27. The Android App Bundle passed validation and stays local. The tested frontend matched the final build byte for byte. Every frontend asset name was present in the APK. Inspection found no signing key files or user profile paths in the distribution.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.19-android-arm64-signed.apk | `f9c9f60475b0848de83b81950902ecdb7c8c3958b9cdd4b574705e8f21dd029b` |
| Strigis-Reader-0.1.0-beta.19-windows-x64-portable.zip | `83c3905e597c1fa6e5685e192c9ece3e07971856e6025d2ccc50051edf60769b` |
| Strigis-Reader-0.1.0-beta.19-windows-x64-setup.exe | `7d9bda9b35fa5ac0779c587a1beae5334fd70cab3a73ff77debf60e01768916e` |

## Limitations

This private prerelease relies on local verification. GitHub Actions reported a billing or spending limit on the preceding release. The Windows linker reports import library creation, Vite reports stream compatibility and chunk size warnings, and Gradle reports deprecated APIs. Physical Android devices, installer upgrades, assistive technology and live cloud services still need acceptance testing. The inventory covers 681 packages with extracted license texts for 527. Review the remaining 154 before wider distribution. See the [acceptance checklist](../ACCEPTANCE.md).
