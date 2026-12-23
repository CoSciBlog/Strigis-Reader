# Collection navigation and membership · beta.8

2026-12-22 · local branch `codex/collection-navigation` · application revision `6e7dd3f8bbce` · build 16

## Using collections in beta.8

Open **Collections** to see names, libraries and book counts. Use **New collection** to choose a library and name. The pencil renames a collection in place. The trash button asks for confirmation and removes only the collection and its membership links. The sidebar arrow shows shortcuts to individual collections. The same links are available from the phone drawer.

Right-click a library book or focus it and press Shift+F10 to choose a collection. The book details include the same action for touch users. Open **Add books** from a collection to search title and author and select several books. Already linked books are excluded. Changing the query retains the selection. Select members to remove them from the open collection.

[Desktop overview and sidebar](../screenshots/collections-desktop-overview.png) · [Mobile book picker](../screenshots/collections-phone-picker.png). Both images show synthetic data.

## Boundaries

- Each collection belongs to one library. This preserves current sync and backup behavior and keeps identical names in different libraries separate. There is no cross-library membership.
- A library starts without collections. No catalog migration, implicit assignments or deletion of previously named collections takes place. Schema 10 is unchanged.
- Collections have no folder view, folder filter or source controls. A stale shortcut shows a link back to the overview. The grid, gallery and lists work with flat membership.
- The picker reads title and author summaries from the local catalog. It renders in groups of 40. Large candidate lists still occupy memory. No server access or download is required for assignment.
- Browser tests simulate native responses and screen sizes. A physical tablet, assistive technology, live sync and a real network library still need manual verification.

## Checks

The Rust integration test covers empty libraries, distinct collections with the same name, duplicate and invalid names, idempotent membership, cross-library rejection, rollback, counts and preservation of books after deletion. Browser tests cover creation, renaming, sidebar expansion, tablet resizing, narrow drawers, keyboard and context actions, the touch-accessible book details action, selection across searches, removing members, stale links and the absence of folder controls.

The first browser run overlapped a rebuild of the preview directory. The mobile PDF rendering test failed during that run. The complete repeat on a frozen copy of the same packaged frontend passed, including the 1,000-page PDF scenario. No reader change or timeout adjustment was needed.

The final run passed 98 Edge Playwright cases, 65 Rust tests including the explicit integration cases, 30 Vitest checks and seven packaging tests. Biome, vue-tsc, Vite, rustfmt, locked Clippy, version parity and the documentation check passed. The responsive checks include widths of 320, 360, 768, 1180 and 1440 CSS pixels.

## Local verification

The Windows installer and portable binaries carry revision 6e7dd3f8bbce. The ARM64 APK uses the beta.7 release certificate. Both platforms contain the verified frontend assets and collection requests. The Windows builds are unsigned. The local bundle passed validation. Vite chunk warnings, Java and Gradle deprecations remain. No tag or distribution upload was made.

| Local package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.8-android-arm64-signed.apk | `1209099ee2fb8c888c842be812d7741965db424a1e4271716d79d1ae61df5fe6` |
| Strigis-Reader-0.1.0-beta.8-windows-x64-portable.zip | `193135388927a1e0aa4a5fdd695ecc3915d51bb9b75a00dd0be763fc11b1f047` |
| Strigis-Reader-0.1.0-beta.8-windows-x64-setup.exe | `3ce855b4b0fc0a92d2ab185f28c8eaf5a34eec48fe32d0b04443ea009ba7f0f8` |

## Shared shelf controls

2026-12-23 · Unreleased follow-up to beta.16

Libraries and collections share the overview header, empty state, list cards, keyboard-accessible three-dot menu and placement of dialog actions. The sidebar groups expand independently. The phone bar links directly to both overviews. Select the row to browse books. The back arrow returns to the relevant overview. It displays only the chevron at every width. Its tooltip and accessible name identify the destination. The plus button also retains its accessible name when compact.

Use **Edit collection** to rename a collection, **Add books** to pick members and **Delete collection** to confirm removal. The picker is also available on the open shelf. Select multiple books to link them to another collection in the same library. Where collections share a name, their library identifies them in navigation, menu labels, the shelf heading and deletion prompts.

Both views support the same search, sorting, layouts, book actions and individual selection. Folder controls, source management and rescans apply only to libraries. Collections remain flat, and adding a book links the existing catalog entry. The catalog schema and sync format are unchanged.

[Desktop collection menu](../screenshots/collection-menu-desktop.png) · [Phone shelf](../screenshots/collection-shelf-phone.png)

Browser scenarios use a synthetic directory and a simulated native bridge. They exercise keyboard focus and dismissal, duplicate names, an empty catalog, adding books from both entry points, selection across collections and deletion. The phone simulation does not verify a physical Android WebView or a screen reader.

The full run passed 40 unit tests and 158 Edge scenarios. After adjusting title wrapping on generated covers and ordering the CSS rules, the 40 navigation, library and collection scenarios passed again on the final frontend. Biome, type checking, the frontend build and the Windows x64 test build passed. Vite reported the existing stream compatibility and chunk size warnings. The Windows linker reported import library creation.

The icon-only back arrow follow-up passed 22 library and collection scenarios, 40 unit tests, lint, type checks and the Windows test build. The desktop and phone scenarios check the square button, visible chevron, localized name, tooltip and return route.
