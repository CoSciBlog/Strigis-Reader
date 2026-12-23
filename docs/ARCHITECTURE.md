# Architecture

Strigis Reader runs in a single Tauri 2 window. Windows enters through `src-tauri/src/main.rs`. Android's Kotlin activity hosts the same frontend and Rust library. Production assets are local, including illustrations, icons and license texts. The frontend has no general filesystem or credential retrieval API. Account, catalog and recovery operations use scoped native commands.

## Navigation and interface

`src/navigation.ts` defines the typed destination and settings registries. Explicit hash links support Back and reload without a server-side router. An empty hash opens the configured start page. Unknown destinations fall back to Home. App.vue handles focus and scroll after navigation. Unavailable features use PlannedFeature.vue. Home reads up to four additions, favorites and recent positions per shelf across libraries. Their links open the preferred file with a trailing `/read`. For recently opened and added books the catalog supplies opaque cover and remote file IDs. Manual covers take priority. The webview requests thumbnails separately, using the existing viewport queue for online previews.

The floating resume button uses a separate catalog query across all libraries. It selects the latest reading or rereading record with a last-read time and a file reference marked available. An available network reference allows a fresh download if there is no verified local copy. The deep link appends `/read/{file}` to use the exact edition that owns the saved anchor. The library verifies membership and availability before opening the reader. This preserves the user's preferred format for future manual opens. The indicator shows the latest fraction, even after moving backwards. The button sits above the phone navigation and is hidden when a dialog or reader is open.

`AppSidebar.vue` renders the same links in the full sidebar, the icon rail and the modal phone drawer. Desktop defaults to expanded at 64rem and above. Tablets start with icons. The toggle stores each layout choice separately under `strigis.sidebar` on this device. Reset restores both defaults. Below 42rem, the menu button and More open the same temporary drawer above the bottom tabs. Choosing a destination, dismissing the dialog or switching layouts closes it. At very small widths relative to text size the bar retains accessible names and hides visible labels. Settings uses the actual content width to switch between two panes and a list with detail navigation. A horizontal two-segment media query separates navigation and content where the WebView exposes fold geometry. Other devices use available width. Safe-area insets protect controls in edge-to-edge layouts.

`tokens.css` owns semantic colors, type, spacing, radii, elevation, density, transition and focus values. `theme.ts` combines OS preference, local settings and accent contrast adjustment. The selected color is retained in storage. Derived foreground colors target a contrast ratio of 4.5 on the panel or 7 in high contrast. Both the OS motion preference and the app switch disable transitions.

## Local settings and translation

Pinia owns preferences. `src/preferences.ts` validates the portable version 2 document, ignores unknown fields and constrains interface text to 85–150% in 5% increments. The document is written to the WebView origin's localStorage under `strigis.preferences`. On first use, existing v1 language and theme choices migrate from `strigis.preferences.v1`. The legacy key is retained for rollback. Newer documents are read-protected against replacement. A storage error shows a localized warning. Reset requires confirmation.

`settingsDocument` is the allowlist for sync and backup. Keep credentials, paths, build details and usage data outside it. Dev-server and packaged origins have separate storage. Only selected preferences enter a sync profile.

Locale files live in `src/locales`. To add a locale, copy en.json, translate each key including plural forms, and register it with its native name in messages.ts. Keep the key parity tests up to date. Automatic selection follows browser language changes, with English fallback. Intl formats the date and numbers. Vue I18n selects localized duration units. Product names, version identifiers and legal texts retain their original wording.

## Storage and diagnostics

Rust opens the private strigis.sqlite3 database and applies ordered SQL files in one immediate transaction. SQLite user_version tracks the last successful migration. Newer schemas are rejected. Schema 1 retains the settings table. Schema 2 adds the catalog. Schema 3 reserves tables for reading progress, sessions, annotations and synchronization records. Per-library scan options live in SQLite. The SQLite schema and the preference document version evolve independently.

The read-only `diagnostics` command returns a startup snapshot. It uses the actual SQLite schema, Rust target OS and architecture, Tauri and SQLite runtime versions, default info log level and the Git revision from build.rs. The filesystem prefix becomes $DATA plus the known application identifier or $APPDATA when the app root is platform-specific. A database filename is appended to that alias. No username or raw directory path crosses the bridge. The frontend adds the application version, milestone build number and elapsed WebView time. Browser preview explicitly excludes native fields.

JSON events on stderr contain level, event and version only. Storage, migration, scan, permission, duplicate, import, metadata and artwork events use constant codes. Never attach raw upstream errors, titles, file names, identifiers or URIs. The optional sync feature retains bounded outcome records in SQLite. Console output is separate from the opt-in fixed-code journal described below. Neither stream is uploaded.

## Local catalog

The Vue catalog client sends typed requests to the Rust library command. The WebView can request a picker or refer to catalog IDs. It cannot supply an arbitrary local file path. Network configuration accepts validated provider endpoints including Windows SMB shares. Summaries contain relative display names and folder labels. SQLite stores private source locators, full original metadata, user overrides and JPEG thumbnails. Treat the database as private user data.

Each library owns logical books identified by UUID. Editions belong to books and files belong to editions. File references record separate locations and scan generations. A SHA-256 digest of the complete byte stream identifies identical content within a library and allows cross-device comparison. A second library may independently index the same file. For different formats, the grouping query prefers a normalized identifier, then a normalized title and author. With no identifier or author, matching titles can group files, including file-stem fallbacks. This heuristic may conflate unrelated works. Different content of the same format stays separate. Local UUIDs are stable across moves and are independent of cross-device matching.

The preferred file supplies the base metadata. A manual edit saves a complete local override. Authors, tags and series are indexed again after saves, resets and changes of preferred file. Manual cover art takes precedence. Reset clears both local overrides. No code writes metadata into the user's book.

### File access and recovery

- The Windows adapter uses native dialogs, UTF-8 paths and metadata stamps. Scans skip reparse points. Android uses the [Storage Access Framework](https://developer.android.com/training/data-storage/shared/documents-files) with read grants for selected documents and trees. The Kotlin plugin queries providers on a worker and transfers ownership of a detached read descriptor to Rust. Non-seekable streams use a temporary private file. The manifest requests no storage permission.
- A blocking worker serializes catalog mutations. Status, cancellation and reads remain available. SQLite uses foreign keys, a five-second busy timeout and WAL. Scans use NORMAL synchronous mode. An interruption can lose recent work after a power failure. Refresh can rebuild it from sources.
- Refresh compares size and nonzero modification stamp. Unknown provider values force a new digest. Each valid file commits independently. Cancellation is checked between entries and 64 KiB reads. A pending provider call or decode must return first. Incomplete traversals skip missing-file reconciliation for that source. Shallow refresh leaves descendants alone.
- A moved file with matching content gains a reference to the same file ID. Explicit relinking requires an exact digest match. A changed file may leave the former version marked missing. Imports use a private digest-named copy and preserve the original reference. Removing a library cascades through its database records. Original files and managed copies stay on disk.
- The embedded provider reads bounded metadata locally. Archive members are read in memory and never unpacked into filesystem paths. XML uses a node limit and disallows DTD processing. The gallery fetches thumbnails by ID for the current page (24 results by default). Automatic JPEG storage defaults to 32 MiB across libraries and is configurable from 1 to 256 MiB. Manual replacements are kept separately. Evicted covers use a typographic fallback.

### Library overview

The sidebar and bottom tab open `#libraries`. This route loads only the list operation with a per-library count of logical books. `LibraryOverview.vue` binds source actions, configuration and confirmation targets to each stable library ID. The three-dot menu opens the library editor, source actions or the confirmation dialog. A single native update validates the name and saves all three settings together. A library ID, its book IDs and its source credentials survive a rename.

`LibraryEditor.vue` stages one optional initial source. The local picker returns a display label and a single-use ticket. Its locator stays in native memory and cancellation discards the ticket. Network configuration stays in the dialog until confirmation. Creation registers the source and library in one transaction, using the existing platform vault for network credentials. The normal refresh runs after commit, so the user can resume an interrupted scan. Empty libraries and subsequent source additions remain supported.

`#libraries/{library}` opens a shelf. Existing book and reader links keep their additional path segments. An invalid library ID shows a return link without opening an unrelated library. Favorites retains a library selector. File import, directory import and linking network sources to libraries remain in the overview.

### Collections

`ShelfOverview.vue` renders the counts, creation button, empty state and list of links for both libraries and collections. Each parent supplies its own actions to the shared menu. The phone bar links to both overviews. `LibraryView.vue` renders a single shelf toolbar for both routes. A collection adds a book picker and omits the folder controls.

The sidebar and `#collections` share a directory of library summaries from the catalog. Each summary contains only the explicitly created collections for that library and their membership counts. A shortcut uses `#collections/{collection}` with an opaque ID. An unknown ID shows a return link. A library with no collections produces no shortcuts.

The detail request limits the book query to the chosen library and membership IDs. No directory roots are requested. The add dialog queries only the ID, title and author of unassigned candidates and renders 40 rows at a time. Both entry points use the same transaction. An invalid book or different library aborts the whole batch. Repeated assignments are idempotent. Renaming preserves the collection ID. Deletion cascades only to membership links.

The existing [sync protocol](SYNC_PROTOCOL.md) still exchanges names within one library. The catalog schema is unchanged. The UI never infers a collection from a library name, folder path or source.

### Folder navigation

Schema 10 stores relative directory paths in `library_folders` keyed by source. A complete recursive scan replaces that source’s listing in a transaction. A shallow or interrupted scan leaves the previous listing intact. Disconnect removes the listing but preserves paths belonging to retained books. The table is device-local and follows source deletion by foreign key.

The books response includes each directory source’s opaque ID, display name, network flag and paths. Location records include the same ID and relative folder. The first path segment is the source ID so duplicate labels and slashes in display names cannot merge two sources. The frontend projects only immediate children, combining directory listings with existing book references. Each logical book contributes at most once to each folder count. Filtered results omit empty branches. Each page contains 12, 24, 48 or 96 directories and books combined. Changing the page size keeps the previous page’s first entry on screen. Choosing a layout leaves the path unchanged. The hierarchy uses the local catalog. Folder artwork follows the first matching direct book in shelf order, or the first matching descendant when no direct book matches. All layouts reuse the book cover component and its visibility-based network preview queue.

## Network library folders

Schema 12 stores a local refresh preference for each library, enabled by default. After mounting, the application starts one sequential queue in the directory store. It skips libraries without refreshable sources. The native worker rechecks the setting and uses the existing incremental scan without opening a picker. A scanner lock excludes concurrent imports, source mutations and maintenance. During startup the cache writer lock is scoped to individual indexing and reconciliation operations so the reader can fetch books while a listing is in flight. Startup cancellation only targets an active startup scan. Completion updates the directory, Home, resume target and current shelf. The queue survives navigation and stops on cancellation. OS and provider calls can delay cancellation.

Schema 11 adds device-wide `network_connections` and per-source `network_links`. The latter cascade on disconnection and prevent deletion of connections with active links. The original source record still accepts the direct configuration. A shared source stores a sealed connection ID and a relative folder bound to the source and library IDs. The native resolver checks the connection ID inside the protected record and validates the joined path. Android SMB resolves child names through the original system-granted tree.

The `#connections` page receives display names, IDs, provider types, sync eligibility and usage counts. Credentials stay in the native vault once saved. A new sync profile can explicitly import a DAV login. The resolver binds its provider, server, base path and login together, and the sync account then manages its own credentials.

Schema 8 adds `network_folders` with a cascading source key and a vault-protected record bound to the source and library IDs. `NetworkFolders.vue` uses typed catalog operations for browsing, connecting, disconnecting and optional Android LAN access. The native `network::Folder` interface supplies bounded directory entries and streaming reads. Schema 9 adds a per-library eviction switch. Refresh records directory entries using relative names and local provisional IDs. A reader request verifies the cache or resolves the path through the native provider, validates the bytes and updates the existing edition and metadata. No file URLs or credentials cross the reader bridge. A failed listing leaves offline copies available. See [ADR 0009](decisions/0009-network-folders.md) and [operating limits](NETWORK_FOLDERS.md).

## Reader

The catalog opens the preferred file by book and file ID. The Rust reader checks membership, streams a private snapshot and matches its size and SHA-256 against the catalog before parsing. It prefers managed storage and can consume non-seekable Android streams. A mutex owns one session. A generation counter cancels superseded opens. The bridge accepts a session token and integer section or image index for subsequent reads. Close drops the snapshot. No book can supply a native command or a new file location.

The typed adapter in `src/reader/types.ts` separates text blocks from fixed page canvases. The registry selects by detected format. The engine serializes progress writes, keeps one to six text sections (three by default) and cancels superseded work. A viewport lays out CSS columns, a sliding vertical window or one or two fixed canvases. The Vue dialog exposes supported controls and current timing, cache, failure and capability data. Search walks sections on demand and returns up to 100 matches.

Native code limits archive sizes, expansion, paths, XML and image decoding. The markup worker returns plain data. The viewport creates its own nodes with textContent and draws local bitmaps. It never mounts publisher HTML. PDF.js gets local bytes and a bundled worker. The packaged content policy restricts workers to the app origin, connections to IPC and disables frames, objects and forms. See [ADR 0003](decisions/0003-reader.md) and the [operating limits](stages/04-reader.md).

Schema 4 extends the latest position per logical book with its edition, file, adapter, status, timestamps, revision, device and separate furthest locator. Reflow anchors combine an EPUB member name or deterministic section key with a UTF-16 offset in the flattened blocks, including one separator per block. Fixed anchors use a PDF page or CBZ entry and a scroll ratio. Switching files starts the new format independently and saving replaces the previous position for that work. Percentage weights sections equally. The anchor drives restoration.

### Reading records

`src/activity/clock.ts` measures contiguous foreground intervals, with a cutoff for inactivity and a separate check for sleep or clock jumps. Navigation saves are debounced. A reader close drains the engine queue. Each native checkpoint validates the reader token and file membership and atomically upserts session and progress through `src-tauri/src/activity.rs`. Session IDs and monotonically increasing revisions make retries idempotent. Startup recovers interrupted sessions at their last checkpoint.

`src/activity/anchors.ts` maps text selections to offsets and checks stored quotes on rendered leaves. Marks remain in SQLite. Book files never change. The notebook handles editing, navigation and filtering. The dashboard reads a transactionally consistent snapshot and uses `statistics.ts` to combine overlapping intervals and split them at local midnight. Only the goal is stored alongside device preferences. Calculated statistics are disposable. The storage adapter accepts a bounded UTF-8 export and gets a destination through the operating system. No new file path argument is exposed.

See [ADR 0005](decisions/0005-reading-data.md) for migration, clock behavior, conflict preparation, deletion markers and export formats.

### Reading preferences and playback

`src/reader/profiles.ts` defines validated ranges, choices and defaults for the version 1 document in `strigis.reading.v1`. Pinia resolves sparse overrides in global, detected format, then book UUID order. Named snapshots retain the effective settings at save time. Changes at a lower priority still apply to every field left unspecified. Resetting one layer deletes only that layer. The separate interface reset leaves reader preferences intact. A future document version blocks replacement.

The shared reader settings component serves both the app settings screen and the active dialog. Typography uses CSS variables and reflows to the previous text offset. Column gaps use the reader container width to compensate for both margins. A locally chosen font stays in a separate IndexedDB store. Only a fixed family key enters the profile. No path, font bytes, utterances or reader telemetry enter the portable interface document.

Widget settings and input bindings are shared. Readers expose mapped actions only while active. WebView input handlers skip modified keyboard chords and form fields. Native commands validate the active session token before applying device changes or speaking. The Android plugin uses a fixed hardware event name for each volume key. The window thread owns the Windows display request. Page dimming and warmth use compositing inside the reader.

The playback component shares one cue list per active section. Sentence and word groups retain UTF-16 offsets. The viewport finds their blocks by binary search and uses a CSS highlight where supported. Advancing into a new section goes through the normal rendering path. Reading speed uses observed forward word movement and elapsed foreground time. The book time estimate projects current section length onto remaining sections. No background scan or additional reading history is required.

See [ADR 0004](decisions/0004-reading-controls.md) for platform contracts and [the stage 5 guide](stages/05-reading-profiles.md) for supported combinations.

## Synchronization

Schema 5 adds cloud_profiles, cloud_queue, cloud_events and cloud_samples. Schema 13 permits a null library owner for application-wide accounts. Legacy accounts are paused until saved again. A single enabled account covers all libraries. The queue holds record keys and digests. Session projections retain fewer fields than complete sessions. A full session takes precedence by UUID in history and statistics.

The Pinia cloud store coordinates visible lifecycle events, transport-independent account settings and review choices. The Rust worker reads allowlisted records, reconciles revisions, asks a provider to conditionally replace a bounded snapshot and rechecks local data inside an immediate transaction. It keeps network waits outside SQLite locks. WebView preferences use a second acknowledgement after application. The store serializes lifecycle events, flushes checkpoints and queues a follow-up when events arrive during a transfer. New settings disable periodic Android jobs. Android requests a final transfer when the WebView becomes hidden. Windows waits up to six seconds for a shutdown acknowledgement. See [ADR 0006](decisions/0006-sync.md) and [protocol v1](SYNC_PROTOCOL.md).

## Catalogs, backup and maintenance

Schema 6 adds feeds, storage_policy, local_backups and restore_preferences. The frontend panels in `src/tools` use the opds, backup and storage_info commands. About uses project_link with a fixed page identifier. [ADR 0007](decisions/0007-catalogs-recovery.md) records limits, trust assumptions, the permission review and package boundaries.

The Rust OPDS client separates saved endpoints and sealed logins from a transient registry of typed link tokens. The feed parser normalizes Atom or JSON without exposing a remote browsing surface. A native worker streams explicit downloads into temporary files. It checks size, format and reader preparation, hashes the contents, then uses the shared scanner index transaction. A download reference contains a storage root discriminator and a digest. The reader can open that private copy without the catalog or original server. A library refresh checks that it is present.

Backups project only selected portable fields from the user settings and SQLite records. The native process verifies the envelope and retains the decoded document for preview. The UI supplies a ticket, target mapping, categories and policy. The native layer rechecks identities in the transaction, rejects duplicate destinations and makes a local safety snapshot before replacement. The transaction also stages pending preferences. The app validates and persists those in its own stores and acknowledges the ticket. An interrupted handoff can be retried on startup. See [backup v1](BACKUP_FORMAT.md) for merge, identity, retention and credential rules.

Storage totals combine SQLite files, WAL and shared memory. Logical sizes for covers, backup payloads and serialized sync event estimates overlap the database total. The reader counts UTF-8 bytes of cached text only and releases it on close. Disk usage counts completed downloads and eligible temporary files under app-owned download roots. New downloads can use the local app data root where it differs. The storage command and download operation share an exclusion guard. Cleanup never accepts a path or a completed download as a target.

See the [extension guide](EXTENSIONS.md) for reviewed integration points and future boundaries.

See [foundation decisions](decisions/0001-foundation.md) and [interface decisions](decisions/0002-interface.md).


## Developer diagnostics and scale

The dashboard uses typed operations on a native worker. A local SQLite sidecar stores an independent policy and bounded fixed-code events. Monitoring never joins the portable settings, backup or sync records. A read-only catalog connection counts known tables and checks integrity. Optimization uses the catalog writer guard. A support ticket binds an exact JSON preview to a single native ZIP writer. See [ADR 0008](decisions/0008-diagnostics.md) for collection limits, lifecycle, timings and export policy.

Migration 007 initializes a single generated-cover byte counter. Insert, update and delete triggers maintain it in the same transaction, including cascades. Eviction reads the oldest generated rows until the excess is covered. Manual art stays outside this budget. Cloud event rows distinguish a probe from a transfer. Refresh compares the profile's stored digests with enabled local changes, updates only changed entries and removes obsolete entries in enabled categories. Disabled categories retain their queue state.


## Distribution boundaries

Installed Windows and Android builds use the OS application roots. The dedicated Windows ZIP build merges a [portable Tauri override](../src-tauri/tauri.portable.conf.json) that resolves Data against the executable directory. This also directs the WebView2 user-data directory into that root. Credential sealing stays bound to the current Windows user.

## Manual updates

[UpdatePanel](../src/UpdatePanel.vue) explicitly invokes [native update commands](../src-tauri/src/updates.rs). Rust checks the repository against package.json and requests up to 100 GitHub releases (4 MiB limit). It selects the highest eligible SemVer, skipping drafts, build metadata, invalid tags and optionally pre-releases. Only strictly newer versions qualify. A private token stays in the view and active request. No input URL, target path, credentials in logs, background polling or automatic execution is supported.

The package must match Strigis-Reader-{version}- followed by windows-x64-setup.exe, windows-x64-portable.zip, android-arm64-debug.apk or android-arm64-signed.apk for the running build. Production Android packages require a separate signing step before publication. Unsigned APKs and bundles are excluded. Missing compatible uploads or SHA-256 digests leave a browser link. Android enforces signer compatibility on installation.

Before transfer Rust rechecks the offer and digest. The numeric asset ID comes from the fixed HTTPS API. A single HTTPS redirect to an approved GitHub asset host drops the credential. One worker streams at most 512 MiB into temporary storage with byte progress and cooperative cancellation between reads. Size and SHA-256 must match before the Windows save dialog or Android document picker. Windows never overwrites an existing file. Checksums supplied by GitHub cannot protect against a compromised publisher account.

Package versions are projected from [release.json](../release.json). The frontend reads the synchronized package and Android code. The Rust build script embeds Git revision and build epoch. The tag job validates the annotated ref and checkout. Packaging creates a local manifest, a dependency inventory, a source and notices ZIP and checksums. Registry data remains plain text in About. [Distribution procedure](RELEASING.md).

## Shared interface conventions

Use the tokens in `src/tokens.css` for foreground, secondary text, background, surface, panel, selected state, radius, elevation, density, focus and motion. The theme derives the primary foreground from the saved accent and checks it against every app surface. Use surface text on filled primary controls. The reading page has independent typography and color settings.

Use primary actions for the next step, outlined actions for alternatives and menus for secondary book or folder operations. Keep accessible names when hiding button text on compact layouts. The shelf query includes status and last position without fetching covers or opening files.
