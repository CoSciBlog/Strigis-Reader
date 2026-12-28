# Strigis Reader 0.1.0-beta.44 · build 52

This private prerelease adds [reading data for online books](online-reading-data.md). Read the [release notes](../../RELEASE_NOTES.md) before upgrading. The local database remains at schema 17. Update every device before syncing because older clients cannot read the [extended snapshot](../SYNC_PROTOCOL.md#identity-and-category-scope).

The Windows builds are unsigned. Physical Android testing, independent cloud servers, assistive technology and in-place installer upgrades remain open. The signed Android build and Windows packages use the [five-file GitHub distribution](../RELEASING.md#github-attachments).

## Local verification

Built from `91ebd0264c35`. Version and documentation checks, lint, formatting, Clippy, type checking and the frontend build passed. The 462 passing tests included 12 release tests, 5 scheduler tests, 67 frontend unit tests, 109 Rust tests, 2 Android volume key tests and 267 browser tests. The phone project skipped one desktop window resize test.

The sync tests used synthetic catalogs and a loopback WebDAV service. They covered reading data before a download, the first download, ambiguous listings, different contents, missing catalogs, manual links, older snapshots and deletion of the last bookmark. Desktop and phone browser tests checked reading data in book information and the preview for unmatched books.

The portable Windows build migrated a synthetic schema 16 profile to schema 17, preserved settings, passed the SQLite integrity check and closed normally. The installer contained the expected application revision. The tested frontend matched the final output and its asset names were present in the APK. The ARM64 APK uses the same certificate as beta.43 with Android code 52. The verified Android App Bundle stays local.

Both ZIPs contained the expected license, notices and credits. The local inventory matched 681 package identities. No new external advisory scan was run.

## Download checksums

| Package | SHA-256 |
| --- | --- |
| Android ARM64 | `be70240a13411719c704733dc985a52c1ad28f1cf9ab3def5e5296295828ca67` |
| Windows x64 setup | `895a859fdf12fd67347fe5d842c0654ffe370de4ea7d55ea43b20235f4bb607f` |
| Windows x64 portable | `015f7e517335ce35c3c295e64e83d7640511b2d3b4940e6bfbb59d2ef1378f99` |
| Third-party notices | `89f24f91fefdebba443f180f524328f6be18f851a010f6ea120a3f70f4867463` |
