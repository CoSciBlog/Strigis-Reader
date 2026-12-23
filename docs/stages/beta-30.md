# Strigis Reader 0.1.0-beta.30 · private prerelease

2026-12-23 · build 38 · branch `codex/offline-manager`

This release adds [network download management, pinned folders, cache rules and offline OPDS search](offline-manager.md). Back up the entire closed profile before upgrading to schema 16. Beta.29 cannot reopen a migrated database. Selective backups remain at v1. Windows binaries are unsigned. The supplied artwork has no separate license on file. Keep this release in the private testing channel.

## Verification

Application revision `2b3e93c7af5b` passed 90 native tests, 51 frontend unit tests, eight release tests and 207 desktop and phone browser tests. The desktop sidebar resize test was skipped in the phone project. The manager test exercised pinning, pausing, resuming, saving rules and unpinning in both layouts. Native fixtures verified retry, Wi-Fi gating, free-space checks, cache protection and offline OPDS search after a failed rebuild.

Biome, type checking, Vite, rustfmt, Clippy, actionlint, version and documentation checks passed. Gradle dependency resolution, pnpm audit and the OSV inventory check passed with the same 681 packages. The [hosted validation job](https://github.com/CoSciBlog/Strigis-Reader/actions/runs/51372587534) could not start because of a GitHub account payment or spending limit. Verification was performed locally.

The portable Windows build launched its WebView and shut down normally in an isolated profile. Migration from schema 15 to 16, SQLite integrity, saved cache settings and log expiry checks passed. The installer revision matched the source build. Both ZIPs included the expected license, credits and notices.

The signed Android ARM64 APK passed identity, alignment and signing checks. Its certificate matches beta.29 and its version code increased from 37 to 38. The tested frontend matched the final web build byte for byte and all asset names were present in the APK. The validated Android App Bundle stays local. Physical Android upgrades, live remote services, network handover, Windows installer upgrades, foldables and assistive technology remain unverified.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.30-android-arm64-signed.apk | `c88853f3fdc5bbfd36ab707394b20ed38ed81120c70060dbeeee5d507d021dc8` |
| Strigis-Reader-0.1.0-beta.30-windows-x64-portable.zip | `d79998724c225094a43f64db6e039f3a673006036814cc510ba5b77c4ef5f288` |
| Strigis-Reader-0.1.0-beta.30-windows-x64-setup.exe | `97d181f214ab3e8ea3dbab5f083a6b0f335c1a200c98a9bebff79602f61c2bd6` |
