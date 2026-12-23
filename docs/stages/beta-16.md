# Strigis Reader 0.1.0-beta.16 · private prerelease

2026-12-23 · build 24 · application revision `420f503506c4` · branch `codex/release-0.1.0-beta.16`

## Scope

Libraries, favorites and collections open in title order. Folder views retain the existing natural name order for directories and apply the selected book order to the books below them. The book order can still be changed to newest first, author or series. This release does not change schema 13, backup format v1 or the dependency lock versions of third-party packages.

## Verification

- All 76 Rust tests including the normally ignored cases, 39 frontend unit tests and seven release checks passed.
- All 150 Edge browser scenarios passed across desktop and phone layouts. The library tests check the initial selection, switching between title and newest first, ordering inside a network folder and pagination of 26 local folders supplied in reverse order. See [the sorting checks](library-folders.md#default-title-order).
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks, Gradle runtime dependency resolution and local documentation references passed. The pnpm audit and OSV inventory check reported no advisories.
- Two portable launches upgraded a synthetic schema 12 database, indexed both libraries, respected the startup opt-out on relaunch and passed SQLite integrity checks.

## Limitations

Windows x64 builds are unsigned. The signed ARM64 APK is intended for direct installation. The Android App Bundle stays local. Physical Android tablet testing, Windows installer upgrades, assistive technology and live cloud testing remain pending. The 681-entry inventory includes 527 packages with extracted license texts. Review the remaining 154 before wider distribution. Vite chunk-size, linker and Gradle warnings remain. See the [acceptance checklist](../ACCEPTANCE.md).

## Release package checks

The Windows executables match the application revision. The non-debuggable APK passed signer, manifest, ABI and alignment checks. It uses the beta.15 certificate and increases the version code from 23 to 24. The local Android bundle passed validation. The final frontend matched the tested copy byte for byte and the APK native library contained every expected frontend asset name. Package checks found no user home path or signing key files.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.16-android-arm64-signed.apk | `d0db3883373a20848c9ebd3b66c90f9dc5330a777507af4be8119aaca3063c8f` |
| Strigis-Reader-0.1.0-beta.16-windows-x64-portable.zip | `8b6c000bbd42cbaeb6a90eb8c7f90545d63c120b1f5588bcca9852fe52986a2d` |
| Strigis-Reader-0.1.0-beta.16-windows-x64-setup.exe | `a08464a9b728293f3dbf3de1e659214bd11ebc59b0be258288f285f6944a70d9` |
