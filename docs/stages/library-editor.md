# Library editor

2026-12-22 · Local change after beta.9 · Schema 10

## Behavior

**New library** accepts one optional initial source. **Choose folder** opens the platform picker. **Add network folder** opens the provider browser. A selection can be removed or replaced before saving. Only **Create library** adds the library and starts indexing. If the scan is interrupted, refresh the library to continue.

Open the three-dot menu beside a library to edit its name and settings, refresh the index, add more sources, manage connections or remove the library. Removal requires confirmation. Selecting the name still opens the shelf.

[Desktop menu](../screenshots/library-menu-desktop.png) · [New library](../screenshots/library-create-phone.png) · [Edit library](../screenshots/library-edit-phone.png)

## Verification

Formatting, lint, type checking, Clippy, documentation links and the frontend production build passed. All 30 Vitest tests, 102 Edge cases and 66 Rust tests (including opt-in tests) passed. `pnpm windows` produced a local Windows x64 test executable. The build retained the existing Vite chunk size and stream compatibility warnings.

The browser suite uses synthetic catalogs and simulated native calls. The overview tests cover keyboard navigation, dismissal, duplicate names, cancellation, changing settings, source selection, refresh and confirmed removal. The network tests exercise both a new library and existing connections.

Native tests use temporary storage. The folder test checks label privacy, cancellation, retry after a duplicate name, single use and scanning only the new library. A mapped SMB share covers an unavailable server, initial connection and listing without fetching book contents.

## Limits

Network folder selection can contact the provider to list its contents before creation. Android SMB opens the system picker on confirmation. Verify the platform pickers, permissions and a real server on a physical Android device before distribution. No database migration or new dependency is required.
