# Strigis Reader 0.1.0-beta.32 · private prerelease

2026-12-23 · build 40 · branch `codex/reading-insights`

This release adds [reading insights and challenges](reading-insights.md). Database schema 16 and backup format v1 are unchanged from beta.31. Back up the entire closed profile before upgrading. Windows binaries are unsigned. The supplied artwork has no separate license on file. Keep this release in the private testing channel.

## Verification

Application revision `08ad57782824` passed 96 native tests, 56 frontend unit tests, eight release tests and 213 desktop and phone browser tests. The desktop reading settings resize test was skipped in the phone project. Tests covered device and inventory projections, weighted pace, the calendar across time changes, estimated finish dates, challenge persistence and JPG designs.

Biome, type checking, Vite, rustfmt, Clippy, actionlint, version and documentation checks passed. Gradle dependency resolution, pnpm audit and the OSV inventory check passed with the same 681 packages. The [hosted validation job](https://github.com/CoSciBlog/Strigis-Reader/actions/runs/51385000854) could not start because of a GitHub account payment or spending limit. Verification was performed locally.

The portable Windows build launched its WebView and shut down normally in an isolated profile. Schema 16 integrity, saved cache settings and log expiry checks passed. The installer revision matched the source build. Both ZIPs included the expected license, credits and notices.

The signed Android ARM64 APK passed identity, alignment and signing checks. Its certificate matches beta.31 and its version code increased from 39 to 40. The tested frontend matched the final web build byte for byte and all asset names were present in the APK. The validated Android App Bundle stays local. Physical Android upgrades, real provider consent, Windows placeholder hydration, Android document providers, Windows installer upgrades, foldables and assistive technology remain unverified.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.32-android-arm64-signed.apk | `41f754814b495b77562ffe48e7ab356ca02f36746f4e26aff711beda408b2f1b` |
| Strigis-Reader-0.1.0-beta.32-windows-x64-portable.zip | `12e89e1a8b86fb34afffea0ec78da0c7daf1adc57bcc9f949254625cdca0ff27` |
| Strigis-Reader-0.1.0-beta.32-windows-x64-setup.exe | `0595f01c407f4036e28b99bffa0c6e2a5cc76409642f2ed83301eea7cbf40219` |
