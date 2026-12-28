# Strigis Reader 0.1.0-beta.43 · build 51

This private prerelease adds [book menus on Home](home-covers.md#home-book-menus) to all three book lists. See the [release notes](../../RELEASE_NOTES.md) before upgrading. The database remains at schema 17.

The Windows builds are unsigned. Physical Android testing, independent cloud servers, assistive technology and in-place installer upgrades remain open. The signed Android build and Windows packages use the [five-file GitHub distribution](../RELEASING.md#github-attachments).

## Local verification

Built from `a290b5cbdd39`. Version and documentation checks, lint, formatting, Clippy, type checking and the frontend build passed. The 454 passing tests included 12 release tests, 5 scheduler tests, 67 frontend unit tests, 103 Rust tests, 2 Android volume key tests and 265 browser tests. The phone project skipped one desktop window resize test.

The first run measured an eight-pixel offset during a library resize. Measuring all three controls together avoids combining positions from different frames. Twelve focused runs and the full suite passed with the original two-pixel tolerance. Home menu tests used simulated local and network books on desktop and phone.

The portable Windows build migrated a synthetic schema 16 profile to schema 17, preserved settings, passed the SQLite integrity check and closed normally. The installer contained the expected application revision. The tested frontend matched the final output and its asset names were present in the APK. The ARM64 APK uses the same certificate as beta.42 with Android code 51. The verified Android App Bundle stays local.

Both ZIPs contained the expected license, notices and credits. The local inventory matched 681 package identities. No new external advisory scan was run.

## Download checksums

| Package | SHA-256 |
| --- | --- |
| Android ARM64 | `ea28e099ab5e4e3480aebf10dc537dee77d7838e8f8793926323520e9720d8f9` |
| Windows x64 setup | `c1be6c298fd6a47ca6e7e26207fead880be55162fea57d3e36b8d1690857532e` |
| Windows x64 portable | `a223a3939f2b4a94c79abce9935749ba36643d9a67dbae87cd918dc1e632ce4a` |
| Third-party notices | `468db09ec4600217650813dafffc8c5c9cb793b89ca80e3a544fa10ac16d4295` |
