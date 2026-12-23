# Strigis Reader 0.1.0-beta.31 · private prerelease

2026-12-23 · build 39 · branch `codex/cloud-drives`

This release adds [OneDrive, Google Drive and Dropbox library folders](cloud-drives.md). Database schema 16 and backup format v1 are unchanged from beta.30. Back up the entire closed profile before upgrading. Windows binaries are unsigned. The supplied artwork has no separate license on file. Keep this release in the private testing channel.

## Verification

Application revision `896acf895fdb` passed 95 native tests, 51 frontend unit tests, eight release tests and 211 desktop and phone browser tests. The desktop sidebar resize test was skipped in the phone project. The first browser run flagged the outdated four-provider assertion and one timeout opening the mobile EPUB image viewer. After updating the provider assertion and testing the grant requirement for the three new providers, the entire suite passed with only the planned skip. The image viewer also passed three additional phone runs without reader code changes. Native fixtures covered system grants, stored provider IDs, partial file reads, API pages, redirect constraints and a state-checked Google loopback callback.

Biome, type checking, Vite, rustfmt, Clippy, actionlint, version and documentation checks passed. Gradle dependency resolution, pnpm audit and the OSV inventory check passed with the same 681 packages. The [hosted validation job](https://github.com/CoSciBlog/Strigis-Reader/actions/runs/51380174971) could not start because of a GitHub account payment or spending limit. Verification was performed locally.

The portable Windows build launched its WebView and shut down normally in an isolated profile. Schema 16 integrity, saved cache settings and log expiry checks passed. The installer revision matched the source build. Both ZIPs included the expected license, credits and notices.

The signed Android ARM64 APK passed identity, alignment and signing checks. Its certificate matches beta.30 and its version code increased from 38 to 39. The tested frontend matched the final web build byte for byte and all asset names were present in the APK. The validated Android App Bundle stays local. Physical Android upgrades, real provider consent, Windows placeholder hydration, Android document providers, Windows installer upgrades, foldables and assistive technology remain unverified.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.31-android-arm64-signed.apk | `733fd2ad30f3b0b13ff255a408fe4cc8afaaf84f22266adb1f9174fb6b535ecd` |
| Strigis-Reader-0.1.0-beta.31-windows-x64-portable.zip | `5534522c3baa47494f5dddabbedcd2ea87eceb3ed1c2aec8d5a293a84aeec03b` |
| Strigis-Reader-0.1.0-beta.31-windows-x64-setup.exe | `8efd65b52e7035f3e865f2145b5a9429f41e581cc2f7ed7e2b5bfcd44c756053` |
