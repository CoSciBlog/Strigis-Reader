# Strigis Reader 0.1.0-beta.38 · private prerelease

2026-12-24 · build 46 · branch `codex/reader-menu-volume`

This build adds [customizable reading tools and Android volume key fixes](reader-menu.md). Database schema 16 and selective backup format v1 are unchanged from beta.37. Back up the closed profile before upgrading. Windows packages are unsigned. The supplied artwork has no separate license on file. Keep this release in the private testing channel.

## Verification

The packages identify source revision `3fdadd186f24`. The final documentation commit records these results. The local release command completed in 603 seconds. Ten release tests, five scheduler tests, 63 frontend unit tests and 100 Rust tests passed. The browser suite passed 237 cases. One desktop-only window resizing test was skipped in the phone layout. Both Kotlin volume key tests passed in a separate local run.

Lint, type checking, Vite, rustfmt, Clippy, documentation and version checks passed. The local inventory matched 681 component identities. No new external advisory scan was performed. The saved frontend matched the final build byte for byte and all asset names were present in the APK.

The isolated Windows portable profile test passed startup, WebView readiness, schema 16, data integrity, retained settings, log expiry and shutdown. The installer revision matched the source build. Both ZIPs contained the expected license, credits and notices. The signed APK passed the release checks with the beta.37 signing certificate and version code 46. The verified Android App Bundle stays local.

The [Android emulator checks](reader-menu.md#verification) used an x86_64 debug build of the feature before packaging. Physical ARM64 buttons, TalkBack and Android and Windows installer upgrades remain untested.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.38-android-arm64-signed.apk | `700763f709b2572853a8a2941f6dc0ad13de3f6b490db74d0823f2f687a69934` |
| Strigis-Reader-0.1.0-beta.38-windows-x64-portable.zip | `8229560bafbb379edd9f5179fe210de0ff56ee3bc79a18a4a76b607e2b815e42` |
| Strigis-Reader-0.1.0-beta.38-windows-x64-setup.exe | `81e611b13c375df68b291c0b2d087c2a3069e8e91c5b0b88ae7787917bd3e711` |
