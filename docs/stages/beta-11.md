# Strigis Reader 0.1.0-beta.11 · private prerelease

2026-12-22 · build 19 · application revision `0473601af273` · branch `codex/release-0.1.0-beta.11`

## Scope

Nextcloud and WebDAV accept a bare hostname, port and path in Cloud, manual library connections and new synchronization accounts. The address field completes on blur or submission. The network folder form clears its password on a change of destination and retains it when only the inferred prefix becomes visible. Folder access is checked through the existing HTTPS DAV listing before a connection is saved. No extra request is made while typing. The synchronization account editor retains its explicit connection test.

Plain HTTP is unsupported for DAV. Authentication, certificate and directory failures cannot trigger an insecure retry. FTP consent and the system SMB workflow are unchanged. Existing connections are preserved. Beta.10 and beta.11 use catalog schema 12 and backup format v1.

## Verification

- All 114 Edge cases passed at desktop and phone sizes using the production frontend with synthetic IPC. Cases cover folder browsing, saving a Nextcloud connection with a port and Unicode subfolder, WebDAV submission with Enter, failed authentication, explicit HTTP and sync account setup.
- All 32 Vitest tests passed, including hostname, IPv4, IPv6, path, port and malformed input cases. All 71 Rust tests passed, including normally ignored integration and performance checks. The loopback HTTPS fixture exercised certificate rejection, authentication and real DAV listings. Seven release tests passed.
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks, Gradle runtime dependency resolution and local documentation references passed. The pnpm audit and OSV inventory check reported no advisories.
- The dependency inventory contains 681 entries. Dedicated license texts cover 527 entries. The remaining 154 require review before broader redistribution.

## Limitations

This private release targets Windows x64 and Android ARM64. The Windows builds have no Authenticode signature. The Android App Bundle stays local. Physical Android tablet testing, Windows installer upgrade testing, assistive technology and independent Nextcloud and WebDAV servers remain pending. The development checks used synthetic accounts and a local HTTPS fixture. See the [acceptance checklist](../ACCEPTANCE.md).

## Release package checks

Built from an empty target directory. Both Windows executables match the application revision. Two portable launches with a synthetic schema 12 profile passed the indexing, opt-out and SQLite integrity checks. The non-debuggable APK passed signer, manifest, ABI and alignment checks and uses the beta.10 certificate. The local Android bundle passed validation. The final frontend matched the tested copy byte for byte and the APK native library contained every expected frontend asset name. The notices ZIP includes five covered source archives. Package checks found no user home path or signing key files. Vite chunk-size and browser compatibility warnings, Windows linker output and Java and Gradle deprecation warnings remain.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.11-android-arm64-signed.apk | `94ecd63a5b34dad4bd2d9feabce1dc06f90c0406c640aae7bc185f229a3e848f` |
| Strigis-Reader-0.1.0-beta.11-windows-x64-portable.zip | `ec3eb6eef25149deb52de7d12514fc0944899f52bd6675d66c16e8abc35a027c` |
| Strigis-Reader-0.1.0-beta.11-windows-x64-setup.exe | `75f4b770ad0d98b50c74efe66a7142c93c7e42d456e3b60720e0cc86a710aacd` |
