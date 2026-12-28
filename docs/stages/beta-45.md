# Strigis Reader 0.1.0-beta.45 · build 53

This private prerelease adds [EPUB text styles](epub-styles.md) and a per-book switch. Read the [release notes](../../RELEASE_NOTES.md) before upgrading. The local database remains at schema 17. Update every device before syncing because clients through beta.43 cannot read the [extended snapshot](../SYNC_PROTOCOL.md#identity-and-category-scope).

The Windows builds are unsigned. Physical Android testing, independent cloud servers, assistive technology and in-place installer upgrades remain open. The signed Android build and Windows packages use the [five-file GitHub distribution](../RELEASING.md#github-attachments).

## Local verification

Built from `ebe6f732b510`. Version and documentation checks, lint, formatting, Clippy, type checking and the frontend build passed. The 467 passing tests included 12 release tests, 5 scheduler tests, 70 frontend unit tests, 109 Rust tests, 2 Android volume key tests and 269 browser tests. The phone project skipped one desktop window resize test.

The EPUB tests covered local stylesheet resolution, imports, bounded formatting and the cascade. The browser tests checked switching book CSS off and on, persistence, logical offsets and highlights across inline styles. A local comparison of four private EPUBs confirmed identical logical content in 187 documents.

The portable Windows build migrated a synthetic schema 16 profile to schema 17, preserved settings, passed the SQLite integrity check and closed normally. The installer contained the expected application revision. The tested frontend matched the final output and its asset names were present in the APK. The ARM64 APK uses the same certificate as beta.44 with Android code 53. The verified Android App Bundle stays local.

Both ZIPs contained the expected license, notices and credits. The local inventory matched 681 package identities. No new external advisory scan was run.

## Download checksums

| Package | SHA-256 |
| --- | --- |
| Android ARM64 | `077a41ce2a481e5287f8081c11a07d38ad0db92b05bc89da6b1de91ee4a8c42a` |
| Windows x64 setup | `43d84e6c41a273fabc6c2ccb9f6717ba0551e53f9678c5a4f6352be8249633ff` |
| Windows x64 portable | `d2c76b5661d1c491834c26ffd7b4eb72b3d5ab8354ac9809ea421bdfce2faf40` |
| Third-party notices | `303ad5ed162a9dbaf1f2863ac4f15ce6ada3bbd9849e5a46ea3c06ca6a901b5a` |
