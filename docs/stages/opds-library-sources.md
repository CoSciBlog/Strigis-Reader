# OPDS library sources

Development build based on beta.24, 2026-12-23.

## Behavior

- Choose one or more saved catalogs when creating a library. The single selection suggests a name if the library name is blank. Saving a new catalog registers it immediately, even if the library dialog is later canceled.
- Use the library menu to add or remove links alongside folder sources. Clearing all selections unlinks all catalogs from that library. Deleting a catalog globally removes its links. Deleting a library leaves the shared catalog intact.
- Open a catalog in a library to browse and search it online. The browser checks that the link still exists before requesting the first page. Downloads target the originating library. The standalone catalog browser still offers a destination selector.
- Catalogs are never crawled by folder refresh or startup scans. Remote entries are outside offline search and book counts until downloaded. Disconnecting a catalog preserves the downloaded books.

## Storage and compatibility

Schema 15 adds a local join table with cascading foreign keys. Library summaries return catalog IDs and labels. Login storage remains with the catalog. Changes replace the selection in one transaction. Invalid selections roll back the entire change.

Catalog links stay on this device and are excluded from progress sync and selective backup. Back up the entire closed profile before migration. Beta.24 and earlier cannot open schema 15.

## Verification

- All 89 Rust tests passed, including the authenticated loopback HTTPS fixture, OPDS parsing and acquisition, persistence after reopening, shared references, failed selection rollback and deletion behavior. Rust formatting and Clippy passed.
- Biome, Vue type checking, 45 Vitest tests and the production web build passed. The full desktop and phone suite passed 186 tests. After adding a German cancellation and long URL case, all six focused OPDS scenarios passed across both viewport sizes.
- The portable Windows x64 debug application started with a disposable schema 14 profile. Migration to schema 15 preserved cache settings and passed SQLite integrity checks. The embedded interface mounted.
- The final web build passed eight targeted desktop and phone checks, including the German library overview and OPDS scenarios. The Android ARM64 debug APK passed signature verification. Its minimum API level is 30. Use a disposable device profile because the debug artifact shares the release application ID and uses a different signing key.
- Browser tests use a simulated native bridge. No third-party catalog, personal library or physical Android device was used. Live provider interoperability and physical-device navigation still need manual verification.
