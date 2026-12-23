# Compact interface

2026-12-23 · Unreleased

## Changes

Home displays recent artwork in two rows of books, side by side when space permits. Each progress bar and percentage stays within its own book link. On smaller screens the shelves stack and scroll horizontally. Favorites use small cover thumbnails.

The sidebar, settings, catalog and reader share smaller icons, headings and spacing. At default text size, common controls use 36 CSS pixels with a mouse and 32 in compact mode. The shared minimum remains 44 on touch devices. The app checks accent contrast against the navigation background as well as the content surfaces.

Libraries and collections use the same denser grid, gallery and lists. The grid fits three books across at 360 CSS pixels with default text. Folders reserve space for names and actions below the gallery artwork. Book information shows the cover and reading action first.

On narrow portrait screens the reading settings open from the bottom. The tab strip stays in place while the selected settings scroll. Short landscape windows use the full available height. Book typography, saved profiles, reading positions and storage formats are unchanged.

## Examples

These browser captures use synthetic test data.

- [Home on desktop](../screenshots/compact-home.png)
- [Home on a phone](../screenshots/compact-phone.png)
- [Folder gallery](../screenshots/compact-folders.png)
- [Reading settings](../screenshots/compact-reader.png)

## Verification

The frontend passed formatting, lint, type checking, 40 unit tests and 156 browser scenarios. After moving folder menus below the artwork, the Windows debug build succeeded and all 36 Home, library and collection scenarios passed again. The linker reported import library creation. Automated accessibility scans reported no violations on Home, Libraries, About, Sync and the General and Appearance settings pages at desktop and phone sizes.

The frontend build retains the existing stream compatibility and bundle size warnings. The phone checks used browser emulation. Physical Android testing and manual screen reader review remain outstanding.
