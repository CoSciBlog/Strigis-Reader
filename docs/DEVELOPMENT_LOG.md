# Development log

## 2027-01-02 · Beta.50 release packages

Built [0.1.0-beta.50, build 58](stages/beta-50.md) from `4494a42c6db2`. Verified visible passage colors after a cold restart in an Android WebView test host, a Windows portable profile upgrade, both Windows revisions and Android signing continuity with beta.49.

## 2027-01-02 · Persistent passage bookmarks

[Beta.50](stages/beta-50.md) retains the selected text and its color when saving a reading position. The reader validates the quote before painting it and showing the ribbon. A rectangle fallback supports older WebViews. Point bookmarks retain their original meaning. The existing bookmark sync and backup category now carries the user's selected text.

## 2026-12-31 · Beta.49 release packages

Built [0.1.0-beta.49, build 57](stages/beta-49.md) from `48608efafa9c`. Verified native long-press selection and cross-paragraph highlighting in Android WebView with synthetic data, an isolated Windows portable profile upgrade, both Windows revisions and Android signing continuity with beta.48.

## 2026-12-31 · Bookmarks and highlighting while reading

Added the [bookmark corner and selection palette](stages/beta-49.md) to the reading surface. The actions share the notebook’s mark model, storage, paint layers and optional sync triggers. Desktop and phone checks caught trailing whitespace in double-click selections across styled EPUB runs. The saved range now excludes outer whitespace and preserves internal paragraph boundaries.

## 2026-12-30 · Beta.48 release packages

Built [0.1.0-beta.48, build 56](stages/beta-48.md) from `29a044e371ef`. Verified the chapter image slider on desktop and phone layouts, the portable Windows profile upgrade and the Android certificate against beta.46. Android users must install this version manually once to use the in-app installer for subsequent updates.

## 2026-12-30 · Chapter image size control

Added [Image size in chapter headings](stages/reader-images.md#epub-image-sizing) to the EPUB layout controls. The profile stores a percentage from 50 to 200. Adjusting it updates the page layout for both publisher-sized and fallback icons without changing the body text or its inline symbols.

## 2026-12-30 · EPUB heading ornaments

The reader now uses [bounded percentage widths](stages/reader-images.md#epub-image-sizing) for images next to chapter titles. Previously they were always one em tall, which made numbers and lettering inside the graphics hard to see. The change preserves text offsets and respects **Ignore book CSS**.

## 2026-12-29 · Android update installation

Added [user-initiated Android installation](stages/android-updates.md) after the verified GitHub download. The installer checks package identity, version and signing certificates. The source permission is requested only after the user selects Install update. Windows and manual APK exports retain the save dialog.

## 2026-12-29 · Beta.47 release packages

Built [0.1.0-beta.47, build 55](stages/beta-47.md) locally from `bcc04ef80ecb`. Verified settings on desktop and emulated touch screens, tested progress and menu visibility, checked the Windows portable profile upgrade and matched the Android certificate to beta.46.

## 2026-12-29 · Scrolling through settings

App and [reading settings](stages/reading-tabs.md#scrolling-through-settings) now require a direct tap on a checkbox or a drag starting on the slider thumb. Native controls retain their accessible names and keyboard behavior. Long presses on supported labels still show help.

## 2026-12-29 · Android system bars with reader menus

Added an [Android display preference](stages/05-reading-profiles.md#android-system-bars-with-reader-menus) to show the status and navigation bars when reader menus appear in fullscreen. The reader reserves system insets in the controls, keeping the underlying page size stable. The option defaults to off.

## 2026-12-29 · Footer progress with hidden menus

The [footer progress bar](stages/widget-zones.md#footer-progress) now stays at the bottom of the reading area when the menus disappear. The same bar returns to the top of the footer when controls reappear. The existing position and marker preferences still apply.

## 2026-12-29 · Beta.46 release packages

Built [0.1.0-beta.46, build 54](stages/beta-46.md) locally from `b7cba74f43d5`. Verified page timing on desktop and phone, German settings after reload, the Windows portable profile upgrade and the Android certificate against beta.45.

## 2026-12-29 · Speed reading after page turns

Added [Pause after page turns](stages/in-text-reading.md#pause-after-page-turns) to paged In text playback. The player uses the column change reported by the reader and the existing playback timer. Older profiles retain their timing.

## 2026-12-28 · Beta.45 release packages

Built [0.1.0-beta.45, build 53](stages/beta-45.md) locally from `ebe6f732b510`. Verified the portable Windows profile upgrade and the Android certificate against beta.44. Desktop and phone tests confirmed that a highlight spanning text styles survives the switch to reader formatting.

## 2026-12-28 · EPUB text formatting

Added [local EPUB text styles](stages/epub-styles.md) and an opt-out in the reader's Layout tab. Inline formatting keeps logical offsets for highlights, bookmarks and narration. Compared the logical content of 187 documents from four private EPUBs locally.

## 2026-12-28 · Beta.44 release packages

Built [0.1.0-beta.44, build 52](stages/beta-44.md) locally from `91ebd0264c35`. Verified the portable Windows profile upgrade and the Android certificate against beta.43. The release notes explain how to update all clients before sharing the new file index.

## 2026-12-28 · Reading data for online books

Added [file name hints and listing-only matches](stages/online-reading-data.md) to app-wide sync. Book information reads marks from the local database. Sync can preview unassigned records before a library is indexed. The extended snapshot requires updated clients on all devices.

## 2026-12-28 · Beta.43 release packages

Built [0.1.0-beta.43, build 51](stages/beta-43.md) locally from `a290b5cbdd39`. The library resize test now measures all controls in one layout frame. The full suite passed with one desktop-only case skipped on phones. Verified the portable Windows profile upgrade and the Android signing certificate against beta.42.

## 2026-12-28 · Home book actions

Shared the [library book menu](stages/home-covers.md#home-book-menus) with all three Home book lists. Opening the menu resolves one current record within its library. The menu stays clear of the horizontal scroll area. Browser coverage includes local, online and cached titles, keyboard navigation, collection membership, favorite toggles and changes to reading status.

## 2026-12-28 · Beta.42 release packages

Built [0.1.0-beta.42, build 50](stages/beta-42.md) locally from `5b3cec0175da`. Windows packaging and the portable profile upgrade passed. The signed Android ARM64 APK retains the beta.41 certificate. The five GitHub attachments include the three app packages, notices and download checksums.

## 2026-12-28 · Library offline settings and pagination

Moved persistent network source selection into [Edit library](stages/library-editor.md#offline-settings). Saving validates each edited source against its library. The [results toolbar](stages/library-pagination.md) groups the counts with page size and places the page jump on the following row.

## 2026-12-28 · Beta.41 release packages

Built and verified [0.1.0-beta.41, build 49](stages/beta-41.md) locally from `b9b47649b865`. Both Windows variants and the signed Android ARM64 APK passed packaging checks. The Android certificate matches beta.40. The five GitHub attachments include the three app packages, notices and download checksums.

## 2026-12-28 · Cloud destination folders

Added [folder creation](stages/cloud-connections.md#creating-a-destination) to the sync and backup destination selectors. A single authenticated WebDAV MKCOL creates one child below the current folder. Saved connections and sync accounts resolve credentials in native code. A sync path changes only after the user accepts the selection. Library scanning and backup restoration retain their previous access model.

## 2026-12-28 · App and reader fullscreen

Added a device-local fullscreen preference in Appearance and accessibility. A [reading profile](stages/05-reading-profiles.md#fullscreen) can follow the app or explicitly request fullscreen on or off. The shell and reader serialize native screen requests. Closing a book restores the shell's choice while releasing reader-only controls. Android reapplies hidden system bars when the window regains focus.

## 2026-12-28 · Beta.40 release packages

Prepared [0.1.0-beta.40, build 48](stages/beta-40.md) from revision `2ec442ef5d30`. The signed ARM64 APK retains the beta.39 certificate. The portable Windows upgrade test migrated an isolated schema 16 profile to schema 17. The GitHub download set contains three app packages, notices and checksums. The full eight-file set stays local.

## 2026-12-28 · EPUB icons and illustrations

The reader used to reserve an illustration slot for every raster, including symbols in headings. The [reflow layout](stages/reader-images.md#epub-image-sizing) now groups related text and images while keeping individual offsets for search and highlights. A bounded archive header read supplies dimensions before pagination. A single local raster inside an SVG cover wrapper can now be read without loading publisher markup. Checked all 186 sections of four local EPUBs and measured representative pages at desktop and phone sizes. Only synthetic examples are included in the repository.

## 2026-12-28 · Default library folder view

Added [a per-library folder view preference](stages/library-editor.md#default-folder-view) to the English and German edit dialog. Schema 17 adds a checked flag to each library. The toolbar can override it until the library is reopened. Existing libraries open flat and keep their scan options.

## 2026-12-28 · Library menus during scans

Reproduced disabled overview and library menus during startup and manual scans. Separated foreground form submission from the [scan queue](stages/large-scans.md#using-the-shelf-during-a-scan). Short database edits can run between index batches. A recovered native scan now keeps its place in the queue until polling reports completion. Source removal and maintenance retain their exclusive access checks.

## 2026-12-28 · Control hints

Added [English and German tooltips](stages/settings-and-logs.md#control-hints) for long presses and keyboard focus. A single handler covers controls inside dialogs as well as the main UI. The shelf layout switch uses its current and next views as the hint. The reader keeps its page geometry. Existing book context actions and text selection keep their gestures.

## 2026-12-28 · Shelf layout button

Replaced four layout buttons with a single cycling control in libraries, favorites and collections. The [folder control](stages/library-folders.md) stays independent. The button keeps keyboard focus and the shelf retains the folder, page and book selection. Updated the English and German labels and adjusted the narrow toolbar.

## 2026-12-28 · Android Back in library folders

Reproduced an unexpected return to the library overview in the phone browser fixture. Connected Android Back to [one-level folder navigation](stages/single-folder-root.md#android-system-back). Verified the navigation sequence on the API 36 x86_64 emulator and in both browser layouts. No catalog migration or rescan is needed.

## 2026-12-28 · GitHub release attachments

Separated the [five GitHub attachments](RELEASING.md#github-attachments) from the eight verified local files. Tested staging with the existing signed beta.39 build. The upload checksum list covers the four downloads. Release tests cover unexpected files, changed downloads, incorrect checksums and unsigned staging. No release was uploaded or edited.

## 2026-12-24 · Beta.39 verification

Verified the Windows packages and signed Android APK for build 47. The [release report](stages/beta-39.md) records the settings regression tests, package hashes and device testing limits.

## 2026-12-24 · Beta.39

Prepared [beta.39](stages/beta-39.md) for private Windows x64 and Android ARM64 testing. Build 47 keeps reading progress out of the settings panel.

## 2026-12-24 · Progress bar in reading settings

Reproduced the visible footer progress bar in beta.38 on desktop and phone layouts. The reader now hides the bar and its chapter markers during reading settings and menu customization. Keeping the footer spacing in place preserves the page geometry.

## 2026-12-24 · Beta.38 verification

Verified the Windows packages and signed Android APK for build 46. The [release report](stages/beta-38.md) records local test results, package hashes and device testing limits.

## 2026-12-24 · Beta.38

Prepared [beta.38](stages/beta-38.md) for private Windows x64 and Android ARM64 testing. Build 46 includes the customizable reader menu and Android volume button fixes.

## 2026-12-24 · Reader menu and Android key handling

Moved speed reading to the top bar and added [menu customization](stages/reader-menu.md) in reading tools and Controls. The Android reader now reapplies screen settings on resume and uses the activity's WebView to deliver volume events. Touch exploration keeps priority.

## 2026-12-24 · Beta.37 verification

Completed the full local validation and packaging run in 974 seconds. The [release report](stages/beta-37.md) records the comparison with beta.36, the native library mismatch check, the portable profile test and the final package hashes.

## 2026-12-24 · Beta.37

Prepared [beta.37](stages/beta-37.md) for private Windows x64 and Android ARM64 testing. Build 45 runs validation and packaging locally.

## 2026-12-24 · Local builds

Moved validation and tag checks to the [local release process](RELEASING.md). The frontend fingerprint and ARM64 byte comparison guard reuse across the Windows and Android packages. Local inventory checks compare component identities without registry requests.

## 2026-12-24 · Beta.36 verification

Verified the Windows packages and signed Android APK for build 44. The [release report](stages/beta-36.md) includes the package hashes, the progress bar checks on desktop and phone layouts and the GitHub Actions account limitation.

## 2026-12-24 · Beta.36

Prepared [beta.36](stages/beta-36.md) for private Windows x64 and Android ARM64 testing. Build 44 adds a configurable progress bar and a faster test runner. The bar uses the existing reading position and section boundaries. It works independently of the percentage widget. No database or backup changes were needed.

## 2026-12-24 · Faster test runs

Added a [shared test runner](stages/test-performance.md) for local and CI checks. The browser suite distributes individual cases across workers. The native suite includes scale profiles and loopback HTTPS. Validation runs quick checks first and avoids a duplicate type check.

## 2026-12-24 · Beta.35 verification

Verified the Windows packages and signed Android APK for build 43. The [release report](stages/beta-35.md) records package hashes, the portable profile test, certificate continuity and the GitHub Actions account limitation.

## 2026-12-24 · Beta.35

Prepared [beta.35](stages/beta-35.md) for the private Windows x64 and Android ARM64 test channel. Build 43 includes the reader controls and independent overlay layout.

## 2026-12-24 · Reader widget layout

The title can use the space left by an empty center zone. [Reader widgets](stages/widget-zones.md) now have separate placements for the menu bars and optional overlay. The overlay groups values on a translucent background in each occupied zone and leaves taps and scrolling to the book.

## 2026-12-24 · Reader controls

[Reader controls](stages/reader-controls.md) now keep the book stationary when toggling the bars. Extended the existing Android key mappings and reused the per-book settings for font size, zoom and speed.

## 2026-12-24 · Beta.34 verification

Verified the Windows and signed Android packages for build 42. The [release report](stages/beta-34.md) records package hashes, the portable-profile test, Android certificate continuity, local test results and the GitHub Actions account limitation.

## 2026-12-23 · Beta.34

Prepared [beta.34](stages/beta-34.md) for private testing on Windows x64 and Android ARM64. The Android version code advances from 41 to 42.

## 2026-12-23 · Library pagination

Added [numbered page navigation](stages/library-pagination.md) for books and folders. The shelf supports direct jumps, adjustable page sizes and first and last page controls. Navigating returns focus to the results summary.

## 2026-12-23 · Library folder navigation

Removed the extra source level when a library has one local or network folder. [Single-folder navigation](stages/single-folder-root.md) keeps the source ID for downloads, offline pins and collection membership. Libraries with multiple folders retain their source picker.

## 2026-12-23 · Reader input and page turns

Reproduced missed page turns at desktop margins, on horizontal touch swipes, during slow page loads and on successive taps. [Reader navigation](stages/reader-navigation.md) now distinguishes panning, independent taps and queued page turns. No settings migration is required.

## 2026-12-23 · Notification center

Moved global notices into a [notification center](stages/notification-center.md). The application now tracks scan progress across navigation. The center and storage settings share download controls. History stays in memory and clearing it leaves work in progress intact.

## 2026-12-23 · Beta.33 release verification

Verified Windows x64 and Android ARM64 build 41 from b6f5c33118df. The [release report](stages/beta-33.md) includes package checksums, signing continuity, the browser retest and the GitHub Actions account limitation.

## 2026-12-23 · Faster library scans

Reduced SQLite round trips and repeated directory searches during [local and network scans](stages/scan-performance.md). Added repeatable large-directory profiles and regression coverage for failed batches, retries, duplicates and cover matching. No database migration or new dependencies.

## 2026-12-23 · Beta.32 release verification

Verified Windows x64 and Android ARM64 build 40 from 08ad57782824. The [release report](stages/beta-32.md) records package checksums, signing continuity, local test results and the GitHub Actions account limitation.

## 2026-12-23 · Reading insights and challenges

Added the [calendar heatmap, year story, pace breakdowns, projections and personal challenges](stages/reading-insights.md) to Statistics. Added three JPG designs. No new schema, dependency or synchronization category.

## 2026-12-23 · Beta.31 release verification

Verified Windows x64 and Android ARM64 build 39 from 896acf895fdb. The [release report](stages/beta-31.md) records package checksums, signing continuity, local test results and the GitHub Actions account limitation.

## 2026-12-23 · Cloud drive library sources

Added system folder grants and read-only API clients for OneDrive, Dropbox and Google Drive. Native code handles provider calls and device-protected grants. The [stage report](stages/cloud-drives.md) covers OAuth setup, Google Drive's system picker on Android and pending live tests.

## 2026-12-23 · Beta.30 release verification

Verified Windows x64 and Android ARM64 build 38 from 2b3e93c7af5b. The [release report](stages/beta-30.md) records package checksums, signing continuity, local test results and the GitHub Actions account limitation.

## 2026-12-23 · Network downloads and offline search

Added a shared queue for network books and folders, configurable workers and retry delays, pinned subtrees and foreground refresh. Schema 16 stores local rules, cache usage and catalog snapshots. The [implementation report](stages/offline-manager.md) describes the scope, safety checks and remaining device tests.

## 2026-12-23 · Beta.29 release verification

Verified Windows x64 and Android ARM64 build 37 from b077a2927cde. The [release report](stages/beta-29.md) records package checksums, signing continuity, local test results and the GitHub Actions account limitation.

## 2026-12-23 · Rescan all libraries

Added a three-dot menu next to **New library**. The [overview scan](stages/rescan-all.md) runs the existing manual scan for every library in one batch. Initial indexing after importing subfolders keeps its lighter refresh mode.

## 2026-12-23 · Beta.28 release verification

Verified Windows x64 and Android ARM64 build 36 from b38fe620ab5c. The [release report](stages/beta-28.md) records the package checksums, Android signing continuity, local test results and hosted workflow limitation.

## 2026-12-23 · Reader image options

Added independent image fitting and enlargement options to the reading profiles. Checked cover sizing, page turns around illustrations and the modal viewer with synthetic books. The [reader image report](stages/reader-images.md) describes the format boundaries and verification.

## 2026-12-23 · Beta.27 release verification

Verified build 35 from b371d08f5946 for Windows x64 and Android ARM64. The [release report](stages/beta-27.md) records local test results, the hosted workflow limitation, signer continuity and package checksums.

## 2026-12-23 · Desktop reading settings

Widened the in-book settings sidebar and made the tabs wrap on desktop. The book keeps its viewport size when the panel opens. Search and other reader panels retain their original widths. See the [reading settings report](stages/reading-tabs.md).

## 2026-12-23 · Reader widget zones

Replaced separate visibility, position and alignment menus with six zone checklists. Migrated existing placements and preserved individual styles. See the [widget zone report](stages/widget-zones.md).

## 2026-12-23 · Reader header and footer

Added an opt-in preference shared by all books. The reader starts with both bars hidden and uses the existing center zone to toggle them. The saved center action and independent upper and lower widgets are preserved. See the [reader verification report](stages/reader-bars.md).

## 2026-12-23 · Documentation, credits and beta.26

Updated README, changelog, credits and license metadata. Added offline credits to Settings and checked the credits and MIT text in the app and packaged archives. See the [build 34 verification report](stages/beta-26.md) for test results and checksums.

## 2026-12-23 · Beta.25 release verification

Verified build 33 for Windows x64 and Android ARM64. The [release report](stages/beta-25.md) records schema migration, the portable startup check, local test results, package checksums, signer continuity and the unavailable hosted runner.

## 2026-12-23 · Sidebar cleanup

Removed the duplicate About entry from the sidebar and mobile drawer. Kept the settings section, direct links and saved start page. See the [navigation checks](stages/settings-and-logs.md#sidebar-cleanup).

## 2026-12-23 · OPDS library sources

Added local catalog links to new and existing libraries in schema 15. Reused the catalog browser and acquisition flow with the originating library as the download target. See the [implementation and verification report](stages/opds-library-sources.md).

## 2026-12-23 · Beta.24 release verification

Verified build 32 for Windows x64 and Android ARM64. The [release report](stages/beta-24.md) records schema migration, the portable startup check, local test results, package checksums, signer continuity and the unavailable hosted runner.

## 2026-12-23 · Settings, network backups and daily logs

Reorganized settings and preserved old navigation links. Added backup and restore through saved DAV folders, migrated cache limits to schema 14 and added opt-in daily diagnostic files with local retention. See the [implementation and verification report](stages/settings-and-logs.md).

## 2026-12-23 · Beta.23 release verification

Build 31 packages explicit offline downloads for Windows x64 and Android ARM64. The [release report](stages/beta-23.md) records package checksums, signing continuity, the portable startup retest and remaining device checks.

## 2026-12-23 · Offline downloads from the library

Book menus, book information and folder menus can now save network files to the existing private cache without opening the reader. Folder downloads reuse listings, report progress and share the scan queue. See the [implementation and verification report](stages/offline-downloads.md).

## 2026-12-23 · Beta.22 release verification

Build 30 packages large folder scans and concurrent library creation for Windows x64 and Android ARM64. The [release report](stages/beta-22.md) records verification, signing continuity, remaining acceptance work and package checksums.

## 2026-12-23 · Large scans and library creation

Removed the network tree entry cutoff, raised individual listing and path limits, protected previous snapshots on partial walks and separated creation from scan ownership. Initial indexing joins an application-level queue. The [stage report](stages/large-scans.md) covers safeguards and tests.

## 2026-12-23 · Beta.21 release verification

Build 29 packages reading statistics images and native sharing for Windows x64 and Android ARM64. The [release report](stages/beta-21.md) records verification, signing continuity, remaining acceptance work and package checksums.

## 2026-12-23 · Share reading statistics

Added local JPEG composition for statistics and individual books, a device-local resolution preference, native file saving and Android and Windows sharing. The [stage report](stages/statistics-images.md) documents data boundaries, checks and limitations.

## 2026-12-23 · Beta.20 release verification

Build 28 packages startup, cover and direct reading improvements for Windows x64 and Android ARM64. The [release report](stages/beta-20.md) records verification, signing continuity, remaining acceptance work and package checksums.

## 2026-12-23 · Startup and direct reading

Deferred secondary views, scoped direct reading queries to a single book, shared local artwork requests and guarded against stale shelf and scan responses. The [performance report](stages/performance.md) records synthetic measurements and limits.

## 2026-12-23 · Beta.19 release verification

Build 27 packages the new reading statistics for Windows x64 and Android ARM64. The [release report](stages/beta-19.md) records verification, signing continuity, remaining acceptance work and package checksums.

## 2026-12-23 · Reading statistics

Added a Home summary, an interactive year and month report with ranked books, and expandable statistics in book details. Local and synchronized measurements share the same interval and pace calculations. See the [implementation and verification report](stages/reading-statistics.md).

## 2026-12-23 · Beta.18 release verification

Build 26 packages the compact interface and separate libraries for selected subfolders. The [release report](stages/beta-18.md) records the automated checks, Windows upgrade simulation, Android signing continuity and verified package hashes.

## 2026-12-23 · Libraries from subfolders

Added a shared folder preview to new library creation, atomic creation from selected children and a cancellable indexing pass. Android resolves the label of each selected child within the original document tree. See the [implementation and verification report](stages/subfolder-libraries.md).

## 2026-12-23 · Compact interface

Updated the light and dark palettes, shared spacing, navigation, book shelves, settings and reader controls. [Interface notes](stages/compact-interface.md) describe pointer and touch sizing, the phone layout and regression checks. Catalog storage and reading profiles are unchanged.

## 2026-12-23 · Beta.17 release verification

Build 25 includes shared library and collection navigation, manual cover refresh and artwork on Home and folders. All 77 Rust tests, 40 frontend unit tests, 156 browser scenarios and seven release checks passed. The [release report](stages/beta-17.md) records package hashes, the portable upgrade test and outstanding device checks.

## 2026-12-23 · Home cover previews

Removed the Home banner and the global Quick jump command. [Recent shelves](stages/home-covers.md) use the same local artwork and network preview loader as library books. Reading progress stays beside each recently opened title. The floating resume button still opens the latest active file.

## 2026-12-23 · Consistent library and collection views

Libraries and collections now share [overview cards, menus and shelf controls](stages/collections.md#shared-shelf-controls). Both sections have direct phone navigation. Their icon-only back links retain localized tooltips and accessible names at every width. Opening the book picker from an overview loads candidates for the selected collection. The library name distinguishes otherwise identical collections. Folder navigation remains specific to libraries.

## 2026-12-23 · First book covers for folders

All four layouts now use the first matching book in the current shelf order for [folder previews](stages/library-folders.md#first-book-covers). Direct books take precedence over descendants. An online first volume keeps its place even if another volume has cached artwork. The existing thumbnail loader handles network requests.

## 2026-12-23 · Manual library rescan

The library menu now explains what [Rescan](stages/library-editor.md#manual-rescan) does alongside Edit library and Delete library. The manual scan checks saved sources and reloads generated covers for the selected library. Startup checks stay incremental. Neither operation overwrites a user-selected cover.

## 2026-12-23 · Library sidebar shortcuts

Libraries and collections share sidebar controls and can expand independently. The [shortcut list](stages/library-editor.md#sidebar-shortcuts) uses the existing directory summaries and direct shelf routes on desktop, tablet and phone.

## 2026-12-23 · Beta.16 release verification

Build 24 packages the default title order for shelves and folder contents. All 76 Rust tests, 39 unit tests, 150 browser scenarios and seven release checks passed. See [the report](stages/beta-16.md) for package hashes and device testing limits.

## 2026-12-23 · Default shelf order

Libraries, favorites and collections open in title order. The existing locale-aware numeric comparison orders numbered titles naturally before pagination. Folder navigation keeps each level's folders above the books. See the [sorting checks](stages/library-folders.md#default-title-order).

## 2026-12-23 · Beta.15 release verification

Build 23 packages in-text speed reading, pauses for illustrations and tables in word display, and tabbed reading settings. All 76 Rust tests, 39 unit tests, 150 browser scenarios, six German preview checks and seven release checks passed. See [the report](stages/beta-15.md) for visual checks, package hashes and device testing limits.

## 2026-12-23 · Reading settings tabs

Replaced the wrapping category buttons with a shared tab bar in the reader and app settings. The reader keeps the tabs visible while a settings panel scrolls. My profiles groups profile management and the reset for the selected scope. The change preserves existing preferences and does not change the storage format. See [the report](stages/reading-tabs.md).

## 2026-12-23 · Illustrated speed reading

The word display now pauses for supported illustrations, tables and preformatted passages. Users can choose timed continuation in playback settings. The viewing interval starts after image decoding. A failed image pauses playback and shows the alternative text when available. See [the reader report](stages/in-text-reading.md#illustrated-word-display).

## 2026-12-23 · In-text speed reading

Added a second speed reading presentation. A temporary word guide uses the page's text offsets, reader colors and existing pacing controls. The guide moves through pages and scrolls only when the word leaves the visible area. The toolbar has its own space below the page. Display preferences inherit through existing profiles. See [the implementation report](stages/in-text-reading.md).

## 2026-12-23 · Beta.14 release verification

Build 22 packages the updated UI and Quick jump navigation. All 76 Rust tests, 36 unit tests, 132 desktop and phone scenarios and seven release checks passed. The browser audit led to a heading correction and screenshot inspection caught a stale close event when reopening Quick jump. Both are fixed. See [the report](stages/beta-14.md) for visual checks, package hashes and device testing limits.

## 2026-12-23 · Navigation and reading interface

Updated shared surfaces, typography, density, interaction states and custom accent contrast. Home prioritizes the current book. Quick jump searches translated pages, settings and local directory summaries, with keyboard selection, dialog focus management and diacritic matching. The library shows removable filters and reads position and status through one left join in the existing shelf query. Marking a title unread hides the indicator without resetting the saved position. The reader keeps its independent page themes.

## 2026-12-22 · Beta.13 release verification

Build 21 packages the app-wide sync changes and library navigation improvements. All 75 Rust tests, 36 unit tests, 128 desktop and phone browser scenarios and seven release checks passed. The portable upgrade and two shutdowns passed with a disposable schema 12 profile. Windows packages and the same-signer Android ARM64 release passed distribution checks. See [the report](stages/beta-13.md) for hashes, fixture corrections and remaining device checks.

## 2026-12-22 · Application-wide synchronization

Schema 13 decouples active accounts from a library and pauses previous configurations until the user approves the expanded scope. A folder picker supports stored and manual DAV logins. A compact category grid keeps individual privacy choices. Serialized transfers follow app and reader activity, including checkpoints and mark edits. The v1 wire protocol keeps legacy object names. Ambiguous copies are skipped. Windows bounds final sync and Android suspension can still interrupt the last request.

## 2026-12-22 · Book file sizes

Book information displays each known file size in decimal MB with up to two localized decimal places. Positive sizes below 0.01 MB show a less-than sign. Unknown sizes remain hidden. Biome, Vue type checking, the frontend build, 36 unit tests and 20 desktop and phone browser scenarios passed, including a German network book example.

## 2026-12-22 · Book actions and direct reading

Selecting a book opens the preferred file and returns to the filtered list on exit. Missing files lead to book information for relinking or choosing another edition. Home shelf titles and reading history also link directly to the reader. All four library, favorite and collection layouts share the book menu for information, read and unread status, collection assignment and favorites. The status command preserves saved positions and honors optional network cache removal. Biome, Vue type checking, the frontend build, 35 unit tests and 76 desktop and phone browser scenarios passed. Browser checks used synthetic data and mocked native commands. No physical device was tested.

## 2026-12-22 · Folder actions

Shared the accessible three-dot menu between libraries and folders in all four layouts. The collection picker shows the entire indexed subtree and the number of new members per collection. It skips existing members and duplicate file references, including cached network copies. This is a one-time assignment. Biome, Vue type checking, the frontend build, 35 unit tests and 28 desktop and phone browser scenarios passed. After refining popup positioning, all 14 library, overview and collection scenarios passed again, including a network folder without any collections.

## 2026-12-22 · Folder layouts

The four layout controls now apply to folders and books together. The gallery and detailed list use one representative book from the filtered subtree, preferring existing cover art. Empty folders and unavailable previews retain their icons. Biome, Vue type checking, the frontend build, 34 unit tests and 24 browser scenarios passed. After adjusting the gallery badge, all four library scenarios passed again with extra pagination and long-name checks. Browser checks used synthetic data on desktop and phone layouts.

## 2026-12-22 · Manual library refresh

Removed the standalone refresh button from the shared book view. The library overview retains **Refresh library** in each three-dot menu. Startup refresh, progress and cancellation are unchanged. Biome, Vue type checking, the frontend build, 33 unit tests and 10 desktop and phone browser scenarios passed.

## 2026-12-22 · Library folder entry

Switching a library to folder view enters its sole local or network folder automatically. The library breadcrumb still leads to the source list and individual imports. Libraries with multiple folder sources keep the chooser. Biome, Vue type checking, the frontend build, 33 unit tests and 24 desktop and phone browser scenarios passed.

## 2026-12-22 · Library selection

Removed **Select page** from flat and folder-based libraries. Book checkboxes, batch actions and **Deselect all** remain available. Collections and favorites keep their existing controls. Biome, Vue type checking, the frontend build, 33 unit tests and 10 desktop and phone browser scenarios passed.

## 2026-12-22 · Private distribution · 0.1.0-beta.12

Built online network cover previews from `2e9d6489b0c0` on `codex/release-0.1.0-beta.12`. All 118 Edge scenarios passed on a serial rerun. All 33 Vitest, 71 Rust and seven packaging tests passed. Verified both Windows packages, the ARM64 APK with version code 20 and the beta.11 signing certificate, and the local Android App Bundle. The [release report](stages/beta-12.md) records package checksums and test limitations.

## 2026-12-22 · Network cover previews

Added visible-only cover loading for online books with a two-request queue and native thumbnail caching. Companion images, Nextcloud previews and bounded EPUB or CBZ reads use the existing network credentials. A refreshed file revision invalidates generated previews for unopened books. No schema or dependency changes. See the [verification report](stages/network-covers.md).

## 2026-12-22 · Private distribution · 0.1.0-beta.11

Built the DAV address fix from `0473601af273` on `codex/release-0.1.0-beta.11`. All 114 Edge, 32 Vitest, 71 Rust and seven packaging tests passed. Verified both Windows packages, the ARM64 APK with version code 19 and the beta.10 signing certificate, and the local Android App Bundle. The [release report](stages/beta-11.md) records package checksums and test limitations.

## 2026-12-22 · DAV address completion

Added shared HTTPS completion for Nextcloud and WebDAV hosts in Cloud, direct library sources and new synchronization accounts. The address watcher compares the effective server so automatic completion preserves the password. Native folder checks reject malformed authorities and explain explicit HTTP before connecting. The existing DAV listing verifies access before persistence. Sync testing remains an explicit action. No schema or dependency changes.

## 2026-12-22 · Private distribution · 0.1.0-beta.10

Packaged the library editor, shared Cloud connections and startup refresh from `0941ff0d92d7` on `codex/release-0.1.0-beta.10`. Android code 18 retains the beta.9 release certificate. The isolated Windows portable upgrade test verified automatic indexing and per-library opt-out across two launches. All 110 browser, 70 Rust, 30 Vitest and seven release tests passed. See the [verification report](stages/beta-10.md) for hashes, schema 12, upgrade advice and remaining physical device checks.

## 2026-12-22 · Library refresh on launch

Implemented an app-owned, cancellable queue for local and network sources. Schema 12 defaults existing libraries to automatic refresh. The editor can disable it per library and manual refresh remains in the three-dot menu. Separated scanner ownership from reader cache writes to allow opening books during slow directory listings. Added coverage for upgrade, manual override, failure isolation and navigation. The initial diagnostics fixtures returned an invalid list, so the shared directory now validates it before replacing cached summaries.

## 2026-12-22 · Shared Cloud connections · Unreleased

Added the Cloud page, shared folder selection and optional login reuse when setting up a new DAV synchronization account on `codex/cloud-connections`. Migration 11 retains existing direct library sources. The [verification report](stages/cloud-connections.md) covers 68 Rust tests, 30 Vitest tests, 106 Edge cases, Windows compilation, Android ARM64 checks and outstanding device testing. No publication.

## 2026-12-22 · Library editor · Unreleased

On `codex/library-editor`, moved local and network source selection into creation. Each library now has a three-dot menu. The editor saves its name and settings in one operation. A new library and its optional first source are committed together before indexing. See the [editor report](stages/library-editor.md) for behavior, screenshots and remaining device checks.

All 66 Rust tests, 30 Vitest checks and 102 Edge cases passed. The Windows test build succeeded. No Android device test or publication.

## 2026-12-22 · Private distribution · 0.1.0-beta.9

Created `codex/release-0.1.0-beta.9` from 9ae8360. Build 17 at 9eba5d4a26e2 combines the collection overview, the persistent sidebar logo and the book detail progress bar. No schema or dependency changes were needed. The [release report](stages/beta-9.md) records package checks and outstanding device testing.

The final local suite passed 100 Edge cases, 65 Rust tests, 30 Vitest checks and seven packaging tests. The dependency inventory matched the previous release. OSV and pnpm audit reported no advisories.

The Windows x64 setup, portable ZIP, signed Android ARM64 APK, notices and checksums passed local verification. The signer matches beta.7. The validated Android App Bundle stays local.

## 2026-12-22 · Reading progress in book details

Book details show a labeled progress bar below the reading status for books with reading activity. The bar follows the last saved position. A higher furthest position remains visible separately. Marking a book unread hides the bar without discarding its position. Confirming a reset clears it. The change uses existing reading data and translations.

Biome, vue-tsc, Vite, 30 Vitest tests and four focused Edge cases passed. Tests covered English and German book details, backtracking, status changes, cancellation and reset in desktop and phone layouts. The existing beta.8 packages predate this change.

## 2026-12-22 · Collapsed sidebar logo

The icon rail retains the original Home link and centers its logo above the expand button. Only the app name is hidden. Biome, vue-tsc, Vite, 30 Vitest tests and 10 Edge sidebar and collection cases passed. This frontend change follows the local beta.8 packages.

## 2026-12-22 · Collection navigation and membership · 0.1.0-beta.8 (local)

Branched `codex/collection-navigation` from b062933. Commit accf4dd added collection summaries, scoped member and candidate queries, in-place renaming and atomic membership validation. Commit 1ce6634 added the overview, sidebar links, a context action and a searchable picker. Commit 6e7dd3f identifies the local build as beta.8, code 16. The catalog stays at schema 10 and existing collections retain their library scope. See the [collection verification report](stages/collections.md).

The final checks passed 65 Rust tests, 30 Vitest tests, 98 Edge scenarios and seven packaging tests. Browser checks used a separate copy of the packaged frontend after a preview rebuild coincided with a PDF failure. Biome, type checking, rustfmt, Clippy, Vite, version and documentation checks passed.

Windows x64 setup, portable ZIP and the signed ARM64 APK passed the local package verifier. The signer matches beta.7. No tag, push or publication was performed.

## 2026-12-22 · Library overview and private distribution · 0.1.0-beta.7

Branched `codex/release-0.1.0-beta.7` from 5c5296e. Commit 9ece52a added library counts and in-place renaming. Commit f6d7f9b moved management into the overview and kept book links and browsing separate. Build 15 at 7cee52188095 includes the on-demand downloads and hierarchical folders developed in beta.5 and beta.6. Schema 10 is unchanged from beta.6.

Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, pnpm audit, the dependency inventory, 30 Vitest tests, 92 Edge cases, 64 Rust tests and seven packaging tests passed. See the [overview report](stages/library-overview.md) for user workflows, verification and outstanding device testing.

The Windows x64 installer and portable ZIP, signed Android ARM64 APK, notices and checksums passed local verification. The signer matches beta.4. The validated AAB stays local. Vite chunk-size and Gradle and Java deprecation warnings remain. Physical tablet testing is pending.

## 2026-12-22 · Library folder navigation · 0.1.0-beta.6 (local)

Branched `codex/library-folders` from ac4e911. Schema 10 adds device-local directory listings for empty subfolders. The library now combines those paths with book references, distinguishes sources with equal labels and offers a path, parent navigation and four independent layout icons. Mobile source buttons use separate rows. Back up the profile before upgrading. Build 14 targets d3ad55e48ac2.

Biome, vue-tsc, Vite, rustfmt, locked Clippy, 30 Vitest tests, 90 Edge cases, 63 Rust tests and seven packaging tests passed. See the [folder navigation report](stages/library-folders.md) for scope, migration and limitations.

The rebuilt Windows setup, portable ZIP and signed ARM64 APK passed revision, package and checksum verification. The local Android bundle passed validation. The desktop and Android binaries include matching frontend assets. The release certificate matches beta.5. No uploads or publication were performed.

## 2026-12-22 · On-demand network books · 0.1.0-beta.5 (local)

Branched `codex/network-on-demand` from 100f91c. Commit 22e69c3 changed network scans to listing-only indexing, added verified downloads on first open and enabled optional cleanup on a local Finished action. The setting is per library and off by default. Schema 9 preserves existing managed imports. Back up the profile before upgrading. Build 13 at b631629dbadb distinguishes this catalog change from beta.4.

Biome, vue-tsc, Vite, rustfmt, locked Clippy, 27 Vitest tests, 88 Edge tests, 62 Rust tests and seven packaging tests passed. See the [network cache report](stages/network-cache.md) for test coverage, migration details and remaining device checks.

The local Windows x64 setup, portable ZIP and signed ARM64 APK passed distribution verification. The signing certificate matches beta.4. The Android bundle was validated locally. Vite chunk-size, Gradle API and Java source-level warnings remain. No upload or publication was performed for this change.

## 2026-12-21 · Signed Android distribution and diagnostic logs · 0.1.0-beta.4

Branched `codex/release-0.1.0-beta.4` from e621663. The beta.3 unsigned APK matched the published build inventory but failed Android signature verification. In 63c7dda the normal app gained chronological .log exports, selection of all filtered events and sanitized update errors. Build 12 at 1fb287573746 uses one release APK signed on the local Windows host. The private key and DPAPI-protected password stay outside the checkout. Only a public certificate digest enters Git. The previous debug signer fails the new certificate check. See [signing and recovery](RELEASING.md#android-signing-and-recovery) for backup and migration precautions.

Biome, vue-tsc, Vite, rustfmt, locked Clippy, pnpm audit, actionlint, documentation checks, 27 Vitest tests, 86 Edge tests, 61 Rust tests including the explicit integration cases and seven packaging tests passed. Phone and desktop browser tests covered filtered selection and both export requests. Rust tests verified chronological UTC output and rejection of unapproved event text. Physical ARM64 installation, Android document picker behavior and offline key recovery remain untested.

The Windows x64 setup, portable ZIP and signed ARM64 APK passed the distribution verifier. The Android build used a clean Gradle staging area and the existing neutral Cargo cache and target. The AAB passed bundletool validation and remains local. The 27,290,048-byte APK has one v3 signer, version code 12, minimum API 30 and SHA-256 `6d15490137f4e8ba3f6cd5d0fae4bc6d86869ce47be04b2843f4c3933a91c84e`. No debug APK was built. The package check confirmed the embedded frontend and diagnostic code. Gradle legacy API and Java 8 source-level warnings remain.

## 2026-12-21 · Manual update checks · 0.1.0-beta.3 (local)

Created `codex/check-for-updates` from 8adc826. Application commit 05efebec86f5 adds [manual GitHub checks](../README.md#check-for-updates) in General and About. The native worker selects the platform package, revalidates the release before transfer, checks its byte count and SHA-256, then presents a save picker. The user controls installation. No credentials enter preferences, exports or backups.

Biome, vue-tsc, Vite, rustfmt, locked Clippy, 60 Rust tests including the ignored cases, 27 Vitest tests and 86 Edge tests passed. Four update UI cases passed again after adjusting the panel width. Tests cover pre-release ordering, drafts, incompatible files, cancellation, invalid redirects, truncated content and incorrect digests. A local HTTPS server exercised authenticated release lookup and a successful synthetic transfer.

Both the portable Windows ZIP and Android ARM64 debug APK passed package and revision checks for 05efebec86f5. An isolated Windows WebView2 session showed the German access message for an anonymous GitHub check. The public API returned HTTP 404. A live authenticated transfer and physical Android testing remain outstanding. No release was published.

## 2026-12-21 · Quick resume · 0.1.0-beta.3 (local)

Created `codex/resume-reading-button` from 57eab41. Application commit c17a2464e69f shares a single resume target between the floating action and the Home banner. The query checks all libraries for an available reading or rereading position, including titles outside the four most recently opened books. A file-specific link restores the original anchor after a format preference change. The ring displays the latest reading percentage. No extra reading history is stored.

Biome, vue-tsc, Vite, rustfmt, locked Clippy, 57 Rust tests including the ignored cases, 27 Vitest tests and 82 Edge tests passed. The new tests cover repeated reopening from the same route, saved position restoration, mobile tab clearance, empty and completed states, latest versus furthest progress, missing files and changed format preferences.

The local portable Windows ZIP and Android ARM64 debug APK passed package and revision checks for c17a2464e69f. In an isolated Windows WebView2 profile the German action opened a synthetic TXT, reflected 32% progress after a page turn and reopened page 2 after reload. At phone width the text repaginated and the button stayed above the bottom tabs. The mobile UI was exercised in browser and WebView2 viewports. No physical Android run was performed for this change.

## 2026-12-21 · Collapsible navigation · 0.1.0-beta.3 (local)

Created `codex/collapsible-navigation` from e939d2b. In 2d21df3924b1 desktop and tablet users can switch between labeled destinations and icons. Each size remembers its own choice locally. The phone drawer opens from the header or More, leaving the bottom shortcuts in place. The same component renders the destinations in all three layouts. No catalog, sync document or backup schema changed.

Biome, vue-tsc, Vite, 27 Vitest tests and 80 Edge browser tests passed. The new sidebar cases cover resizing, reload, keyboard focus, active links, dismissal, route changes and 150% text. A visual check on a 320-pixel viewport led to tighter horizontal spacing in the drawer to keep German labels legible.

The final production assets passed the 18 focused launch and sidebar checks. The local portable ZIP and ARM64 debug APK passed integrity and revision checks for 2d21df3924b1. In a separate WebView2 profile the German sidebar remained collapsed on reload, linked to Favorites and expanded again. At phone width the drawer opened, navigated to Collections and closed. This change uses beta.3 build 11 with test packages in a separate navigation folder. Physical Android testing remains open.

## 2026-12-21 · Network library folders · 0.1.0-beta.3 (local)

Branched `codex/network-library-folders` from da554d1. Application commit 1ce8e830926e adds the [read-only directory provider](decisions/0009-network-folders.md), translated browsing and source management, incremental import, managed offline files, platform credential protection and schema 8. The [setup guide](NETWORK_FOLDERS.md) covers Nextcloud, HTTPS WebDAV, passive FTP and SMB. The provider interface leaves room for OAuth-backed directories. No new cloud service is contacted automatically.

The [verification record](stages/network-folders.md) covers 56 Rust tests, 27 Vitest tests, 76 browser checks, six packaging tests, an isolated portable WebView2 launch and an Android emulator upgrade from beta.2. Both platforms imported and read a synthetic FTP book offline. The portable ZIP and ARM64 debug APK are local test builds. Independent server, physical device, third-party SMB provider and API 37 LAN permission checks remain open.

## 2026-12-21 · Stage 10 · 0.1.0-beta.2

Created codex/release-0.1.0-beta.2 from c65b8b5 after reviewing all nine previous stages. Chose a prerelease while physical hardware, service interoperability, accessibility, rights review and production signing remain open. Centralized SemVer and Android code 10, prepared per-user NSIS and portable builds, added Android package validation, local notices, CycloneDX output, checksum generation and a pinned, read-only tag workflow. Fixed PowerShell argument forwarding and verification of optimized Windows revision strings. Used a neutral project-local Cargo directory for the final packages.

The [release report](stages/10-release-report.md) records 27 Vitest, 72 Edge, 50 Rust and six packaging tests, NSIS upgrades and uninstalls, the portable WebView2 launch, an x86_64 emulator upgrade, ARM64 package checks and the exact local file hashes. The [release guide](RELEASING.md) covers reproducible version changes, clean builds and manual signing. No production signing, push, publication or store submission. Stopped after stage 10.

## 2026-12-21 · Stage 9 · 0.1.0-beta.1

Created codex/beta-diagnostics-qa after reviewing the project through 388f601. Implemented the [local developer dashboard](decisions/0008-diagnostics.md), optional error events, bounded event history, exact support ZIP preview and safer reader maintenance in bc46c0c1ca95. Schema 7 tracks generated cover bytes and separates connection probes from transfers. The 3,000-cover workload fell from 9.72 s to 0.25 s in the paired run. Five unchanged queue refreshes dropped from 30,030 row changes to zero. A narrow-screen review led to a native section selector.

Passed 50 Rust, 27 Vitest and 72 Edge tests. Built the Windows x64 executable and Android ARM64 debug APK. Verified the Windows dashboard and restored monitoring to off. Exercised upgrade, database maintenance, support export, a memory trim request, EPUB reload and restart on an intermediate x86_64 Android emulator build. Checked the final ARM64 APK signature, revision and ABI. The [stage report](stages/09-beta.md) distinguishes package checks from runtime coverage. The [dependency and security review](security_best_practices_report.md) and [manual checklist](ACCEPTANCE.md) record remaining work. No push, tags or publication. Stopped after stage 9.

## 2026-12-21 · Stage 8 · 0.1.0-alpha.8

Reviewed the project through stage 7 at e309053 and created codex/catalogs-and-recovery. Implemented same-origin OPDS feeds and direct downloads, [versioned backup and recovery](BACKUP_FORMAT.md), storage controls and project links. Schema 6 stores endpoints, policy, on-device copies and pending preferences. Reviewed [security boundaries](decisions/0007-catalogs-recovery.md), documented [extension interfaces](EXTENSIONS.md) and verified the origin against package configuration.

On the upgraded API 36 emulator, created a 22-record backup, restored appearance, checked the recovery point, exported through Android's document picker and verified the file again. Fixed an ambiguous version label, clarified plaintext recovery storage, bounded merge lookup work and tightened cancellation and preview cleanup. All 42 Rust tests including the explicit HTTPS case, 24 Vitest and 62 browser tests passed. Built Windows x64 and Android ARM64 from c1525855216f. Verified the Windows UI, database consistency, APK contents and signature. See [the stage 8 report](stages/08-catalogs-recovery.md) for remaining server and device checks. No push or publication.

## 2026-12-21 · Stage 7 · 0.1.0-alpha.7

Branched codex/webdav-sync from 4f51ba1. Implemented scoped WebDAV and Nextcloud accounts with OS-protected credentials, 14 category switches, foreground and Android job scheduling, offline retry, conditional replacement, per-record conflict review, explicit edition matching and optional encrypted snapshots. Schema 5 adds local account state, a digest queue, limited diagnostics and session projections. See [protocol v1](SYNC_PROTOCOL.md) and [ADR 0006](decisions/0006-sync.md).

The loopback fixture revealed a certificate error mapping issue and WebDAV method restriction. The Android emulator revealed a race during account refresh. Fixed these and repeated the checks. All 33 Rust tests including the explicit TLS run, 24 Vitest and 56 browser cases passed. Built Windows x64 and Android ARM64 from 57a57ac6e7e8, verified the Windows UI and APK signature and exercised Android scheduling on API 36 x86_64. The [stage report](stages/07-synchronization.md) records package hashes and remaining live-server and physical-device tests. No push or publication.

## 2026-12-21 · Stage 6 · 0.1.0-alpha.6

Branched codex/reading-data from 621bd1b. Migrated existing SQLite positions, tracked the latest and furthest points separately, added reading status and explicit reset, bookmarks, searchable notes and passage highlights. Added session checkpointing, interruption recovery, activity summaries, daily goals, calendar views, filtered exports, confirmed history deletion and consistency diagnostics. The [data decision](decisions/0005-reading-data.md) covers replay, privacy and future conflict handling.

Fixed whole-paragraph selection and the test bridge's serialization of reactive objects. All 21 Rust, 22 Vitest and 54 Playwright tests passed. The API 36 emulator preserved prior positions, exported a bookmark and recovered an interrupted session. Windows UI Automation verified the German dashboard and database check. Verified the ARM64 package and debug signature. The [stage report](stages/06-reading-data.md) records implementation revision f1ea34e016cd, checksums and remaining hardware checks. No push or publication.

## 2026-12-21 · Stage 5 · 0.1.0-alpha.5

Created codex/reading-profiles from the clean stage 4 branch at 3b56c67. Added layered reading preferences, private font import, widget placement, control mappings, reader-local lighting, fullscreen, screen awake, native offline narration and RSVP. The two playback modes reuse the reader's content offsets. The windows crate was already locked. Added its direct feature flags and MIT notice. Android gained a TTS service query without additional permissions.

Verification found a Windows thread-affinity constraint and a phone restoration regression. Kept the display request on the UI thread, corrected column spacing and retained exact passage offsets. All 18 Rust, 16 Vitest and 44 Playwright cases passed. The native Windows test generated waveform audio. The API 36 emulator exercised hardware volume navigation, rotation, screen awake, battery and RSVP with a synthetic EPUB. It had no offline voice. See [the stage 5 report](stages/05-reading-profiles.md) for build revision 20d8b2531ae4, hashes and outstanding hardware checks. No push or publication.

## 2026-12-21 · Stage 4 · 0.1.0-alpha.4

Created codex/reader-engine from stage 3 at 9163240. Tested engine candidates in Windows WebView2 and Android System WebView before integration. The Kindle probe exposed a dual-book parsing problem and a missing EXTH failure. The reader selects KF8 at a verified boundary and rejects unsupported legacy headers. Added the adapter contract, native snapshot and archive checks, reflow and fixed reading modes, in-book search, session diagnostics and local position restoration. Home now links to saved progress.

Fixed transferred buffer reuse in the browser fixture and restored keyboard focus after closing reader panels. All 17 Rust, 10 Vitest and 32 Playwright cases passed. The Android emulator opened nine synthetic files across seven formats through SAF and retained access and reading position after restart. Built both debug artifacts at 1f8d53205203. Verified Windows startup and diagnostics, ARM64 package contents and debug signature. Physical device verification remains open. See [the stage 4 report](stages/04-reader.md) for hashes, supported subsets and remaining limits. No push or publication.

## 2026-12-21 · Stage 3 · 0.1.0-alpha.3

Branched feature/local-libraries from 371c64c after reviewing stage 2. Added SQLite catalog and reading-data migrations, Windows and Android file access, incremental scans, fingerprint matching, local metadata, thumbnails and responsive library management. Original books stay untouched.

Verification caught nested JSON encoding in grouped file summaries and a bad Palm test fixture. Corrected both and added upgrade and edition tests. Screenshot review improved the phone toolbar. The final suite passed 12 Rust, 8 Vitest and 16 Playwright checks. Built both debug artifacts at 9c2b913117f0 and verified the Windows application and Android package. No Android device was available. See [the stage 3 report](stages/03-libraries.md) for hashes, format limits and pending device checks. No push or publication.

## 2026-12-21 · Stage 2 · 0.1.0-alpha.2

Reviewed the clean stage 1 workspace at eb2bc60. Created feature/adaptive-interface. The new brief assigned stage 2 to navigation, settings, diagnostics and branding. Updated the proposed roadmap accordingly.

Implemented responsive navigation, home empty states, fourteen settings categories, localized appearance and accessibility controls, a versioned preferences migration and read-only native diagnostics. Preserved the original logo. Added two pinned libraries and refreshed licenses and the dependency inventory. Visual review prompted a smaller set of phone tabs and an icon-only layout for enlarged text.

Built Windows and Android debug artifacts from 5ba478f63f58. Verified native Windows diagnostics and inspected the Android package and signature. All 26 automated tests passed. No Android device was available. See [the stage 2 report](stages/02-interface.md) for hashes, checks and limitations. No push or release.

## 2026-12-21 · Stage 1 · 0.1.0-alpha.1

Inspected main at ff6ce15, its GitHub origin, one-line README and the untracked design asset. No application, package manager, toolchain pin or previous instructions existed. Created feature/project-bootstrap and preserved the original logo byte for byte.

Built the Tauri shell, localized preferences and first SQLite migration. Verified the Gradle wrapper against published checksums. Resolved SQLite integer mapping and Playwright ESM import errors during compilation and tests. Adjusted dark-mode contrast after visual review. Reviewed the resolved dependency graph and upgraded Jackson in the Android app.

See [the stage report](stages/01-bootstrap.md) for commands, evidence, limitations and the next proposed work. No push or publication.
