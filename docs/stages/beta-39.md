# Strigis Reader 0.1.0-beta.39 · private prerelease

2026-12-24 · build 47 · branch `codex/hide-progress-in-settings`

Reading settings and menu customization temporarily hide the progress bar and chapter markers. Footer spacing is preserved to keep the page in place. Database schema 16 and selective backup format v1 are unchanged from beta.38. Back up the closed profile before upgrading. Windows packages are unsigned. The supplied artwork has no separate license on file. Keep this release in the private testing channel.

## Verification

The packages identify source revision `9a6a25fa997c`. The final documentation commit records these results. The local release command completed in 694 seconds. Ten release tests, five scheduler tests, 63 frontend unit tests and 100 Rust tests passed. The browser suite passed 239 cases. One desktop-only window resizing test was skipped in the phone layout. Both Kotlin volume key tests passed in a separate local run.

The regression test reproduced the settings overlap on beta.38 in both desktop and phone layouts. All six focused cases passed after the fix. They cover footer spacing, chapter markers, page position, menu customization, all four edges, disabled progress and fixed pages.

Lint, type checking, Vite, rustfmt, Clippy, documentation and version checks passed. The local inventory matched 681 component identities. No new external advisory scan was performed. The saved frontend matched the final build byte for byte and all asset names were present in the APK.

The isolated Windows portable profile test passed startup, WebView readiness, schema 16, data integrity, retained settings, log expiry and shutdown. The installer revision matched the source build. Both ZIPs contained the expected license, credits and notices. The signed APK passed the release checks with the beta.38 signing certificate and version code 47. The verified Android App Bundle stays local.

The phone tests used a browser viewport. Physical ARM64 devices, TalkBack and Android and Windows installer upgrades remain untested.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.39-android-arm64-signed.apk | `805f30baba1b5019451b21c3cb136085f06697d71b30b29ec4928ace9ea0a2f0` |
| Strigis-Reader-0.1.0-beta.39-windows-x64-portable.zip | `7294b95127d04aee02bb43c4f1fee5274f596e4c75a4036853196dfbab7083f8` |
| Strigis-Reader-0.1.0-beta.39-windows-x64-setup.exe | `6ca7ac2e69651fd3953b3e739582549280640ddb828874072ff5addeabff22fd` |
