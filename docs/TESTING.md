# Testing

Complete [setup](BUILD.md) and use the repository root. Run the following in sequence to avoid competing for Cargo's build lock.

```powershell
. ./scripts/environment.ps1
pnpm lint
pnpm test
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
pnpm test:app
pnpm windows
pnpm tauri android build --apk --target aarch64
```

- `pnpm test` runs the scheduler tests and frontend unit tests. Use `pnpm test:app` for a fresh type check, Vite build, desktop and phone browser tests and full Rust suite. Install Python and OpenSSL for the loopback tests described below.
- The runner uses half the available logical CPUs per suite, with at least one worker and caps of six browser workers and four Rust test threads. The suites overlap on machines with at least six logical CPUs. Both report durations and either failure fails the command. Use `pnpm test:app --serial` for one worker at a time on memory-constrained machines or to investigate failures.
- For a focused rerun against the same frontend build, use `pnpm e2e tests/reader.spec.ts` or `pnpm e2e --last-failed`. Run `pnpm build` first if the app changed. Avoid other builds that replace `dist` during browser tests.
- Biome checks formatting and lint. Use `pnpm format` and `cargo fmt --manifest-path src-tauri/Cargo.toml` for local edits.
- Vitest covers preferences, legacy migration and future versions, version parity, locale formatting, route validation and accent contrast. Cargo tests cover repeat migrations, rollback, newer schemas and path redaction in diagnostics.
- Playwright starts Vite preview on 127.0.0.1 port 4173. It runs desktop and phone scenarios, including every destination and settings section, German device language, manual selection, system and manual themes, text scaling, reset and damaged or newer documents. The main flow blocks non-preview requests and fails on page errors or console warnings. Set STRIGIS_SCREENSHOTS to an external directory to capture evidence. The preview labels native fields as unavailable. Library UI tests use a test-only IPC fixture with synthetic titles, exercise the four layouts and independent folder mode, change preferred format, edit metadata, navigate folders and apply batch favorites.
- Check layout at 320, 360, 768, 820, 1180 and 1440 CSS pixels. Verify localized labels and focus at 150% font scale. A simulated resize tests reflow only. Verify hinge behavior on dual-segment hardware separately.
- Launch the Windows executable with the dev server stopped. Check the title, storage.ready event and schema version in the application data directory. On Android verify the APK with apksigner and inspect API, ABI and version with aapt2. On a dedicated test device verify offline startup, rotation, persistence, back navigation and screen reader access. Repeat on a tablet and foldable before making device compatibility claims.
- Use `./scripts/release.ps1 -Validate -Unsigned` for local validation without signing credentials. Review platform logs for warnings. Never commit device logs or diagnostic data.

Run `pnpm audit` and follow the [inventory procedure](../THIRD_PARTY_NOTICES.md) when dependencies change. Review results even when the command exits successfully.

## Collection checks

Run `pnpm e2e tests/collections.spec.ts` against a completed frontend build. Keep the preview directory unchanged throughout the run. The native packaging scripts also rebuild `dist` and can replace lazy-loaded files during browser tests.

With an empty catalog, open Collections and follow the link to Libraries. Compare the placement of the count, creation button and empty state. Test both phone tabs at 320 and 360 CSS pixels. Create identically named collections in different libraries. Check the owner in the list and the open shelf. Use Arrow Down, End and Escape on each menu and check focus returns to its trigger. Add a book through the overview and verify only the target count changes.

Start with two libraries and no collections. Check that the overview is empty. Create a collection in the second library, rename it and open it through the sidebar. Add several books using different searches. Check that books already included are unavailable as candidates and that the folder switch and folder filter are absent. Remove a member and delete the collection. Open its old link. In a library, check right-click, Shift+F10 and the book detail action. Open the folder menu in all four layouts. Try an empty folder and a library without collections. With a search active, add a folder containing a nested book and a previous member. Verify the count, the absence of duplicates and exclusion of similarly named siblings. See the [verification report](stages/collections.md).

## Library checks

Open Libraries from the sidebar and the phone tab. Check that the overview lists book counts without loading complete shelves. Choose a local folder in **New library**, cancel and verify that no entry remains. Repeat with a network folder, then confirm and check that indexing starts. Use the three-dot menu with touch and keyboard. Verify Escape and outside dismissal. In **Edit library**, change settings and try a duplicate name. Check that Cancel leaves both name and options intact. Save a valid change and reopen the editor. Verify cancellation of removal, then remove a disposable library and check the surviving shelf, original file and old links. Add files and folders to the second row, configure it independently and open it by name. Check that source controls remain in the overview. **All libraries** returns to the list. See the [verification report](stages/library-overview.md).

Run `pnpm e2e tests/subfolders.spec.ts` after building. In **New library**, choose a parent containing files, two folders and a deeper folder. Check both naming modes, an existing name, the empty state, cancelling and returning to single-library creation. Confirm only one child and refresh it. Verify the deeper folder is included and sibling and parent files are absent. Repeat with a saved network connection and an Android document tree. See the [subfolder report](stages/subfolder-libraries.md).

Add a file to one of two libraries. Replace a companion image for a previously viewed online book, and assign a custom cover to another book. Select **⋮ → Rescan** in the first library. Check the new file and the reported cover count, the updated preview, the unchanged custom cover and the other library. Verify that online books remain online. Try a broken companion image with no alternative preview. The previous image should survive. See the [rescan report](stages/library-editor.md#manual-rescan).

Windows Rust tests generate all examples in temporary storage. They exercise schema 1 and 2 upgrades, migration failure, seven format detectors, malformed data, metadata and covers, duplicate and moved files, explicit relinking, private copies, nested Unicode paths and removal. A simulated provider supplies 1,000 content URIs with unknown stamps. Tests interrupt the scan, resume it, deny access and check that summaries omit private locators.

For an Android device pass, use synthetic documents and a disposable folder. Pick multiple files and a tree, restart the app, refresh, then revoke access and verify that the permission warning preserves the index. Grant access again. Move a file, relink it and try a deliberately different file. Repeat with a provider that streams content. Confirm that a managed copy survives removal of the source and that library removal retains the originals. Check the installed package for broad storage permissions. A successful APK build and simulated provider test leave the device pass outstanding.

### Book actions

In a filtered library, open a book with multiple formats. Check that the preferred file opens directly and closing the reader restores the list and keyboard focus. Try a missing file and check that book information offers another format or relinking. Open the book menu with touch and the keyboard in all four layouts. Toggle a favorite, assign a collection and mark a book read and unread. Verify the status in book information and confirm that marking unread retains the saved position. Repeat with automatic network cache removal enabled.

### Folder navigation

Switch a library with a single network folder to folder view. Verify the library shows its contents without a source tile or a duplicate path. Open a nested folder and go up to the root. Check that the library back link returns directly to the overview and that the heading menu offers folder actions. Repeat with a single local folder. Add local and network sources with the same label. Include an empty folder, a book at the source root, several nested folders, repeated names and a book with multiple file references. Choose the folder icon, open each source, switch layouts, navigate up and jump to the library name. Check all four layouts on a folder-only page. Verify the first book’s cover across all layouts, including an online first volume with a cached second volume. Change the sort order and filter by volume. Check that the preview follows the first match and that a missing cover leaves the folder icon visible. Check inline counts in the compact list and unchanged navigation and pagination. Check counts, matching subtrees, page boundaries, empty states and long names on small screens. Change libraries and verify the path resets. A recursive refresh should expose empty directories. Check that offline browsing triggers no file transfer. See the [folder report](stages/library-folders.md).

### Network folders

Run `pnpm e2e tests/connections.spec.ts` for the Cloud page. On a disposable device profile save a connection with a base folder. Restart, link the root and a child to different libraries, then verify both refresh and offline access. Check that renaming preserves links and removal is blocked until both are disconnected. For authenticated DAV, create a disabled sync profile, remove the original connection after disconnecting libraries and check that the independent sync account still works. Check that upgrading a copy of a schema 10 database retains manual connections.

Run `pnpm e2e tests/network.spec.ts` after the frontend build. The desktop and phone scenarios use simulated IPC and synthetic directory names. Run `cargo test --locked --manifest-path src-tauri/Cargo.toml network::` for transfer limits, address and listing validation, loopback passive FTP and mapped SMB refresh and disconnect. Include the ignored `sync::dav::tests::loopback_https` test for Nextcloud and generic WebDAV. It uses the repository HTTPS fixture with a test-only trust root.

On a disposable profile add a nested folder with a supported book and an unrelated file. Count complete book transfers separately from listings and cover requests. Expect zero complete transfers on connection, refresh or browsing, one on the first successful open, and none on a second open with the server offline. Check that an online EPUB with a cover shows a preview on the shelf and in details while its badge stays online. Disconnect the network and reopen the shelf to verify thumbnail reuse. Replace the unopened book, refresh and check for updated artwork. See the [cover report](stages/network-covers.md). Check that selecting Finished retains the copy by default. Enable automatic removal in Library settings and mark a book Finished. Check that only its cache reference disappears and that reopening downloads it again and restores the position. Verify shared copies, old imports, cancelled loads, invalid files, unavailable sources and disconnect. Check that the library list excludes server addresses and login details. On Android check grant and denial for LAN access on API 37+, open a share via a tree-capable document provider and repeat after revoking its access. See the [network cache report](stages/network-cache.md).

## Reader checks

Run `pnpm build` then `pnpm e2e tests/reader.spec.ts` for the desktop and phone reader cases. The Playwright fixture supplies the same kind of parts as native IPC, including original compressed PDF, MOBI and AZW3 bytes. The browser runs the actual workers and renderer. TXT and FB2 use simulated native text sections. Rust tests separately exercise the native parsers, archive checks, session cancellation, changed sources and SQLite positions. Vitest checks hostile markup and depth limits.

For native testing, generate seven samples using Python 3.11+ and add the two optional Kindle outputs with Kindling. The last Python invocation refreshes the compressed JSON when both generated outputs exist. These tools are unnecessary for a normal build or test run. Regeneration may change tool-generated identifiers or timestamps.

```powershell
. ./scripts/environment.ps1
python scripts/reader-fixtures.py
cargo install --locked --root .tools/kindling --version 0.46.4 kindling-mobi
.tools/kindling/bin/kindling-cli.exe build .tools/reader-books/Island3.epub -o .tools/reader-books/Legacy.mobi --legacy-mobi
.tools/kindling/bin/kindling-cli.exe build .tools/reader-books/Island3.epub -o .tools/reader-books/Voyage.azw3
python scripts/reader-fixtures.py
```

Open the generated folder under .tools in a new test library. On an emulator use `adb push .tools/reader-books/. /sdcard/Download/StrigisQA/` and grant access to that subfolder. Open each preferred format, switching between the grouped Island 3 variants. Verify the following on each platform.

- Compare Departure and Landfall in both EPUB versions. Search for Marker 140, change size, close and resume from Home. Rotate during reading and restart the app. Check a second book retains its own location.
- Check Pearl, Jasper and Quartz in the PDF, including search and rapid End then Home. Check blue, green then red comic pages, reversed spread order, zoom and pan. Verify the comic has no search.
- Check Dunes and Tide in FB2, paragraph markers in TXT, Marker 7 in standalone North.mobi and Marker 0 in each Kindling output. Test that rejected files show a localized error and can be closed.
- Check diagnostics after changing modes. Compare section count, layout capabilities and canvas allocation with the current view. Inspect logs for accidental titles or private locations.

## Profiles and playback

The same commands cover stage 5. For targeted checks use `pnpm test`, `pnpm build` and `pnpm e2e tests/reader.spec.ts`. To include a successful private font import, set STRIGIS_TEST_FONT to an absolute path to a local TTF or OTF you may use before invoking Playwright. The test imports it into a temporary browser profile, reloads and removes it. No font enters the repository. Invalid font input is tested in every run.

- Vitest covers validation, sparse inheritance, snapshots, widget persistence, directional mappings, modifier exclusions, cue offsets, pause timing, pace estimation and font directory bounds.
- Playwright checks global and format inheritance in a book, theme saving and reloading, widget placement, focus mode, fullscreen requests and restoration, input reset, synthetic pinch, visibility on fixed pages, speech pause and resume with a simulated audio device, and exact RSVP reopening. Browser fixtures do not establish native audio or hardware behavior.
- On Windows run `cargo test --locked --manifest-path src-tauri/Cargo.toml installed_voice_can_generate_local_audio -- --nocapture`. Verify the success message for waveform generation. A machine without installed voices reports the skipped assertion. No audio is played by the native unit test.
- On Android test orientation, fullscreen, keep-awake and all three [volume key mappings](stages/reader-controls.md). Try each key in a paged book, scrolling text and speed reading. Confirm the selected mapping resumes after speed reading and normal volume control returns in menus and outside the reader. Check battery display against the device and ensure a missing value stays hidden. Confirm portrait or landscape policy and the sleep flag revert after closing. Repeat with accessibility enabled and a controller on hardware.
- On hardware with an offline voice, disconnect networking, check rate and pitch changes, skip and pause mid-sentence, test timer expiry, cross a chapter boundary and close during playback. On a device without a voice, verify the explanation and disabled playback. Confirm that debug output contains no text, titles or voice names.

See [stage 5 results](stages/05-reading-profiles.md) for what was run and what remains.

## Reading data checks

Rebuild the Vite preview with `pnpm build` before running `pnpm e2e tests/activity.spec.ts tests/reader.spec.ts`. Use the full commands above for regression coverage.

- Rust tests upgrade a stage 3 schema, compare old and new saved positions, exercise forward and backward movement, replay and crash recovery, confirm reset and re-reading behavior, check deleted IDs and stale edits, and force a failed transaction. The database check combines SQLite quick and foreign-key checks with duration and fraction invariants.
- Vitest simulates the foreground clock, duplicate visibility events, sleep, idle timeout, layout changes, jumps, overlapping devices, repeated revisions, a leap day, local midnight and New Year. It checks JSON round trips, CSV formula handling and Markdown quoting.
- Playwright runs both layouts in America/New_York for the spring and autumn transitions. It checks daily totals of 23 and 25 hours, library filters, export and deletion with synthetic data. Reader tests cover whole-paragraph annotations, editing, search, filters, resizing, jumps, changed quotes, fixed-page capabilities, reset confirmation, background and shutdown events. Browser IPC is simulated.
- For native verification use synthetic books in a disposable profile. Upgrade in place, reopen a prior position, add a bookmark and export it through Create Document or Save As. Check UTF-8 output. Interrupt the reader after a checkpoint. Verify the last stored position, one interrupted session and unchanged elapsed time on the next launch. Run Settings → Developer options → Check reading database.
- Check keyboard and touch selection in a long reflow chapter. Verify a quote spanning paragraphs. Change typography, rotate and return to it. Check an anchor against a different preferred format and return to the original. Test denial and cancellation in the file picker. In a disposable profile only, clear history and confirm that marks, progress, status and goals survive.

See [stage 6 results](stages/06-reading-data.md) for native evidence and remaining checks.

## Synchronization

The standard Rust suite creates separate SQLite databases, synthetic files and an in-memory conditional object store. The Windows test exercises current-user DPAPI. The portable tests cover account and network policy, encrypted and history-only sync, pending changes, interruption after remote commit, different local paths, missing editions, deletion, duplicate keys, clock skew and stale choices. The file test inspects the decoded outgoing document for original content, Base64 bytes and filename, then rereads the source.

Run the additional HTTPS integration test explicitly with Python 3 and OpenSSL available. On Windows the fixture also checks the standard Git for Windows OpenSSL location.

```powershell
. ./scripts/environment.ps1
cargo test --locked --manifest-path src-tauri/Cargo.toml loopback_https -- --ignored --nocapture
```

The test starts scripts/webdav-fixture.py on a random IPv4 loopback port. It creates a temporary certificate and key, passes generated credentials over stdin and first confirms that normal trust rejects the certificate. Only the test agent trusts this ephemeral certificate. The fixture checks PROPFIND depth, authenticated MKCOL with special characters, duplicate names, denied writes, missing parents, GET, conditional PUT, 503 retry, a dropped acknowledgement and stale ETags. The process ends on stdin closure. No persistent trust change, account or Internet connection is required once dependencies are installed.

Run `pnpm e2e tests/sync.spec.ts tests/connections.spec.ts tests/reader.spec.ts` after building for desktop and phone coverage with a mock native bridge. Exercise folder selection with a saved login and a manual account. Verify startup, book open and close, a minute of visible reading, bookmarks and shutdown. Test migration from a disabled and an enabled legacy account on disposable profiles. Verify that neither transfers until explicitly enabled. Check a highlight, network loss and recovery, mobile policy, Windows close and Android backgrounding. Confirm only matching books in either library change and that ambiguous copies are skipped.

For release qualification use a dedicated HTTPS DAV collection and separate Nextcloud test account with app password. Exercise two installed clients, strong ETags, simultaneous PUTs, missing folders, revocation, expired certificates, captive networks and mobile policy. Stop transfers, examine server history for unwanted files and inspect diagnostics for private content. Do not use personal libraries or record credentials. See [stage 7 results](stages/07-synchronization.md).


## Catalogs and recovery

Run the full suites above, including the explicit loopback HTTPS test. The loopback server also requires authentication for a synthetic OPDS 2 feed and book, offers a redirect the client must reject and exercises a separate WebDAV backup object. Only the test HTTPS agent trusts the temporary certificate.

- Rust tests cover Atom/OpenSearch, JSON navigation, query encoding, cross-origin rejection, unsafe XML, format mismatch, short and oversized transfers, cancellation, duplicate downloads, offline bytes and DPAPI. Inspect default exports for application secrets, book and path markers. Check that wrong credentials and malformed versions fail before any change, that a late conflict rolls back both records and safety copy, and that recovery retention is bounded.
- Run `pnpm e2e tests/opds-library.spec.ts` to check inline creation, linked downloads, multiple sources and stale links. On a disposable native profile, link a feed to two libraries, restart offline and check that both links persist. Unlink one, then remove the catalog globally. Verify that downloads remain readable.
- After building, run `pnpm e2e tests/recovery.spec.ts`. Check the mocked bridge on desktop and phone, including hostile metadata shown as text, download cancellation and retry, default privacy, selective replacement confirmation, individual cache clearing and repository URLs.
- On a disposable native profile, upgrade a populated schema 5 database. Save a synthetic catalog with an unreachable HTTPS endpoint and a generated login. Check offline messaging and remove the catalog. Create a local backup, preview it, replace only appearance, confirm one recovery point and reopen a saved file through the OS picker. Ensure previous book counts survive. Change cache limits, reload and verify persistence.
- Before a public release use dedicated OPDS 1.x and 2.0 servers with direct download URLs, multiple file types and long feeds. Exercise interruption and cancellation on a slow connection. Verify real WebDAV contention, Android document providers, physical ARM64 storage pressure and Windows file picker behavior. Keep the fixture library and credentials separate from production data.

See [stage 8 evidence](stages/08-catalogs-recovery.md) for which native checks ran.


## Beta diagnostics and performance

Use a separate local profile. Keep test books, exports, credentials, screenshots and console output outside source control. The local HTTPS test prerequisites above also apply to this full run.

```powershell
. ./scripts/environment.ps1
pnpm lint
pnpm test
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
pnpm test:app
pnpm audit
```

- Review the [license and OSV workflow](../THIRD_PARTY_NOTICES.md) after resolving the Android runtime graph. A successful script run still needs review of printed advisory IDs.
- The full Rust run includes large, synthetic native profiles and the loopback integration. For a profile-only run, use `cargo test --locked --manifest-path src-tauri/Cargo.toml profile_ -- --ignored --test-threads=1 --nocapture`. Compare repeated runs in the same build configuration. The queue checks row writes and the cover tests check counts, eviction order and cascades. Elapsed times vary with machine load and have no pass threshold.
- Reader workload fixtures generate large UTF-8 text, 400 EPUB chapters and 240 JPEGs in temporary files. Playwright generates a 1,000-page PDF for the real PDF.js adapter, advances 20 times and checks canvas count. The eight-hour unit fixture advances a synthetic clock. It does not measure eight hours of process memory.
- Run `pnpm e2e tests/diagnostics.spec.ts tests/reader.spec.ts` for focused coverage. Playwright uses synthetic IPC, locale changes, keyboard activation, live filtering, maintenance and deletion guards, preview and save, and reader recovery. The performance screen samples real browser animation frames. Platform fields in this test are fixtures. The native tests and device checks verify those separately.
- Exercise the disabled and re-enabled states on both platforms. Check a support ZIP with a ZIP integrity tool, parse diagnostics.json and compare with the preview. Search for planted markers and verify the event subset, counts, optional configuration and recent-events state. Never inspect a personal archive for this test.
- Follow the [manual checklist](ACCEPTANCE.md) and record actual results independently. See the [stage report](stages/09-beta.md) and [security review](security_best_practices_report.md) for what was exercised.

## DAV address completion

Run `pnpm e2e tests/connections.spec.ts tests/network.spec.ts tests/sync.spec.ts` against the built UI. Try a bare host, custom port, installation path and a separate Unicode subfolder. Check blur, Enter and folder browsing. Explicit HTTP must stay visible with a localized error. Test certificate rejection and authenticated DAV listings with the native loopback HTTPS fixture.

## Library refresh on launch

Run `pnpm e2e tests/startup.spec.ts tests/overview.spec.ts` after the frontend build. Check navigation during a pending scan, manual mode, cancellation, failure isolation and the shelf count after completion. Native tests cover migration from schema 11, incremental refresh, an interrupted SMB listing during first open and manual refresh after opting out. On a device, start with an unavailable server, verify a later local library refreshes, then reconnect and retry from its menu. Confirm resume alone does not restart the queue.

## Reader menu and Android buttons

Run `pnpm e2e tests/reader.spec.ts --grep "speed reading starts from|Android volume keys"` against a fresh build. Check the default toolbar, both directions of placement, reordering, reload, access to settings from the sidebar and reset. The browser test simulates volume events and the activity resume notification.

After Android setup run `./src-tauri/gen/android/gradlew.bat -p src-tauri/gen/android :app:testUniversalDebugUnitTest -x :app:rustBuildUniversalDebug` for the Kotlin key tests without building a JNI library. On an isolated Android device open a multi-page text, choose the page-turn preset, close settings and check one forward and one backward press. Repeat after returning from Home. Test the speed control separately and confirm the system still handles the keys outside the reader.

## Distribution gates

Run `python scripts/test_release.py` for precedence, version parity, tag rejection, archive credits, SBOM component identity, optimized Windows revisions and native alignment checks. Run `python scripts/check-docs.py` for local references and add --online to request the public URLs in reviewed documentation. Do not enable external requests for unreviewed contributions. Use the [local release procedure](RELEASING.md) to check the frontend fingerprint and offline package inventory.

Follow [RELEASING.md](RELEASING.md) in a clean checkout. On Windows, use an unused per-user installer slot on a disposable account. Verify a previous build first, record a catalog hash after closing, install the new version, exercise About and basic diagnostics, then uninstall with data preservation. Compare the closed catalog and inspect the uninstall entry. Extract the portable archive separately, switch languages, restart and verify the preference, Data folder and isolated WebView profile.

Check APK and bundle manifests separately. Verify 16 KiB alignment and confirm that the only release APK is non-debuggable and matches the pinned certificate. Confirm the local script validates the unsigned inputs before signing. Test the normal app with monitoring enabled, then filter and select events, save .log and JSON, cancel an export and disable collection. Confirm that only selected event codes and safe metadata appear. Use an emulator-specific build in a separate checkout if the test device cannot execute ARM64. Never stage its libraries with the release build. See [the final test record](stages/10-release-report.md) for execution limits.

## Interface regression checks

Run `pnpm e2e tests/launch.spec.ts tests/library.spec.ts tests/collections.spec.ts` against a production build. Check the home links, compact phone toolbar, individual filter removal and reading indicators. On Home, check both recent lists with a custom cover, a network preview and missing artwork. Follow a title to resume reading and confirm that Ctrl+K no longer opens an app dialog. Check narrow layouts, reduced motion, dark mode and text scaling. Repeat on real Windows and Android devices with keyboard and assistive technology before a stable release.
