# Stage 9 · Beta diagnostics and quality

2026-12-21 · 0.1.0-beta.1 · build 9 · codex/beta-diagnostics-qa

Reviewed the permanent project instructions, context, architecture, development history and previous stage reports through 388f601. The [implementation](../../src/diagnostics/) and tests are in `bc46c0c1ca95`. This is a local beta for testing. No push, tags, publication or stage 10 work.

## What changed

- In the installed app, enable **Settings → Advanced → Developer mode**. The disabled default preserves the basic report and existing consistency check. Restart with monitoring enabled to capture startup. Disable it after diagnosis. The preference is local and excluded from backup and sync.
- The [dashboard design](../decisions/0008-diagnostics.md) describes the seven sections, the available native measurements, event codes, missing samples and limits. Crash signals appear in the event log. Support reports contain a reviewed subset. There is no telemetry or remote diagnostic endpoint.
- In an active book, use **Reader diagnostics** to rebuild the page or save and reload at the current position. The dashboard retains a content-free summary of the last session in memory. Confirm before optimizing the database or removing events. Refreshing the local queue is separate from network tests and transfer.
- Schema 7 tracks generated cover bytes and marks provider probes. Upgrade is forward-only. Older binaries reject the upgraded catalog. Back up important reading data first. Backup format v1 and sync protocol v1 are unchanged.

## Verification

| Check | Result |
| --- | --- |
| Frontend | Biome formatting and lint passed on 90 files. vue-tsc and Vite production build passed. Vitest passed 27 tests across six files. |
| Native | Rust format check, locked strict Clippy for all targets on Windows and all 50 Rust tests passed. The run included ignored workload and HTTPS tests with one test thread. |
| Edge | 72 passed in 51 seconds with three workers. 36 scenarios ran in each of desktop 1440 × 960 and touch phone 360 × 740. The optional local font import case ran with an installed Windows font. No font was added to the project. |
| Persistence | Migrated schema 6 with both kinds of cover. Checked reclassification, cascades, limits, oldest-first eviction and manual preservation. Existing repeat, rollback, newer schema and reading-state checks passed. |
| Providers and recovery | Offline probe leaves queued work intact and distinguishes connection failure from transfer failure. Local TLS fixture exercised DAV, OPDS and a backup slot. Backup round-trip tests exclude planted OPDS login, endpoint and probe markers. Selective, encrypted, invalid-version and rollback checks passed. |
| Privacy | Tested disabled collection, level filter, rotation, restart, invalid event rejection, purge, arbitrary signal fields and SQL rejection. Rust unpacked the single-member ZIP and compared the exact JSON with the prepared preview. |
| Dependencies | pnpm audit reported zero advisories. Regenerated the 673-entry npm, Cargo and Gradle inventory and ran OSV batch queries. No advisory IDs returned. [Security review and outstanding redistribution work](../security_best_practices_report.md). |

Run the [testing commands](../TESTING.md) to reproduce. The checks used deterministic synthetic books and provider data. No personal books, account secrets, debug logs, screenshots or binaries are committed.

## Browser interaction and accessibility review

Used Playwright with Microsoft Edge at `http://127.0.0.1:4173` because the in-app Browser plugin was unavailable. The test bridge supplies synthetic native fields. The browser actually runs Vue, typography, reader adapters and frame sampling. Each diagnostics test checks the title, populated dashboard/version, route, error overlay and page and console errors or warnings.

1. Open Advanced, focus the checkbox, press Space, then open the dashboard. Dispatch a fixture exception containing private markers and verify that IPC sees only its category. Search, filter, select and copy an entry. Preview the selected subset, save through the fixture, confirm deletion and verify that disabling removes the dashboard.
2. Run the fixture integrity check. Verify no optimization call occurs before confirmation. Retry and test a sync account, sample frames and inspect the resulting dashboard. Rebuild and reload an EPUB at page two. Assert one reader and the same page after reopening.
3. Switch to German and 150% interface text with motion reduction. Visit all seven sections and check for horizontal overflow. The first phone review showed that seven wrapping buttons displaced the measurements. The final phone layout uses a labelled native selector. Desktop keeps the seven pressed-state buttons. Screenshots of both layouts were reviewed outside the repository.
4. In a separate light and dark Edge check, Tab moved from Advanced through the seven buttons in visual order. Space opened Performance. The minimum computed text contrast over 38 visible labels, values, controls and descriptions in the sample was 5.79 to 1 in light mode and 8.44 to 1 in dark mode. No overflow or console warnings occurred at 320, 820, 768, 1180 and 360 CSS pixels. Performance buttons and selectors in the automated check were named and at least 44 CSS pixels high. Existing tests also exercise extreme accent colors and system reduced motion.

These targeted checks use [WCAG 2.2](https://www.w3.org/TR/WCAG22/) as a reference. Full assistive technology and contrast coverage across all states remain open. See [the manual acceptance matrix](../ACCEPTANCE.md).

## Profile observations

The numbers are individual Windows debug runs on synthetic data. Elapsed times depend on host load, build flags and the OS cache. The library comparison used the same workload before and after the maintenance changes.

| Workload | Observed result |
| --- | --- |
| 6,001 works split between two libraries | Loading and decoding 3,001 and 3,000 summaries took 154 and 141 ms before, 191 and 196 ms in the comparison run after, and 152 and 143 ms in the final suite. The UI displays 24 at a time. Full library summaries are still loaded for local filters. |
| Insert 3,000 generated 4 KiB covers with a quota check each time | 9.719 s before, 247 ms after and 171 ms in the final suite. Schema 7 replaces a per-insertion scan with a transactional counter. Only over-budget operations walk older generated art. |
| Refresh an unchanged 3,003-entry queue five times | 30,030 row changes before and zero after. 340 ms before, 351 ms after and 272 ms in the final suite. This protects against redundant writes. No general wall-clock improvement is established. The test isolates reconciliation after reading local records. |
| 12,400,000-byte TXT, 259 parts | Native preparation 20.5 ms, 1,200 reads 2.9 ms. |
| 30,315,506-byte EPUB, 400 parts | Native preparation 14.5 ms, 800 reads 288 ms. |
| 63,383,542-byte CBZ, 240 generated 540 × 720 images | Native preparation 5.7 ms, 20 image reads 8.32 s. Image decoding and re-encoding remain costly in debug. Retain the validation boundary. Release-device timings remain unknown. |
| 1,000-page generated PDF, roughly 16 MB | PDF.js first page including browser setup and fixture construction took 773 ms desktop and 792 ms phone layout. Twenty forward turns took 1,065 and 1,022 ms respectively. At most three stage canvases remained in the DOM at each check. These timings include test automation. |
| Eight hours of active reading | 28,801 simulated clock ticks and navigation every 20 seconds produced exactly 28,800,000 active ms and fewer than 2,000 checkpoint callbacks. A continuous eight-hour run remains untested. |

The native text and comic profiles measure preparation and part retrieval, excluding WebView layout and paint. The performance screen samples 60 visible frame intervals. Host memory omits separate renderer processes.

## Native smoke tests and builds

Used a fresh Cargo target tree under `src-tauri/target/beta9`, a clean Windows compile and an Android Gradle app clean followed by an ARM64 build. After committing the implementation, rebuilt both with the Tauri debug commands so that the packaged revision is `bc46c0c1ca95`. The documentation commit is later. These are local debug artifacts with no production signing or installer.

| Artifact | Size in bytes | SHA-256 |
| --- | ---: | --- |
| `src-tauri/target/beta9/debug/strigis-reader.exe` | 33,367,040 | `5ADFCD775B9D0A4E86B812F5EA61E4B8CE84F7C728765F44FDCD714CA7CE830D` |
| `src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk` | 242,159,828 | `130111C2A06F5A2DACCAB9E2A6710C9F9929A8D20EC9708E502FCC670F92E414` |

**Windows x64.** Launched the packaged app without Vite. Windows UI Automation traversed the German library, history, statistics, OPDS, synchronization, settings, backup, storage, reader profiles, speech, About and diagnostics screens. Checked representative controls and ran the database consistency check. Verified beta version, revision, x86_64, Tauri and schema 7. Monitoring started off. Enabled it and checked OS 10.0.26300.10251 and WebView2 159.0.4402.72. The pressed-state Performance control exposed TogglePattern. It reported 16.66 ms mean frame interval and 52.2 MB working set in one sample. Restored monitoring to off. Windows native tests also exercised DPAPI, local voice generation and process memory.

**Android runtime.** Exercised an intermediate x86_64 beta compiled before the implementation commit and the compact selector refinement on the isolated API 36 emulator. Upgraded the existing synthetic catalog. Android 16 and WebView 133.0.6943.137 appeared in the dashboard. Confirmed database optimization, checked integrity, selected one event, enabled the configuration option and saved through the Android picker. Pulled the ZIP and verified the CRC, one diagnostics.json entry, beta version, integrity result, one log, counts for all 30 catalog tables and 27 dependency fields. No planted title, URI, server, password or authorization markers appeared.

With a synthetic EPUB open, requested RUNNING_CRITICAL via Android Activity Manager. The emulator reported about 2.4 GiB total RAM. The sampled app process showed 152,626 KiB PSS and 316,852 KiB RSS. Rebuilt and reloaded the page, verified the unchanged position and the summary after closing, and checked reader preparation time. After force-stop and restart, developer mode remained enabled and startup measured 2,014 ms. Disabled it again, removed the debugging forward and stopped the emulator. This exercises a trim request. It cannot establish physical memory-pressure behavior or prove an OS low-memory kill.

**Android package.** The incremental APK occupied 468,894,802 bytes. A second Gradle app clean and rebuild reduced it to 242,159,828 bytes. The table records the final package. aapt2 reported beta.1, code 9, min API 30, target 37 and ARM64 only. apksigner verified one v2 debug signature. Inspected the embedded revision, native library, storage and reader plugins and background sync JNI entry. The final ARM64 APK has not been run on hardware.

## Open checks and warnings

- Test real ARM64 phones, tablets and foldables, sustained low-memory use, physical hinges, TalkBack and Narrator. Windows support file dialogs, cloud-backed document providers and live third-party OPDS, WebDAV and Nextcloud systems still need independent validation.
- Panic capture is best effort. No deliberate native production crash, OS process dump or renderer crash was induced. Forced termination can leave no event. Support files require private handling.
- Vite reported browser externalization of the sax stream import and a 538 kB lazy PDF chunk. The exercised reader paths passed. Gradle and generated Android sources emitted deprecation warnings, including Java 8 source compatibility. Tauri copied the shared library after Windows denied a symlink. The Windows linker reported import library creation. apksigner emitted a Java native-access warning and verified successfully. Recheck Android tooling and release capabilities before distribution.

Stopped after stage 9.
