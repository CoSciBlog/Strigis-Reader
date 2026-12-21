# Stage 6 · Reading data

2026-12-21 · 0.1.0-alpha.6 · build 6 · codex/reading-data

Started from the clean stage 5 revision 621bd1b after reviewing the project instructions, prior reports, reader and SQLite schema. The stage 6 brief moved reading data ahead of the proposed fidelity milestone. The [data decision](../decisions/0005-reading-data.md) documents measurements, identifiers, deletion, future conflicts and the JSON, CSV and Markdown formats.

## Using the new features

1. Open a book. Move forward, then back and close it. Book details show the last position and furthest percentage. Choose Unread, Currently reading, Finished, Abandoned or Re-reading. Completion is manual. Marking a book unread keeps its position until you confirm Reset progress.
2. Open Reading tools → Bookmarks and notes. Add a bookmark with a title and optional note, or write a standalone note. For reflowable formats select text first, then choose Highlight or Annotation and a color. Search by title, passage or body. Filter by type, edit, confirm deletion or jump back to the position.
3. Open Reading history or Statistics. Choose a library or book, inspect a session or select a date. Clear both filters to change the daily goal or delete history and statistics. The dashboard labels movement and speed estimates separately. Calendar days use the local time zone.
4. Choose a dataset and export format. Use a private local folder. JSON and CSV cover history, statistics and marks. Markdown covers bookmarks, notes, highlights and annotations. Clearing history removes the underlying sessions and dates. It leaves progress, status, goals and marks in place. Separate exports stay wherever you saved them.
5. In Settings → Developer options, run Check reading database for an integrity check and counts. Structured diagnostic events omit reading text, titles, IDs and paths.

## Verification

- Ran Biome format and lint, Vue TypeScript checking, Vite production bundling, Cargo formatting, locked Clippy with warnings denied and locked tests. **97 tests passed** across 21 Rust, 22 Vitest and 54 Playwright cases. The Edge suite ran 27 scenarios at each of desktop and phone sizes. See [testing](../TESTING.md).
- Covered migration of legacy positions, repeated saves and stale revisions, atomic rollback, reset and re-reading, annotation conflicts, interruption recovery, overlap handling, inactivity, midnight, leap day, New Year and the 23-hour and 25-hour days in New York. Browser tests also cover changed text, filtered export, confirmed deletion and shutdown events.
- An early test exposed a whole-paragraph selection whose boundaries were elements. Normalizing the selection before extracting its text fixed it. The browser test double also needed to serialize Vue state through JSON like native IPC. Both targeted cases passed, then the full suite passed. Reviewed phone and desktop dashboard captures and the notebook on a phone layout.
- Upgraded the dedicated API 36 x86_64 emulator over stage 5 using synthetic documents. All seven saved positions remained. Reopened the second EPUB chapter, created and reopened a bookmark and read back its Markdown via the Android Create Document flow. Navigated to the first chapter and force-stopped the app. After restart the new position appeared on Home. History showed 16 seconds in one interrupted session. The schema 4 consistency check passed with three sessions and one mark. Removed the test forwarding and stopped the emulator.
- Built Windows x64 and Android ARM64 from implementation revision `f1ea34e016cd`. The Windows executable launched with the server stopped. UI Automation verified the German history export control, statistics overview, goal form, library and profile controls, diagnostics, revision and database check. Native Windows tests generated offline voice audio.
- Android package inspection confirmed version code 6, minimum SDK 30, target 37, ARM64 only, both native plugins, the implementation revision and a valid APK v2 debug signature. The debug manifest retains its existing network permissions. No new storage permission, dependency or network synchronization was added.

## Debug artifacts

| Ignored file | SHA-256 |
| --- | --- |
| src-tauri/target/debug/strigis-reader.exe | A51D91DE9725EA14228C52F5C4F144E44CBB8B2C97282D5978FE5382465C657C |
| src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk | D81E2905F48B3A6C46D89949C5DE65D985F1CA6D168532A76A8452DE97E54850 |

## Limits and remaining checks

- The emulator used an intermediate x86_64 build before final selection, percentage, chart and shutdown refinements. The final ARM64 package was inspected without a physical device. Physical foldable, assistive technology, real device sleep and long-duration timing checks remain. Windows native file saving and closing the Windows shell during reading still need manual end-to-end testing. Browser tests simulate the IPC and window events.
- An abrupt termination can lose activity since the last checkpoint. The two-minute inactivity rule approximates engagement. Session and mark snapshots and exports are built in memory. Filter very large histories before export. The native export limit is 64 MiB.
- Each book retains one latest position and one maximum across editions. A mark targets its source file. Inline text highlighting requires reflowable content and CSS Custom Highlight support. Quotes must fit in one section. Changed or unavailable passages require manual review. See the [format limits](04-reader.md).
- Upgrading SQLite is one-way. Older builds refuse schema 4. Local deletion does not erase exported copies. The database and exports contain private reading information. No sync transport, import or remote conflict resolution runs in this stage.
- Existing build warnings cover the lazy PDF chunk, optional sax stream import, MSVC library creation, Gradle and Java compatibility and the Tauri copy fallback for Windows symlinks.
- No remote CI run, release signing, push, tag or publication. Work stops at stage 6.
