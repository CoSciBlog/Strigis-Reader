# ADR 0003 · Isolate reading adapters and render inert content

Accepted for stage 4, 2026-12-21. The explicit stage brief brings fixed pages and Kindle evaluation forward.

## Decision and evidence

Use one session, one active rendering task, one optional search and a small set of typed adapters. Rust resolves IDs under a book, checks the digest and snapshots the stream in private temporary storage. A session token only addresses sections and images in that book. No renderer can request a path, arbitrary URL or script execution. The catalog stays independent of reader capabilities.

| Input | Choice and trade-offs |
| --- | --- |
| EPUB 2 and 3 | Reuse the pinned Rust zip and roxmltree crates for the container, OPF spine, NCX and navigation. Use [parse5](https://parse5.js.org/) 8.1.1 in a worker for inert XHTML parsing. Reflow plain blocks, headings and supported raster images in the host. This sacrifices publisher styling, embedded fonts, SVG, interactive and fixed-layout EPUB. The epub crate 2.1.6 is GPL-3.0-or-later. [EPUB.js](https://github.com/futurepress/epub.js) uses a BSD license but its publisher-document rendering adds iframe and resource policy work. |
| PDF | [PDF.js](https://github.com/mozilla/pdf.js) 6.5.438, Apache-2.0. Use the legacy browser build and local worker for WebView compatibility. Supply bytes directly. Disable XFA, annotations, WASM and worker fetch. Render bounded canvases. No interactive viewer or PDF reflow. The package is PDF-specific. The stream text API supports search where text is present. |
| CBZ | Existing zip and image crates. Natural page ordering and raster-only decoding. This keeps limits on the native side and avoids a second ZIP implementation. No RAR support. |
| FB2 and TXT | Existing roxmltree and UTF-8 decoder with bounded sections. Extract text and headings. FB2 pictures, notes navigation and legacy character sets are outside this subset. |
| MOBI and AZW3 | [Lingo Reader mobi-parser](https://github.com/hhk-png/lingo-reader/tree/main/packages/mobi-parser) 0.4.7, MIT. Use an isolated worker with separate MOBI and KF8 initialization. Check Palm headers and EXTH 121 for a dual book. No DRM support. Only unencrypted, uncompressed or PalmDOC-compressed books qualify. No HUFF/CDIC. Text subset only. |

[foliate-js](https://github.com/johnfactotum/foliate-js) advertises EPUB, FB2, MOBI, KF8 and CBZ plus experimental PDF integration. Its npm release 1.0.1 dates from April 2025. Using a full document renderer would introduce an additional active content surface. The Rust ebook-rs 0.22.0 manifest includes many unrelated services and its MOBI implementation has fallback placeholder content. The simpler mobi 0.8.0 API alone does not establish KF8 layout support. The focused adapters keep ZIP policy, native rendering and position handling consistent.

PDF.js and the Lingo parser had recent registry releases in November 2026. Registry metadata, upstream package licenses, shipped code and advisory results were checked before pinning. Include Apache 2.0 and relevant notices, mark any modified upstream sources, retain MIT and BSD copyrights and permission texts. Keep project code under MIT. The test-only [Kindling](https://github.com/open-greek/kindling) generator is MIT and is not bundled. See the [inventory](../dependencies.csv) and [notices](../../THIRD_PARTY_NOTICES.md).

## Pre-integration experiments

An isolated Vite probe in the ignored workspace loaded original bytes, checked visible text in a laid-out paragraph, inspected PDF text and non-white canvas pixels, and ran as packaged Tauri builds on both platforms. No public test documents were used. Generated a dual KF7/KF8 MOBI and KF8-only AZW3 using Kindling 0.46.4 and a separate standalone MOBI 6 with EXTH. The legacy initializer returned only a header on a dual book. KF8 initialization recovered both chapters. MOBI without EXTH caused an upstream exception and is explicitly rejected.

| One debug run, milliseconds | PDF first page | Dual MOBI | Legacy MOBI | AZW3 |
| --- | --- | --- | --- | --- |
| Windows x64 WebView2 | 100 | 17 | 2 | 6 |
| Android API 36 x86_64 System WebView 133.0.6943.137 | 258 | 60 | 4 | 18 |

These are small-fixture observations, including parsing and initial drawing. The Android app process reported 134,754 KiB total PSS after the combined probe. This includes host overhead and excludes separate renderer processes. No portable per-book memory API was found. Report cache counts and page canvas bytes separately. Browser workers ship as local assets. PDF.js adds a substantial worker and is loaded only for PDF. Kindle initialization can decompress the entire text. Limit input, record counts, decompressed text headers and worker lifetime. Use a watchdog and terminate workers on close. None of these checks establish a hard process memory ceiling or physical-device performance.
