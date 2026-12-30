# Strigis Reader 0.1.0-beta.48 · build 56

This prerelease adds [adjustable chapter images](reader-images.md#epub-image-sizing) and the [Android update installer](android-updates.md). It includes the [settings controls](reading-tabs.md#scrolling-through-settings), [footer progress](widget-zones.md#footer-progress) and [optional system bars](05-reading-profiles.md#android-system-bars-with-reader-menus) from the beta.47 draft. See the [release notes](../../RELEASE_NOTES.md) for upgrade instructions. The local database remains at schema 17. Update all clients before syncing with the [extended snapshot](../SYNC_PROTOCOL.md#identity-and-category-scope).

The Windows builds are unsigned. Physical Android testing, independent cloud servers, assistive technology and in-place installer upgrades remain open. The signed Android build and Windows packages use the [five-file GitHub distribution](../RELEASING.md#github-attachments).

## Local verification

Built locally from `29a044e371ef`. Version and documentation checks, lint, formatting, Clippy, type checking and the frontend build passed. The 488 passing tests included 12 release tests, 5 scheduler tests, 74 frontend unit tests, 110 Rust tests, 4 Android unit tests and 283 browser tests. The phone project skipped one desktop window resize test. The first run exposed a text size test that matched both sliders. After selecting that control by name, the complete suite passed.

Desktop and phone browser tests covered the size limits, persistence after reopening, the book CSS switch, stable text offsets and unchanged inline symbols. A separate local phone preview exercised five chapter image examples from two EPUBs. At 50%, 100% and 150%, a square ornament measured about 35, 70 and 106 CSS pixels respectively. The books and screenshots remain outside the repository.

The portable Windows build migrated a synthetic schema 16 profile to schema 17, preserved settings, passed the SQLite integrity check and closed normally. The installer contained the expected revision. The tested frontend matched the final output and its asset names were present in the APK. The ARM64 APK uses the same certificate as beta.46 and advances the Android code from 54 to 56. Both Android packages declare the update installation permission. The verified Android App Bundle stays local.

Both ZIPs contained the expected license, notices and credits. The local inventory matched 681 package identities. No new external advisory scan was run. A complete signed update on a physical Android device is still pending.

## Download checksums

| Package | SHA-256 |
| --- | --- |
| Android ARM64 | `2f393929eabcdba6b60496933ef0f35fa94264033efa7ac7fddccca271d42151` |
| Windows x64 setup | `ef0f224c29e82388293d0a6274f50dbf611e6ce1258a9e852146646b93d2b50c` |
| Windows x64 portable | `3eb9843466f0a206a3eed0fda9c4351401028481746b020622588d259020927b` |
| Third-party notices | `ffb7a21d652b85e5d97302e6c0f28d097c57e93d363a4bd9331711df2c8ec1de` |
