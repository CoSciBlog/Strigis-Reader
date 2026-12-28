# Strigis Reader 0.1.0-beta.41 · build 49

This private prerelease adds [app and reader fullscreen](05-reading-profiles.md#fullscreen) and [cloud folder creation](cloud-connections.md#creating-a-destination). See the [release notes](../../RELEASE_NOTES.md) before upgrading. The database remains at schema 17.

The Windows builds are unsigned. Physical Android testing, independent cloud servers, assistive technology and in-place installer upgrades remain open. The signed Android build and Windows packages use the [five-file GitHub distribution](../RELEASING.md#github-attachments).

## Verification on 2026-12-28

The local release build used source revision `b9b47649b865`. Version and documentation checks, lint, formatting, Clippy, type checking and the frontend build passed. All 12 release tests, 5 scheduler tests, 67 frontend unit tests, 103 Rust tests and 2 Android volume key tests passed. Browser tests passed 261 cases. The phone viewport skipped the desktop window resizing case.

The portable Windows build started with an isolated synthetic schema 16 profile. The WebView mounted, SQLite reported schema 17 and a successful integrity check, the existing library retained its flat default, cache settings survived, expired logs were removed and the app closed normally. The executable inside the installer matched the source revision.

The local inventory check matched 681 package identities. Both ZIPs contained the expected license, notices and credits. The tested frontend matched the final build and its asset names were present in the APK. The signed ARM64 APK uses code 49 and the same certificate as beta.40. The verified Android App Bundle stays local. This check did not include a new external advisory scan.

| Download | SHA-256 |
| --- | --- |
| Android ARM64 signed APK | `9cf871e7462adea5f54048e37d0900463cc556c0822ab8c1518a2984a8ee9555` |
| Windows x64 setup | `ad27dae5d176704cabdbb645e06b202f9edf1a8201eb2b9917015d84c14f6e68` |
| Windows x64 portable | `941e37cc6ea2628d56201abc8c1ff162de9135494341785b9903150966ace0d3` |
| Third-party notices | `cbd257dfb88f972ffac4fc04faccfc8dbb2cf99f006b7ba92f267dcdddaed46a` |
