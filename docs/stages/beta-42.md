# Strigis Reader 0.1.0-beta.42 · build 50

This private prerelease moves [network source selections](library-editor.md#offline-settings) into the library editor and rearranges the [shelf controls](library-pagination.md). See the [release notes](../../RELEASE_NOTES.md) before upgrading. The database remains at schema 17.

The Windows builds are unsigned. Physical Android testing, independent cloud servers, assistive technology and in-place installer upgrades remain open. The signed Android build and Windows packages use the [five-file GitHub distribution](../RELEASING.md#github-attachments).

## Verification on 2026-12-28

The local build used source revision `5b3cec0175da`. Version and documentation checks, lint, formatting, Clippy, type checking and the frontend build passed. All 12 release tests, 5 scheduler tests, 67 frontend unit tests, 103 Rust tests and 2 Android volume key tests passed. Browser tests passed 263 cases. The phone viewport skipped the desktop window resizing case.

The German layout was checked at 320, 360, 420 and 640 CSS pixels with 137 synthetic folders and 1,238 books. The totals and page size shared one line with the page jump below. Tests covered canceling an edit, independent network sources, queuing downloads and rolling back changes for an invalid source.

The portable Windows build opened a synthetic schema 16 profile, migrated it to schema 17, retained settings, passed the SQLite integrity check and closed normally. The installer executable matched the source revision. The local inventory check matched 681 package identities. Both ZIPs included the expected license, notices and credits. The tested frontend matched the final build and its asset names were present in the APK. The signed ARM64 APK uses code 50 and the same certificate as beta.41. The verified Android App Bundle stays local. This check did not include a new external advisory scan.

| Download | SHA-256 |
| --- | --- |
| Android ARM64 signed APK | `c50684abfe8abd2c625e53bf62e2a852d8b9737a371f032b87385809cbac359f` |
| Windows x64 setup | `ff48d7cd228e8d7d54fdedc2b9867c63623549227cbe695ef91657793a15f3a9` |
| Windows x64 portable | `a6e172a299e4a271a36bc5212012e10ace85fff085dfecc53e2f93adeebad701` |
| Third-party notices | `a9a76ba8634bb368339a4c9653cd0398a2556f6a64e0a248ab2b32909d391abe` |
