# Strigis Reader 0.1.0-beta.12 · private prerelease

2026-12-22 · build 20 · application revision `2e9d6489b0c0` · branch `codex/release-0.1.0-beta.12`

## Scope

[Network cover previews](network-covers.md) are available for visible online books before first open. Strigis can use companion images, Nextcloud previews and partial EPUB or CBZ reads. The thumbnail cache is independent of the offline book cache. A preview preserves the pending catalog identity and does not create reading progress. Missing previews retain the title card. Beta.11 and beta.12 use schema 12 and backup format v1.

## Verification

- All 71 Rust tests passed including ignored tests. The loopback HTTPS fixture exercised partial requests and server preview responses. Passive FTP and mapped SMB checks used synthetic data.
- All 33 Vitest tests and seven release checks passed. All 118 Edge scenarios passed on the production frontend in desktop and phone layouts with synthetic IPC. An initial parallel run lost one browser context before its test started. The complete serial rerun passed.
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks, Gradle runtime dependency resolution and local documentation references passed. The pnpm audit and OSV inventory check reported no advisories.
- The dependency inventory contains 681 entries. Dedicated license texts cover 527 entries. The remaining 154 require review before broader redistribution.

## Limitations

This private prerelease targets Windows x64 and Android ARM64. The Windows builds have no Authenticode signature. The Android App Bundle stays local. Physical Android tablet testing, Windows installer upgrades, assistive technology and independent network servers remain pending. See the [acceptance checklist](../ACCEPTANCE.md).

## Release package checks

Built from an empty target directory. Both Windows executables match the application revision. Two portable launches with a synthetic schema 12 profile passed the indexing, opt-out and SQLite integrity checks. The non-debuggable APK passed signer, manifest, ABI and alignment checks and uses the beta.11 certificate. The local Android bundle passed validation. The final frontend matched the tested copy byte for byte and the APK native library contained every expected frontend asset name. The notices ZIP includes five covered source archives. Package checks found no user home path or signing key files. Vite chunk-size and browser compatibility warnings, Windows linker output and Java and Gradle deprecation warnings remain.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.12-android-arm64-signed.apk | `073f0d3d01f392398a8eb45d12d6f2f02a3f20116661ee3faec7ba8b3a73c58b` |
| Strigis-Reader-0.1.0-beta.12-windows-x64-portable.zip | `c7b79f6e3fe202e901c0a040d6cc548dd425ab9c32772528629443d16950a079` |
| Strigis-Reader-0.1.0-beta.12-windows-x64-setup.exe | `c89cc5a095a6117153d8d5a74e6a28353a40724444dd1a1c68fdfbe65c1bcb68` |
