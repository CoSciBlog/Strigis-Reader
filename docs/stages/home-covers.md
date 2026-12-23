# Home cover previews

2026-12-23 · Unreleased follow-up to beta.16

Home starts with the recently opened and recently added shelves. Select a cover or its title to read. The progress bar and percentage appear beneath the recently opened title. Favorites and statistics retain their existing links. The floating button resumes the latest active file. Appearance remains accessible through Settings. The global Quick jump command and its shortcut have been removed.

[Desktop](../screenshots/home-covers-desktop.png) · [Phone](../screenshots/home-covers-phone.png)

The catalog returns cover IDs and identifies online-only files without exposing paths. The shared thumbnail component reads local artwork first. Visible online books without local artwork use the existing preview queue. This can request a preview when Home opens. It does not create an offline copy of a book. Missing or unsupported artwork falls back to a book icon. No schema change is required.

## Verification

Native tests cover custom artwork, reading position, online-only IDs, offline copies and the absence of book transfers during the Home query. Browser checks use synthetic thumbnails and a simulated native bridge. Physical Android and live server checks remain separate.

The Windows test build, Android ARM64 cargo check, Rust formatting, Clippy, Biome, type checks and documentation validation passed. The run passed 74 native tests, 40 frontend unit tests and 156 Edge scenarios. Three opt-in native tests covering scale and loopback HTTPS were skipped. The frontend build reported its existing stream compatibility and chunk size warnings. The linker reported import library creation.
