# Strigis Reader 0.1.0-beta.47 · build 55

This private prerelease protects [settings](reading-tabs.md#scrolling-through-settings) from accidental changes while scrolling. It keeps [footer progress](widget-zones.md#footer-progress) visible with hidden menus and optionally shows [Android system bars](05-reading-profiles.md#android-system-bars-with-reader-menus) when menus appear. See the [release notes](../../RELEASE_NOTES.md) for upgrade instructions. The local database remains at schema 17. Update all clients before syncing with the [extended snapshot](../SYNC_PROTOCOL.md#identity-and-category-scope).

The Windows builds are unsigned. Physical Android testing, independent cloud servers, assistive technology and in-place installer upgrades remain open. The signed Android build and Windows packages use the [five-file GitHub distribution](../RELEASING.md#github-attachments).

## Local verification

Built from `bcc04ef80ecb`. Version and documentation checks, lint, formatting, Clippy, type checking and the frontend build passed. The 475 passing tests included 12 release tests, 5 scheduler tests, 72 frontend unit tests, 109 Rust tests, 2 Android volume key tests and 275 browser tests. The phone project skipped one desktop window resize test.

Desktop and phone browser tests confirmed that a tap on a checkbox label or slider track left the setting unchanged. Dragging the thumb changed brightness from 100% to 60%. A vertical touch swipe starting on the thumb scrolled the panel without changing brightness. Long-press help and keyboard controls remained available. Both projects also covered footer progress with the menus hidden and page geometry with simulated Android insets.

The portable Windows build migrated a synthetic schema 16 profile to schema 17, preserved settings, passed the SQLite integrity check and closed normally. The installer contained the expected revision. The tested frontend matched the final output and its asset names were present in the APK. The ARM64 APK uses the same certificate as beta.46 with Android code 55. The verified Android App Bundle stays local.

Both ZIPs contained the expected license, notices and credits. The local inventory matched 681 package identities. No new external advisory scan was run.

## Download checksums

| Package | SHA-256 |
| --- | --- |
| Android ARM64 | `9088bb13c8fc9a18a679a48fbde450dc17db589c0c261289f707aad8bbdbbfb0` |
| Windows x64 setup | `820634fe9dd7fe92733630131064feeeb07b3e1c62963f520c52218ecf20bb01` |
| Windows x64 portable | `73703a7c05b44de2806be55e634237bf65bfbce00f0ec59e94547bb39e553c51` |
| Third-party notices | `f17a65f61821c9a2bdafb619b4a13f047e09a64acb64d9932e731e0fa4ec5faa` |
