# Strigis Reader 0.1.0-beta.17 · private prerelease

2026-12-23 · build 25 · application revision `54dfed005b61` · branch `codex/release-0.1.0-beta.17`

## Scope

[Home](home-covers.md) opens on the shelves and shows covers for recently opened and recently added books. The banner and Quick jump are gone. Libraries and collections share [navigation and management controls](collections.md#shared-shelf-controls). [Folder previews](library-folders.md#first-book-covers) use the first matching book. [Rescan](library-editor.md#manual-rescan) checks for new files and refreshes generated artwork while preserving custom covers. Schema 13, backup format v1 and third-party dependency versions are unchanged.

## Verification

- All 77 Rust tests passed, including the normally skipped workload and loopback HTTPS tests. All 40 frontend unit tests and seven release checks passed.
- All 156 Edge scenarios passed on desktop and phone layouts using a separate copy of the production frontend. These tests use synthetic books and a simulated native bridge.
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks, Gradle runtime dependency resolution and local documentation references passed. The pnpm audit and OSV inventory check reported no advisories.
- The portable Windows app migrated a disposable schema 12 database, indexed two libraries, respected the startup opt-out for the second library on relaunch and passed both SQLite integrity checks.

## Package checks

Both Windows binaries match the application revision. The signed, non-debuggable ARM64 APK passed manifest, ABI, alignment and certificate checks. It uses the same signing certificate as beta.16 and increases the version code from 24 to 25. The local Android App Bundle passed validation. The final frontend matched the tested copy byte for byte. All frontend asset names were present in the Android library. Package inspection found no user home paths or signing key files.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.17-android-arm64-signed.apk | `b0e996aca3d20176ea7c01a35cb3cd48d3eb60b7356f520cab071e71d714c5b1` |
| Strigis-Reader-0.1.0-beta.17-windows-x64-portable.zip | `7b283f39a9ef053fe692cda9bbafad2d7ead3f10fbd7f6c42407c53df307c62e` |
| Strigis-Reader-0.1.0-beta.17-windows-x64-setup.exe | `fe524495491f5c43c939a8bf9d27eeac3076b6d90e95ea26d9a979d0a1938e5a` |

## Limitations

Windows packages are unsigned. The signed APK is for direct installation. The Android App Bundle stays local. Physical Android devices, Windows installer upgrades, assistive technology and live cloud services still need acceptance testing. The inventory includes 527 packages with extracted license texts. Review the other 154 before wider distribution. Vite chunk size, Windows linker and Gradle warnings remain. See the [acceptance checklist](../ACCEPTANCE.md).
