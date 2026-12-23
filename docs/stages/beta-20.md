# Strigis Reader 0.1.0-beta.20 · private prerelease

2026-12-23 · build 28 · application revision `5e22d2f6cfe8` · branch `codex/release-0.1.0-beta.20`

## Scope

[Startup and shelf performance](performance.md) covers deferred view loading, direct reading by book and library, shared artwork requests and safeguards against stale responses. Schema 13, backup format v1 and third-party versions remain unchanged.

## Verification

- All 81 Rust tests passed, including the loopback HTTPS fixture, the scaled workloads and direct reading scope checks.
- All 43 frontend unit tests, 164 desktop and phone browser scenarios and seven release checks passed. Browser scenarios use simulated native commands and synthetic records. Two additional local checks delayed the first shelf response until after the startup scans finished. Both desktop and phone layouts refreshed the shelf.
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks, Gradle runtime dependency resolution and local documentation references passed. The pnpm audit and OSV inventory check reported no advisories.
- The portable Windows application migrated a disposable schema 12 profile, indexed two libraries, respected the startup opt-out on relaunch and passed both database integrity checks.

## Package checks

The portable ZIP and installer contain unsigned Windows x64 binaries for the application revision. The Android ARM64 release APK passed identity, ABI, alignment and signature checks. Its certificate matches beta.19 and its version code increases from 27 to 28. The Android App Bundle passed validation and stays local. The tested frontend matched the final build byte for byte. Every frontend asset name was present in the APK. Inspection found no signing key files or user profile paths in the distribution.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.20-android-arm64-signed.apk | `1204d364d5a17ca21f5407f68b6916ebf978bcc457767a4e21b16c5e60231113` |
| Strigis-Reader-0.1.0-beta.20-windows-x64-portable.zip | `9a39895249441067e461cc6b7e85860c16af36256a79a10979b98a1eaaa85db8` |
| Strigis-Reader-0.1.0-beta.20-windows-x64-setup.exe | `6ca938eb8e9b869519797a9f4f01f831ba6c24673d89baebc60a01800f4e6f7e` |

## Limitations

This private prerelease relies on local verification. GitHub Actions reported a billing or spending limit on the preceding release. The Windows linker reports import library creation, Vite reports stream compatibility and chunk size warnings, and Gradle reports deprecated APIs and Java 8 source and target options. Physical Android devices, installer upgrades, assistive technology and live cloud services still need acceptance testing. The inventory covers 681 packages with extracted license texts for 527. Review the remaining 154 before wider distribution. See the [acceptance checklist](../ACCEPTANCE.md).
