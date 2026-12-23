# Strigis Reader 0.1.0-beta.18 · private prerelease

2026-12-23 · build 26 · application revision `197d949ed5c7` · branch `codex/release-0.1.0-beta.18`

## Scope

[Library creation](subfolder-libraries.md) now supports a selection of direct subfolders with an optional parent prefix for both local and network sources. The [compact interface](compact-interface.md) includes cover rows on Home, smaller controls, denser shelves and portrait phone reading settings. Schema 13, backup format v1 and third-party dependency versions remain unchanged.

## Verification

- All 79 Rust tests passed, including the loopback HTTPS fixture, the scaled workloads, rollback on conflicts and the direct and saved network source checks.
- All 40 frontend unit tests, 162 desktop and phone browser scenarios and seven release checks passed. The browser scenarios use synthetic data and simulated native calls.
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks, Gradle runtime dependency resolution and local documentation references passed. The pnpm audit and OSV inventory check reported no advisories.
- The portable Windows application migrated a disposable schema 12 profile, indexed two libraries, respected the startup opt-out on relaunch and passed both database integrity checks.

## Package checks

Both Windows binaries match the application revision. The installer and portable ZIP are unsigned. The Windows linker reports import library creation. Vite reports stream compatibility and chunk size warnings. Gradle reports deprecated APIs.

The non-debuggable ARM64 APK passed signature, manifest, ABI and alignment checks. Its certificate matches beta.17 and its version code increases from 25 to 26. The local Android App Bundle passed validation. The final frontend matched the tested copy byte for byte and the APK contained every frontend asset name. The package inspection found no user home paths or signing key files.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.18-android-arm64-signed.apk | `782f2fb9d7e9df6ef542f5cdca21c044f52ba8dc9bc69a1db6bdb966e79bf951` |
| Strigis-Reader-0.1.0-beta.18-windows-x64-portable.zip | `5abe05c421eb508a667c7dcfe5d3eb33e78b861af2739464a6ae619af9cee634` |
| Strigis-Reader-0.1.0-beta.18-windows-x64-setup.exe | `d4172a35f13cdee1cc00980ed4634b420dc5757bc5ebdbb45a841faee82cb031` |

## Limitations

This testing prerelease uses local verification. GitHub Actions reported a billing or spending limit on the preceding release. The Android App Bundle stays local. Physical Android devices, installer upgrades, assistive technology and live cloud services still need acceptance testing. The inventory covers 681 packages with extracted license texts for 527. Review the remaining 154 before wider distribution. See the [acceptance checklist](../ACCEPTANCE.md).
