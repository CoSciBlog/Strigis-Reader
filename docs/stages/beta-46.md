# Strigis Reader 0.1.0-beta.46 · build 54

This private prerelease adds an optional [pause after page turns](in-text-reading.md#pause-after-page-turns). See the [release notes](../../RELEASE_NOTES.md) for upgrade instructions. The local database remains at schema 17. Update all clients before syncing with the [extended snapshot](../SYNC_PROTOCOL.md#identity-and-category-scope).

The Windows builds are unsigned. Physical Android testing, independent cloud servers, assistive technology and in-place installer upgrades remain open. The signed Android build and Windows packages use the [five-file GitHub distribution](../RELEASING.md#github-attachments).

## Local verification

Built from `b7cba74f43d5`. Version and documentation checks, lint, formatting, Clippy, type checking and the frontend build passed. The 470 passing tests included 12 release tests, 5 scheduler tests, 71 frontend unit tests, 109 Rust tests, 2 Android volume key tests and 271 browser tests. The phone project skipped one desktop window resize test.

On desktop and phone, the first word on a new page remained highlighted for 600 ms at 300 words per minute with sentence and paragraph pauses disabled. A German Edge preview at 534 × 640 confirmed that the global setting persisted after reload and appeared in playback settings at 270 words per minute.

The portable Windows build migrated a synthetic schema 16 profile to schema 17, preserved settings, passed the SQLite integrity check and closed normally. The installer contained the expected revision. The tested frontend matched the final output and its asset names were present in the APK. The ARM64 APK uses the same certificate as beta.45 with Android code 54. The verified Android App Bundle stays local.

Both ZIPs contained the expected license, notices and credits. The local inventory matched 681 package identities. No new external advisory scan was run.

## Download checksums

| Package | SHA-256 |
| --- | --- |
| Android ARM64 | `c895cf2a928c7c4eccb295df95f46008902201cbfbfc9e1670eefb784c5259c8` |
| Windows x64 setup | `9216ecdbade3fbb3d7be279b63429ee9f8becafd8ead9c4b81e07d525474e69a` |
| Windows x64 portable | `44722324f433971a3168b991edcf535f14b46094bc8fcd4bbd0373fb052cb571` |
| Third-party notices | `98cc55ac85c7fa5cfa6fe36ce073a393fa3dced2b3826b173d0894c7caea24b0` |
