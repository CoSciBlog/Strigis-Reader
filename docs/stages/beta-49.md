# Strigis Reader 0.1.0-beta.49 · build 57

The top-right corner saves a bookmark at the active reader position. A filled ribbon opens the existing notebook, where deletion requires confirmation. The corner sits outside the page-turn gesture surface. The top widget row leaves room for it, and the focus-mode exit stays at the opposite edge. All controls overlay the page without resizing the text column.

For reflowable text, native selection handles and mouse selection feed a four-color palette on the opposite side of the reading area. An exact match updates an existing highlight using its revision. Annotations remain independent. A selection bookmark stores the start offset and a character number without copying the quote into the bookmark. Highlights keep the selected text and logical separators between paragraphs. Storage and optional sync use the existing reading data categories and schema 17.

## Limits

PDF and CBZ support position bookmarks only. Selections must be text within one section and at most 4,096 UTF-16 units. A WebView without CSS Custom Highlight support can display the saved quote in the notebook. The operating system controls native touch selection menus. Physical Android testing and assistive technology checks remain open. Windows packages are unsigned.

See the [release notes](../../RELEASE_NOTES.md) for installation and the [distribution checklist](../RELEASING.md#github-attachments) for downloads.

## Local verification

Built locally from `48608efafa9c`. Version checks, documentation references, formatting, lint, Clippy, type checking and the frontend build passed. The 494 passing tests include 12 release checks, 5 scheduler tests, 74 frontend unit tests, 110 Rust tests, 4 Android unit tests and 289 browser tests. The phone project skipped one desktop-only window resize check.

Desktop and phone tests cover the bookmark corner, hidden menus, page geometry, navigation, deletion, saving a selection start, write failure and retry, highlighting across EPUB styles and paragraphs, recoloring and reopening. A separate mouse drag check confirmed multi-paragraph highlighting and rejection of selections longer than the limit.

Desktop touch emulation did not produce native long-press selections on either the reader or a plain control page. In the Android API 36 x86_64 emulator, WebView 133 loaded the release frontend with synthetic book data and a simulated storage bridge. Long press selected a word. Dragging the native handle across a paragraph boundary and tapping mint highlighted both paragraphs. A second long press and a sky-blue tap highlighted one word. The corner saved a bookmark and showed a red ribbon on the same page. This exercise did not install the signed ARM64 package.

The portable Windows build migrated a synthetic schema 16 database to schema 17, preserved settings, passed the SQLite integrity check and closed normally. Both Windows binaries contain the expected revision. The tested frontend matched the final build and its asset names were present in the APK. The verified Android signature matches beta.48 and the version code advances from 56 to 57. The Android App Bundle was validated locally and excluded from publication.

The local dependency inventory matched 681 entries. No dependencies were added. Both ZIPs contain the verified license and credit documents. The notices archive includes the five covered source archives. No new advisory scan was run.

## Download checksums

| Package | SHA-256 |
| --- | --- |
| Android ARM64 | `314b6d5cf01868412e59bb0420383aa9d5fe3141f72a9842ac5b23c33a8e1d47` |
| Windows x64 setup | `946ad3f5f9f68d10ae42253d6df7d3a4e123c4c29b8d4aee3f422bb0e2f65b3a` |
| Windows x64 portable | `158d33708f693242e94946a430b8054bd157a0af3500ad149d1b57039a52651d` |
| Third-party notices | `1df2212993dc74fd03010f46b24565c4bd3a970d1ee4c6707874850bf2e20364` |
