# Strigis Reader 0.1.0-beta.29 · private prerelease

2026-12-23 · build 37 · branch `codex/rescan-all-libraries`

This release adds [a single rescan for all libraries](rescan-all.md) to the overview menu. Database schema 15 and the selective backup format v1 are unchanged from beta.28. Back up the entire closed profile before upgrading. Windows binaries are unsigned. The supplied artwork has no separate license on file. Keep this release in the private testing channel.

## Verification

Application revision `b077a2927cde` passed 89 native tests, 49 frontend unit tests, eight release tests and 205 desktop and phone browser tests. The desktop sidebar resize test was skipped in the phone project. The new browser test exercised the batch menu in both layouts, including cancellation, retry and updated counts. The native test found a new book in one library and reloaded a cover in another in a single pass.

Biome, type checking, Vite, rustfmt, Clippy, actionlint, version and documentation checks passed. Gradle dependency resolution, pnpm audit and the OSV inventory check passed with the same 681 packages. The [hosted validation job](https://github.com/CoSciBlog/Strigis-Reader/actions/runs/51340806429) could not start because of a GitHub account payment or spending limit. Verification was performed locally.

The portable Windows build launched its WebView and shut down normally in an isolated profile. SQLite integrity, settings and log expiry checks passed. The installer revision matched the source build. Both ZIPs included the expected license, credits and notices.

The signed Android ARM64 APK passed identity, alignment and signing checks. Its certificate matches beta.28 and its version code increased from 36 to 37. The tested frontend matched the final web build byte for byte and all asset names were present in the APK. The validated Android App Bundle stays local. Physical Android upgrades, Windows installer upgrades, foldables and assistive technology remain unverified.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.29-android-arm64-signed.apk | `847ce87e4b6aea46c3d2631ed08d4665102061c3d2e140f608f028c97a8e70c5` |
| Strigis-Reader-0.1.0-beta.29-windows-x64-portable.zip | `0e4a3c307d9b4d8ef3002f55968709a61da88a231c8304cad1e0d8563a722d80` |
| Strigis-Reader-0.1.0-beta.29-windows-x64-setup.exe | `536aa5558b7accfd0d5420e024372ecf5cce2d6b92dadaf7f4c6b8a43e3df956` |
