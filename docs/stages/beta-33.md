# Strigis Reader 0.1.0-beta.33 · private prerelease

2026-12-23 · build 41 · branch `codex/scan-performance`

This release improves [local and network scan performance](scan-performance.md). Database schema 16 and backup format v1 are unchanged from beta.32. Back up the entire closed profile before upgrading. Windows binaries are unsigned. The supplied artwork has no separate license on file. Keep this release in the private testing channel.

## Verification

Application revision `b6f5c33118df` passed 100 native tests, 56 frontend unit tests and eight release tests. The initial browser run timed out reopening the EPUB image viewer with Enter on desktop. Five isolated repetitions passed. A second full run passed all 213 applicable tests, with the desktop resize test skipped in the phone project.

Biome, type checking, Vite, rustfmt, Clippy, actionlint, version and documentation checks passed. Gradle dependency resolution, pnpm audit and the OSV inventory check passed with the same 681 packages. [GitHub Actions](https://github.com/CoSciBlog/Strigis-Reader/actions/runs/51392561375) reported an account payment or spending limit before any step started. Verification ran locally.

The portable Windows build started its WebView and shut down normally in an isolated profile. Schema 16 integrity, saved cache settings and log expiry checks passed. The installer revision matched the source build. Both ZIPs included the expected license, credits and notices.

The Android ARM64 APK passed identity, alignment and signing checks. Its certificate matches beta.32 and the Android code increased from 40 to 41. The tested frontend matched the final build byte for byte and all asset names were present in the APK. The verified Android App Bundle stays local. Physical Android upgrades, live network performance and Windows installer upgrades remain untested.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.33-android-arm64-signed.apk | `6549f948532c3bad435d11f4fdcae4e1152d8d2ee900348ebb0daed42467462c` |
| Strigis-Reader-0.1.0-beta.33-windows-x64-portable.zip | `e805c3e8bed2366969067e3b4d22e504df7256e8514a1f1cf2caab23a8ab54ab` |
| Strigis-Reader-0.1.0-beta.33-windows-x64-setup.exe | `8010292556590c4e787219e18b292081c548997a1866297ef94ab96b7a719abc` |
