# Library overview · beta.7 verification

2026-12-22 · branch `codex/release-0.1.0-beta.7` based on `5c5296e` · application revision `7cee52188095` · Android code 15

## What changed

**Libraries** opens an overview of all libraries with book counts. Use the pencil to rename an existing library. The trash button asks for confirmation and identifies the library whose catalog and reading data will be removed. Source files and managed copies remain on disk. Settings and source actions belong to each card. Open the shelf by selecting its name. Return with **All libraries** or the sidebar.

The book view retains refresh, sorting, filters, folders, layouts, metadata editing and reading. Home, history and quick resume still link directly to specific books. An unavailable library link leads back to the overview. The local database remains at schema 10. Back up profiles from before beta.6 before upgrading. See [network caching](network-cache.md) and [folder browsing](library-folders.md) for the other changes since beta.4.

[Desktop preview](../screenshots/library-overview-desktop.png) · [Phone preview](../screenshots/library-overview-phone.png) · German interface with synthetic libraries.

## Verification

- All 64 Rust tests passed, including explicit integration tests. A synthetic library test covers duplicate, blank and oversized names, preserved book identity, accurate counts, deletion limited to the intended library and surviving original files.
- All 30 Vitest tests and 92 Edge Playwright cases passed. The German management tests cover creating, renaming, configuring, importing into the second library, cancelling and confirming removal, stale links and returning via navigation. Separate cases exercise network sources, hierarchical browsing, metadata, reading and quick resume. Browser tests use synthetic data and simulated native requests.
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks and seven packaging tests passed. The 681-entry dependency inventory was unchanged. OSV and pnpm audit reported no advisories for the checked dependencies.
- Physical ARM64 installation, TalkBack and real Nextcloud and SMB servers remain outside this run. The [manual acceptance checklist](../ACCEPTANCE.md) and [distribution instructions](../RELEASING.md) cover further tests.

## Release packages

The distribution verifier checked the Windows x64 setup, portable ZIP, ARM64 APK and local Android bundle. The portable and Android binaries include the same frontend assets. The release certificate matches beta.4. The Windows packages have no Authenticode signature. The notices ZIP includes five MPL-covered Rust source archives. The automatic license collector found dedicated texts for 527 inventory entries. The remaining 154 include build tools and platform variants. A public release would require further review.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.7-android-arm64-signed.apk | `7681eb6a3950d19fd08f916dc7b9569d727f466533bb44f684f5a91df194c062` |
| Strigis-Reader-0.1.0-beta.7-windows-x64-portable.zip | `2182e8a7a02f98daa9b0c652b32e71c8b77e327bb814c81b35ed0fc2058bcf5d` |
| Strigis-Reader-0.1.0-beta.7-windows-x64-setup.exe | `fabd42381e54a6822096f63d36209d6a5f93cd9db5c213446e333c1750851796` |
