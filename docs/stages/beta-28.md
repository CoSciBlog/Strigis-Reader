# Strigis Reader 0.1.0-beta.28 · private prerelease

2026-12-23 · build 36 · branch `codex/reader-images`

This release adds [image fitting and a zoomable image viewer](reader-images.md). Database schema 15 and the selective backup format v1 are unchanged from beta.27. Back up the entire closed profile before upgrading. Windows binaries are unsigned. The supplied artwork has no separate license on file. Keep this release in the private testing channel.

## Verification

Application revision `b38fe620ab5c` passed 89 native tests, 49 frontend unit tests, eight release tests and 203 desktop and phone browser tests. The desktop sidebar resize test was skipped in the phone project. Biome, type checking, Vite, rustfmt, Clippy, actionlint, version and documentation checks passed. The dependency inventory remained at 681 packages. Gradle dependency resolution, pnpm audit and the OSV inventory check passed.

The [hosted validation job](https://github.com/CoSciBlog/Strigis-Reader/actions/runs/51327738634) could not start because of a GitHub account payment or spending limit. Verification was performed locally.

The portable Windows build started, mounted its WebView and shut down normally in an isolated profile. SQLite integrity, settings and log expiry checks passed. The installer revision matched the source build. Both ZIPs included the expected license, credits and notices.

The signed Android ARM64 APK passed identity, alignment and signing checks. Its certificate matches beta.27. The Android version code increased from 35 to 36. The tested frontend matched the final web build byte for byte and all asset names were present in the APK. The validated Android App Bundle stays local. Physical Android upgrades, Windows installer upgrades, foldables and assistive technology remain unverified.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.28-android-arm64-signed.apk | `0739e57958ee83fad248d045d9dd178f19951f6424970f1940485ea42e38accf` |
| Strigis-Reader-0.1.0-beta.28-windows-x64-portable.zip | `426ae02e4c78de47357514dc874e4f04f2ee4c51b29865f28e2f0e3acd64fc0c` |
| Strigis-Reader-0.1.0-beta.28-windows-x64-setup.exe | `26613f1cd4dbdd1d494b66eca38d56cf66dd04fa40e36fd92dd60e27da2b45c8` |
