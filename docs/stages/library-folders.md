# Library folder navigation · beta.6 development report

2026-12-22 · branch `codex/library-folders` based on `ac4e911` · application revision `d3ad55e48ac2` · Android code 14

## Using the feature

Use **Libraries → Folders** beside the sort selector. Select a local directory or a connected network source. Open its subfolders, go up one level with the arrow or jump to an ancestor in the path. The layout button cycles through grid, cover gallery, compact list and detailed list. Its icon shows the active layout. Its localized tooltip and accessible name identify the current and next layouts. Turn off **Folders** to return to the flat results.

Each level shows its immediate folders and direct books. The book count includes matching descendants. A book with references in several folders can appear in each of them. A cached copy and its original contribute only once per folder. Files added individually appear at the library root. Active filters and search hide branches with no matches. Switching libraries resets the path and selection.

## Migration and limits

Back up your profile before trying beta.6. Earlier binaries cannot open schema 10. Existing references supply the initial hierarchy. Enable **Include subfolders** and refresh for a complete listing, including empty directories. A shallow or interrupted scan keeps the previous directory snapshot. A path can remain visible for a missing book or retained download. Navigation uses the local catalog and does not check the current state of the server. Refresh explicitly to see remote changes. See the [architecture](../ARCHITECTURE.md#folder-navigation) and [network folder guide](../NETWORK_FOLDERS.md).

## Verification

- Rust formatting, locked Clippy and all 63 Rust tests passed. A temporary local tree checked Unicode directories, empty children, refresh after removal and the absence of absolute paths in the catalog response. A mapped share checked nested empty directories and confirmed that neither adding nor refreshing reads book bytes.
- Biome, vue-tsc, Vite, 30 Vitest tests, version validation and seven packaging tests passed. Unit tests cover duplicate source names, loose files, path boundaries, natural ordering, filtered branches and deduplication.
- Edge passed 90 Playwright cases across the two project configurations. The library scenarios covered all four layouts, local and network paths, navigating up, matching subfolders, empty folders, batch selection, long labels, 26 folders across two pages and library switching. German checks used 1024 × 768 and 360 × 740 CSS pixels. Browser tests simulate the native bridge.
- Physical ARM64 tablet installation, a live Nextcloud account and assistive technology remain untested. The [manual checklist](../TESTING.md#folder-navigation) covers these workflows.

## Local test builds

The first packaging run detected an earlier UI revision in an Android intermediate after the small-screen layout changed. Both platforms were rebuilt from d3ad55e48ac2. The distribution verifier passed. The portable ZIP and the signed APK contain the final JavaScript, CSS and directory migration. Ten library and network browser checks passed again on the final layout. The Android release certificate matches beta.5. Windows packages are unsigned. No upload or publication was performed.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.6-android-arm64-signed.apk | `2388ef51ed097c2f00175218e0b4faf6b31543125c86b1f6dfa7d52e9b30ffc8` |
| Strigis-Reader-0.1.0-beta.6-windows-x64-portable.zip | `b71f4da97d0604f6560a6aa1ae506fa1df287165b5162f70fa95dd10f37030c2` |
| Strigis-Reader-0.1.0-beta.6-windows-x64-setup.exe | `b4dbd9ede1c2e33957779589a494b644db4fb03004a6376fedc67728831a9a4f` |

## Default title order

2026-12-23 · Unreleased follow-up to beta.15

The shared shelf opens with **Title** selected. Each level lists folders by name first and books by title second. Both use the current language and compare numbers naturally. Selecting **Newest first**, **Author** or **Group by series** changes the book order within the current view.

The library browser tests check the initial selection, switching back to newest first, title order inside a network folder and pagination of 26 local folders supplied in reverse order.

## First book covers

2026-12-23 · Beta.17

Grid, cover gallery, compact list and detailed list now use the same book to represent each local or network folder. The first matching book directly in the folder supplies its cover. If there are no direct matches, the first matching book in the subtree supplies it. The selection follows the current search, filters and book sort order. A cached cover from a later volume cannot replace the first volume.

A small folder or cloud symbol distinguishes the thumbnail from a book. Selecting the thumbnail opens the folder. Empty folders and unavailable covers keep the existing icon. Network thumbnails use the book preview queue and do not create an offline book copy. Viewing a folder can trigger preview requests on metered networks. No additional cache, schema change or dependency is required.

[Desktop grid](../screenshots/folder-covers-grid.png) · [Compact phone list](../screenshots/folder-covers-compact.png)

Biome, type checking, 40 unit tests, 152 browser scenarios and the frontend and Windows x64 test builds passed. The four library scenarios passed again with the thumbnail click check. The desktop and phone layouts used synthetic books and a simulated native bridge. Live server access and a physical Android device were not tested.

## Layout button verification · 2026-12-28

The web build, type check, Biome checks, five scheduler tests, 63 frontend unit tests and 56 Edge scenarios for libraries, collections and network sources passed. Tests covered cycling back to grid, keyboard activation, focus, selection, pagination, folder paths and localized labels. Reviewed screenshots at 360 and 1024 CSS pixels. Phone coverage used a browser viewport with synthetic data.
