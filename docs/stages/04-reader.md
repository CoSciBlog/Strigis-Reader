# Stage 4 · Local reading

2026-12-21 · 0.1.0-alpha.4 · build 4 · codex/reader-engine

Reviewed stage 3 at 9163240 before branching. The stage brief brought PDF, CBZ and DRM-free Kindle support into the reader milestone. See [ADR 0003](../decisions/0003-reader.md) for engine selection, licensing, pre-integration WebView measurements and alternatives. The [feature matrix](../FEATURE_MATRIX.md) distinguishes catalog detection from reading support.

## How to try it

1. Import a test folder into a library, open details, select a format and press **Read**. The reader needs access to a complete, unchanged file. Refresh the library after replacing a document.
2. Tap a page edge, swipe horizontally, use the arrows or turn the wheel. Use Page Up, Page Down, Home, End or Shift plus an arrow. In a zoomed page drag to pan. Contents accepts a page or section number. Search results jump to a passage or a PDF page.
3. Choose reading direction, layout and size or fit in **Reading settings**. Use **Reader diagnostics** for the selected adapter, open and last render times, position, cached sections, estimated canvas bytes, failures and capabilities.
4. Close with the back arrow. Use **Continue reading** on Home or reopen from the library. Each logical book keeps one position tied to the last file used. Layout preferences currently last for one session.

## Supported subsets

| Input | Behavior and bounds |
| --- | --- |
| EPUB 2 and 3 | UTF-8 reflow, up to 3,000 spine entries. NCX or navigation titles per spine item. Plain headings, paragraphs and up to 24 local raster images per item. In-document TOC fragments collapse to the chapter. No publisher styling, embedded fonts, SVG, scripted or fixed-layout content. Encryption declarations including obfuscated fonts cause rejection |
| PDF | Up to 64 MiB and 15,000 pages. Local PDF.js worker, single pages, spreads, vertical scrolling, page labels from available outline destinations and text search. No selection, OCR, forms, annotations or reflow. Specialized fonts and encodings need wider coverage |
| CBZ | Natural filename order, static JPEG, PNG, GIF or WebP pages. Same fixed layouts, fit width, height or screen, 1–4× zoom, pan and right-to-left manga order. No text layer |
| FB2 and TXT | UTF-8 up to 16 MiB. FB2 body paragraphs, titles, subtitles and verse. No inline pictures or interactive footnotes. Long sections split at up to 48,000 bytes |
| MOBI and AZW3 | Up to 24 MiB. Verified standalone MOBI 6 with EXTH, dual MOBI with a KF8 boundary, and standalone KF8 AZW3. Text only. Uncompressed or PalmDOC records. No HUFF/CDIC, missing legacy EXTH or DRM. Headers limited to 3 MiB declared legacy text or 12 MiB KF8 |

Reflow supports native text selection, pagination and continuous scrolling. Percentages estimate the visible position, weighting sections equally. The actual reflow locator includes a content offset independent of generated page numbers. A new position in another format replaces the old one for that work. Search matches within text blocks and returns at most 100 results. PDF extraction is bounded to about 500,000 characters per page. PDF reflow, CBR and DJVU remain deferred.

## Trust and performance

- Rust authorizes catalog IDs and checks the byte fingerprint in a private temporary snapshot. This costs a full read and temporary disk space on open. The session owns the snapshot. Command responses use opaque tokens, indexed parts and constant error codes. Logs omit titles, paths and queries.
- EPUB and CBZ inputs are capped at 512 MiB, 10,000 entries, an 8 MiB central directory, 32 MiB per declared entry and 1 GiB declared total expansion. Per-member ratio checks include an allowance for small entries. No path extraction. Traversal, symlinks, duplicate member names and encrypted entries are rejected. The reader limits actual text member reads to 3 MiB and raster reads to 16 MiB. XML has a 120,000-node cap. XHTML parsing also limits input length, structure and nesting.
- The worker emits inert text blocks and local image references. Host markup is constructed without evaluating book code or importing styles. The packaged CSP limits workers, images and IPC and blocks frames and form submission. PDF receives bytes directly. Rust and worker checks reject unsupported Kindle records. There is no DRM removal.
- Only one session is active. Superseded rendering and searches are cancelled or discarded. Continuous mode renders the current section and up to two neighbors. Reflow caches three text sections. PDF targets four million pixels per page. Native raster decoding uses an 80 MiB allocation limit and 8,192 pixels per axis, with output bounded to 2,400 × 3,200. Image work is lazy. PDF and Kindle still buffer complete input. Current canvas estimates exclude worker heaps, decoder buffers and GPU overhead. No reliable cross-platform process memory measure is exposed in the reader.

## Verification

- Ran Biome format and lint, Vue TypeScript checking, Vite production build, Cargo format check, strict Clippy and locked Rust tests. All 59 automated checks passed. The 17 Rust tests cover native loading, safety and database state. The 10 Vitest cases include hostile markup. The 32 Playwright cases on Edge include 16 reader runs split between desktop and phone layouts. See [test commands and original fixture generation](../TESTING.md).
- Checked actual PDF pixels and search, rapid replacement of page renders, comic page ordering, RTL spreads, zoom and mouse pan, chapter search, Home resume, typography, rotation, resizing and layout changes. Browser tests simulate IPC. Windows native tests cover opening two books, restoring saved offsets, cancellation and changed files. Local package inventory recorded 652 entries. The OSV query and pnpm audit returned no advisories.
- Windows x64 WebView2 ran the isolated engine probe. The final packaged executable launched without a dev server. UI Automation verified the German library, creation control and diagnostics including the source revision, app version and SQLite schema 3. Full native Windows file-picker reading was not repeated for all samples.
- An intermediate integrated x86_64 debug build ran on the Android API 36 emulator with System WebView 133.0.6943.137. The system folder picker granted access to nine synthetic files across seven logical books. Opened all nine files, checked PDF and comic canvases and text markers in both EPUB versions, TXT, FB2, both MOBI variants and AZW3. A touch tap advanced a page. Landfall stayed selected through rotation between 393 × 851 and 851 × 393. After a process restart the persisted tree grant allowed refresh with nine unchanged files and the saved chapter reopened at 53.3%. Removed the temporary debug forwarding and stopped the emulator.
- The emulator pass preceded the final Home shortcut and rendering guard changes. Those changes received desktop and phone browser coverage. Physical Android ARM64, minimum API 30, foldables, assistive technology and stress tests on large commercial documents remain unverified. Small original samples establish compatibility only for the exercised subsets.

## Local debug artifacts

Built with `pnpm windows` and `pnpm android` from implementation commit `1f8d53205203`. Both report that revision. The APK passed apksigner v2 verification. aapt2 confirmed version code 4, minimum SDK 30, target 37, launcher and ARM64 only. The package includes StoragePlugin and requests no broad storage permission. Debug network permissions are present. Reading requires no server.

| Ignored file | SHA-256 |
| --- | --- |
| src-tauri/target/debug/strigis-reader.exe | F85987EE649BB8291F4043152C973D3F0D5FCC0DE83ABC96A68D4F9D2D53C45F |
| src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk | DAB363F0767A2C7609FD79CE9DABF0E7A306373A63D3CC8255BEA13917537A45 |

Vite externalized the optional Node stream import in sax and warned about the 538 kB lazy PDF chunk. The PDF worker is about 1.33 MB. MSVC logged library creation. Android tooling emitted Gradle deprecation and Java native-access warnings. Tauri used a copy fallback for Windows symlinks. No release signing, remote CI run, push, tag or publication. Work stops at stage 4.
