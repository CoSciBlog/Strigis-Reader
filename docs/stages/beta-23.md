# Strigis Reader 0.1.0-beta.23 · private prerelease

2026-12-23 · build 31 · application revision `32593402192b` · branch `codex/offline-library-downloads`

## Scope

[Offline downloads](offline-downloads.md) adds explicit caching of network books, folders and subfolders. The database remains at schema 13. Backup format v1 and third-party versions are unchanged.

## Verification

- All 84 Rust tests, 45 frontend unit tests, 180 desktop and phone browser scenarios and seven release checks passed. Browser tests use simulated native commands. Coverage includes downloads during scans, cancellation, nested folder selection, damaged input, offline reuse and reading progress.
- Actionlint, Biome, vue-tsc, Vite, rustfmt, locked Clippy, version and documentation checks passed. Gradle runtime dependency resolution, pnpm audit and the OSV inventory check passed with no inventory changes or reported advisories.
- The first portable Windows startup test timed out after indexing the first library during parallel builds. Database integrity passed. With the same package and a fresh disposable schema 12 profile after builds finished, migration and indexing succeeded for both libraries and all 5,003 synthetic TXT files. Relaunch added one new book and respected the second library's startup opt-out. Both integrity checks passed.

## Package checks

The x64 portable ZIP and installer contain unsigned Windows binaries for the application revision. The Android ARM64 release APK passed identity, ABI, alignment and signature checks. Its certificate matches beta.22 and its version code increases from 30 to 31. The Android App Bundle passed validation and stays local. The tested frontend matched the final build byte for byte. All frontend asset names were present in the APK. Inspection found no signing key files or user profile paths in the distribution.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.23-android-arm64-signed.apk | `0e25306852083d622bf3367f6889ea70de01521dcdf2d30a18e3aff5448360ef` |
| Strigis-Reader-0.1.0-beta.23-windows-x64-portable.zip | `b622508b908df5daa6f1369456bd77385dce2eae8c6fc6cd5facca41075085b3` |
| Strigis-Reader-0.1.0-beta.23-windows-x64-setup.exe | `df2144e969783274e28ef9554beb6cdcdeddc2e15ad1e183602e6a4b29839a25` |

## Limitations

This private prerelease relies on local verification. GitHub Actions reported an account billing or spending limit on the preceding release. Vite reports large chunks and Gradle reports deprecated APIs and Java 8 source and target options. Live network providers, physical Android devices, installer upgrades and assistive technology still need acceptance testing. The inventory covers 681 packages with extracted license texts for 527. Review the remaining 154 before wider distribution. See the [acceptance checklist](../ACCEPTANCE.md).
