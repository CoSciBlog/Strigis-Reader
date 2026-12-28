# Library editor

2026-12-22 · Local change after beta.9 · Schema 10

## Behavior

**New library** accepts one optional initial source. **Choose folder** opens the platform picker. **Add network folder** opens the provider browser. A selection can be removed or replaced before saving. Only **Create library** adds the library and starts indexing. If the scan is interrupted, refresh the library to continue.

Open the three-dot menu beside a library to edit its name and settings, refresh the index, add more sources, manage connections or remove the library. Removal requires confirmation. Selecting the name still opens the shelf.

## Offline settings

Each connected network source has a **Keep offline** checkbox. Save changes to apply root selections together with the other settings in one transaction. Cancel discards the edits. The download manager queues newly selected files using the current transfer policy. Removing a selection leaves existing copies and separately selected subfolders intact. Local-only libraries omit these controls. See [network downloads](offline-manager.md).

[Desktop menu](../screenshots/library-menu-desktop.png) · [New library](../screenshots/library-create-phone.png) · [Edit library](../screenshots/library-edit-phone.png)

## Default folder view

In builds after beta.39, enable **Open in folder view by default** in **Edit library** and save. Each visit opens at the top of the [folder hierarchy](library-folders.md). The **Folders** button temporarily switches views, including across shelf refreshes. Clear the checkbox to restore the flat default. The scan depth, book layout, favorites and collections remain independent.

Schema 17 stores the flag in `libraries.folder_view` and defaults to zero for both new and existing libraries. No rescan is needed. Before upgrading, back up the entire closed profile. Beta.39 and earlier cannot open schema 17.

Native tests cover migration from schema 16, failed saves, persistence and isolation between libraries. Browser tests cover cancellation, enabling and clearing the default, temporary overrides, reopening and Android Back in the simulated phone layout.

On 2026-12-28, the web build, type check, formatting, lint, Clippy, 98 native tests, 68 frontend and scheduler tests and 72 targeted desktop and phone browser tests passed. Three opt-in native tests were skipped. Physical Android testing remains open.

## Verification

The following results refer to the original schema 10 editor.

Formatting, lint, type checking, Clippy, documentation links and the frontend production build passed. All 30 Vitest tests, 102 Edge cases and 66 Rust tests (including opt-in tests) passed. `pnpm windows` produced a local Windows x64 test executable. The build retained the existing Vite chunk size and stream compatibility warnings.

The browser suite uses synthetic catalogs and simulated native calls. The overview tests cover keyboard navigation, dismissal, duplicate names, cancellation, changing settings, source selection, refresh and confirmed removal. The network tests exercise both a new library and existing connections.

Native tests use temporary storage. The folder test checks label privacy, cancellation, retry after a duplicate name, single use and scanning only the new library. A mapped SMB share covers an unavailable server, initial connection and listing without fetching book contents.

## Limits

Network folder selection can contact the provider to list its contents before creation. Android SMB opens the system picker on confirmation. Verify the platform pickers, permissions and a real server on a physical Android device before distribution. No database migration or new dependency is required.

## Sidebar shortcuts

2026-12-23 · Beta.17

Select **Libraries** to open management or use the arrow to show library names and book counts. Selecting a name opens its shelf and closes the phone drawer. The active library is highlighted. The icon rail keeps a link to management. Expand the sidebar or open **More** on a phone to access individual shortcuts.

The library list follows the same directory data as the overview. Creating, renaming or removing a library updates its shortcut. Expanding a group requests summaries only. No library content or cover needs to be downloaded to display the list.

The [desktop overview](../screenshots/library-shortcuts-desktop.png) and [phone drawer](../screenshots/library-shortcuts-phone.png) show the German interface with synthetic libraries. Browser checks cover keyboard expansion, independent groups, current-page highlighting, opening a shelf and returning to management.

## Manual rescan

2026-12-23 · Beta.17

Open a library’s three-dot menu and select **Rescan**. The scan checks that library’s saved sources for new files and reports successful cover reloads and cover errors separately. **Edit library** opens the settings and **Delete library** requires confirmation. Deletion removes the local catalog, reading data and collections for that library. Original files and imported copies remain on disk.

[Desktop menu](../screenshots/library-rescan-desktop.png) · [Phone menu](../screenshots/library-rescan-phone.png)

The manual pass reads verified local files, including managed and offline copies, to rebuild embedded artwork from EPUB, CBZ, FB2, MOBI and AZW3. It prefers the selected edition. Newly indexed files already supply their own artwork. Startup refresh stays incremental. User-selected covers are skipped.

For online-only books, the scan reuses the directory listing to reload cached previews. For PDF and plain text, the scan also refreshes cached network previews when a copy of the book is available offline. Missing previews are still requested on demand. A failed replacement leaves the last good image for an unchanged book intact. Reading large local files and requesting previews can take time. Cancellation takes effect between operations and during local file verification. A pending network request may need to finish first.

### Rescan verification

Formatting, lint, type checking, Clippy, the frontend build and the Windows x64 test build passed. Vite reported the existing stream compatibility and chunk size warnings. The Windows linker reported import library creation.

All 77 native tests, 39 unit tests and 152 browser scenarios passed. A temporary local folder and a simulated SMB share covered new files, restored and replaced covers, protected custom images, corrupt replacements and network cache behavior. Desktop and phone browser tests used synthetic libraries to verify menu navigation, the selected library, scan results, editing and confirmed deletion. No live server or physical Android device was used for this check.
