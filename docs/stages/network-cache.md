# On-demand network books · beta.5 development report

2026-12-22 · branch `codex/network-on-demand` based on `100f91c` · application revision `b631629dbadb` · Android code 13

## Behavior and migration

Connecting and refreshing a [network folder](../NETWORK_FOLDERS.md) now reads directory listings only. The first open validates the selected download, extracts metadata and saves it in a private cache. Subsequent opens can use a verified local copy offline. The shelf and details view show availability.

The per-library cleanup option defaults to off. Marking a book Finished locally can remove its cached content. The original, catalog entry, position, annotations and cover survive. A second entry can keep shared bytes in use. The cleanup leaves managed imports from beta.4, disconnected downloads and sources already reported missing alone. See [ADR 0009](../decisions/0009-network-folders.md) for identity and sync rules.

Back up the profile before trying beta.5. Schema 9 upgrades existing active source hints in place. Beta.4 cannot open the upgraded catalog. An older installation needs its own pre-upgrade profile.

## Verification

- Biome, vue-tsc, Vite, rustfmt, locked Clippy, version checks and seven packaging tests passed.
- All 27 Vitest and 88 Edge Playwright tests passed. Browser tests use simulated native requests on desktop and phone layouts. The network dialog tests cover the indexing explanation and the initially unchecked cleanup preference. Desktop and phone tests also check that the details and shelf reflect the change from offline to remote immediately after marking a book Finished.
- All 62 Rust tests passed, including the normally ignored integration tests. A mapped share with synthetic files and the Windows vault counted file opens independently of directory listings. It verified no file reads on connect and refresh, failure without a connection before the first download, offline reopening after download, retention by default, opt-in cleanup, downloading again with a saved position, shared cache entries, invalid content and disconnect.
- Additional checks covered the schema 8 migration, passive FTP and local HTTPS fixtures for WebDAV and Nextcloud.

## Local test builds

The distribution verifier passed. The portable ZIP and the signed APK contain the cache code and the current frontend. The Android release certificate matches beta.4. The Windows builds are unsigned. No debug APK was produced. No packages were published.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.5-android-arm64-signed.apk | `148691851638c6dac9268bbbec9beaa4caf5577b3da7499fab34ef2587e49867` |
| Strigis-Reader-0.1.0-beta.5-windows-x64-portable.zip | `fc65fd03482a90190593545df95da02c380547ba396c1516183cacfae4fe8e53` |
| Strigis-Reader-0.1.0-beta.5-windows-x64-setup.exe | `3fe5647f7006a6c2d688bec679e6edf99c57793a8735400bf3f000a51a2eb981` |

## Limits

Filename-based listings cannot guarantee a valid book or show embedded metadata before the first open. A provider with missing revision information may fail to signal a same-size replacement. Only canonical content identities participate in cross-device matching. The [manual checklist](../TESTING.md) includes tests with real servers and Android document providers. This run did not use a live Nextcloud account or the physical tablet.
