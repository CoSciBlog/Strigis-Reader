# Changelog

## 0.1.0-beta.50 (prerelease)

- Keep bookmarked words and passages highlighted in the book and notebook across page turns, layout changes and reopening. Change the bookmark color in the notebook.
- Keep position-only bookmarks and separate highlights independent. Show saved passages on older WebViews without the CSS Custom Highlight API.

## 0.1.0-beta.49 (prerelease)

- Tap the top-right corner of a book to save your position, including when menus are hidden. Tap the filled bookmark to open the notebook.
- Select a word or passage to highlight it in one of four colors or bookmark the start of the selection. Select the same passage again to change its highlight color.
- Exclude surrounding whitespace from selected text while retaining paragraph breaks and character offsets.

## 0.1.0-beta.48 (prerelease)

- Adjust **Image size in chapter headings** from 50% to 200% in **Reading settings → Layout**. The default is 100%. The slider also works when book CSS is ignored.
- Show EPUB chapter ornaments at the percentage width specified by the book, within the reading area's limits. Small symbols in the body text keep their usual size.
- Install verified Android ARM64 updates from the app. Android asks for permission to install from Strigis Reader when needed and confirms the update. Saving the APK separately remains available.

## 0.1.0-beta.47 (prerelease)

- Tap the checkbox itself or drag a slider by its thumb in app and reading settings. Tapping the label or track leaves the value unchanged.
- On Android, optionally show the status and navigation bars with the reader menus in fullscreen. Enable this in Reading settings → Screen.
- Keep the footer progress bar and optional chapter markers at the bottom of the page while the reading menus are hidden.

## 0.1.0-beta.46 (private prerelease)

- Enable **Pause after page turns** in paged **In text** speed reading to keep the first word on each new page highlighted for two extra word intervals.

## 0.1.0-beta.45 (private prerelease)

- Read EPUBs with the book's text alignment, indentation, spacing and emphasis. Turn on **Ignore book CSS** in Reading settings → Layout to use your own style for a book. Semantic emphasis and text positions are preserved.

## 0.1.0-beta.44 (private prerelease)

- Sync reading data with indexed network books before downloading them. Book information shows saved bookmarks, highlights and notes. Unmatched books show their file name and a reading data preview in Sync.
- Update all devices before syncing. The optional file index includes file names, sizes and folder hashes. Versions through beta.43 reject snapshots containing the index.

## 0.1.0-beta.43 (private prerelease)

- Open the three-dot menu on a book in Recently opened, Recently added or Favorites on Home. View book information, download online books, mark a title read or unread, add it to a collection or change its favorite status.

## 0.1.0-beta.42 (private prerelease)

- Set **Keep offline** for each network source in **Edit library**. Existing selections remain active. Use the three-dot menu on individual subfolders to keep those branches offline.
- See folder and book counts beside the page size. Enter a page number on the row below.

## 0.1.0-beta.41 (private prerelease)

- Create a folder on Nextcloud or HTTPS WebDAV while choosing a sync path or a network backup destination.
- Start the app in fullscreen on this device. Choose whether books follow that setting or open with fullscreen on or off. Android hides the system status and navigation bars and lets you reveal them temporarily with an edge swipe.

## 0.1.0-beta.40 (private prerelease)

- Keep EPUB chapter icons and small text symbols on the same line as the text. Small standalone logos stay compact even with image fitting enabled. The reader also opens covers that wrap a single local raster image in SVG.
- Set **Open in folder view by default** for individual libraries. Existing libraries keep their flat view. This upgrades the local database to schema 17. Back up the closed profile before upgrading because beta.39 and earlier cannot read it.
- Keep the library and collection menus available during scans. You can edit libraries, organize books and queue additional scans while the current scan continues.
- Hold supported buttons, icons and settings labels to see a short hint in English or German. Keyboard users can pause on a control after pressing Tab and dismiss the hint with Escape.
- Cycle through grid, cover gallery, compact list and detailed list with one button. The Folders toggle stays separate.
- Android Back now goes up one visible folder at a time in the library. At the library root it resumes normal navigation.
- Prepare five GitHub attachments for signed releases. The download checksum list covers the three app packages and the notices archive. All eight local files remain available for verification.

## 0.1.0-beta.39 (private prerelease)

- Hide the reading progress bar and chapter markers while reading settings or menu customization are open. Restore the selected display on close without shifting the page.

## 0.1.0-beta.38 (private prerelease)

- Start speed reading from the top bar. Reorder reader commands and move them between the toolbar and sidebar in Customize menu.
- Restore Android volume controls after returning to the reader. Keep the system in control during touch exploration without disabling page turns for unrelated accessibility services.

## 0.1.0-beta.37 (private prerelease)

- Run validation and packaging locally. Reuse one verified frontend build across all packages and the same ARM64 library for APK and bundle. Remove the GitHub Actions workflow.

## 0.1.0-beta.36 (private prerelease)

- Pin the progress bar to any screen edge, keep it at the footer or turn it off. Choose book progress with optional chapter markers or current chapter progress for reflowable books.
- Speed up regression checks with bounded browser and Rust workers, per-suite timing and a serial fallback. Run quick validation steps before Android compilation and cancel superseded branch checks.

## 0.1.0-beta.35 (private prerelease)

- Give long book titles the space between the edge widgets. Configure a separate overlay in Reading settings → Widgets → Overlay. It starts with battery, time and section position in the top right and stays off until enabled. Existing overlay choices carry over.

- Keep the page in place when toggling reader bars or opening reading settings.
- Map Android volume buttons to page turns, text size, fixed-page zoom or scrolling. In speed reading, enabled volume buttons adjust words per minute.

## 0.1.0-beta.34 (private prerelease)

- Jump to any library page, use numbered buttons or move directly to the first or last page. Choose 12, 24, 48 or 96 items per page.

- Treat a library’s only folder as its root. Going up now stops at the books and subfolders, and the library heading menu keeps the actions for the entire folder.

- Fix missed page turns on wide screens, when swiping fitted pages, during slow page loads and when tapping separate spots in quick succession. Small wheel movements now accumulate.

- Open the bell to check queued work, cancel scans, manage downloads and review recent errors and results without losing space above the library.

## 0.1.0-beta.33 (private prerelease)

- Speed up initial imports, refreshes and rescans of large local and network libraries. Reuse cover lookups within each network folder.

## 0.1.0-beta.32 (private prerelease)

- Explore a calendar heatmap, monthly and annual comparisons, a personal year in books, longest streaks and reading patterns by hour and weekday.
- Compare time and pace by title, genre, author, publisher, language or device. Estimate finish dates and time for unread books.
- Set dated reading challenges, follow milestones, enable badges and choose from three statistics image designs.

## 0.1.0-beta.31 (private prerelease)

- Connect OneDrive, Google Drive and Dropbox in Cloud settings or directly in a library. Browse folders, scan supported files and use existing offline cache controls.
- Choose a folder through the operating system or configure a provider OAuth client. Direct Google Drive sign-in is available on Windows. Android uses a compatible document provider for Google Drive.

## 0.1.0-beta.30 (private prerelease)

- Queue, pause and resume network book downloads. See network status, transfer rates and estimated time remaining. Choose simultaneous files, retry count and Wi-Fi requirements.
- Keep network folders offline, fetch newly indexed books, preload the next two or three series volumes and schedule folder scans while the app is active.
- Set per-library cache limits, a free-space reserve and automatic expiry by last use. Folder pins protect cached books.
- Build, search and clear local OPDS metadata indexes. Back up your closed profile before upgrading to database schema 16.

## 0.1.0-beta.29 (private prerelease)

- Choose **Rescan all libraries** from the three-dot menu beside **New library** to search for new files and reload covers in one cancellable pass.

## 0.1.0-beta.28 (private prerelease)

- Fit EPUB illustrations and covers to the reading area while preserving their aspect ratio. A separate setting opens EPUB images and CBZ pages in a zoomable dialog on click, tap or keyboard activation. Both options are off by default in **Reading settings → Layout**.

## 0.1.0-beta.27 (private prerelease)

- Adjust reading settings in a wider desktop sidebar. On larger windows all tabs stay visible at once, and changing tabs leaves the page layout intact.
- Choose any of six positions in **Reading settings → Widgets** and check the values to show there. A value can appear in more than one zone. Existing placements and styles carry over.
- Open books with the header and footer hidden using **Hide header and footer when reading** in **Controls and gestures**. Click or tap the center zone to toggle both bars. Disabling the option restores the previous center action.

## 0.1.0-beta.26 (private prerelease)

- Read the complete project credits offline in **Settings → About and licenses**. The credits describe who contributed to the reader, where its artwork came from and which projects power each feature.
- Update the quick start, library source comparison, statistics image export and upgrade instructions.
- Identify the existing MIT license in the license file and package metadata. The license terms, database schema 15 and selective backup format v1 are unchanged from beta.25.

## 0.1.0-beta.25 (private prerelease)

- Remove the duplicate About shortcut from the sidebar and phone drawer. About and licenses remains in Settings.
- Link one or more OPDS catalogs to new or existing libraries. Browse a linked catalog on demand and download books straight into that library. Unlinking keeps downloaded books.
- Store catalog links locally in schema 15. Back up the closed profile before upgrading. Beta.24 cannot open the upgraded profile.

## 0.1.0-beta.24 (private prerelease)

- Move Cloud and Synchronization into Settings. Combine appearance with accessibility and advanced settings with developer options. Remove the Privacy tab and hide Continue reading inside Settings.
- Save and restore backups in a chosen Nextcloud or HTTPS WebDAV folder without enabling sync.
- Raise generated cover and reader section limits to 2,048 MiB and 24 sections. Schema 14 preserves current settings.
- Record local daily usage and error logs in developer mode. Browse dates in Settings and optionally remove older files after a chosen number of days.

## 0.1.0-beta.23 (private prerelease)

- Download a network book from its menu or details without starting a reading session. Download indexed folders and subfolders after reviewing the file count and known size. Queue a download during a scan, cancel it or retry remaining files.

## 0.1.0-beta.22 (private prerelease)

- Add local and network libraries while another library is scanning or refreshing. Saved libraries appear immediately. Their first scans run in order after the active job, even when you change pages.
- Scan network trees without the previous 50,000-entry total cutoff. Individual network folders now allow up to 50,000 entries. WebDAV, Nextcloud and FTP listings allow up to 32 MiB each.
- Oversized network subfolders no longer prevent scanning their siblings. Incomplete listings preserve the prior directory snapshot. Local scans support longer relative folder paths.

After upgrading, run **Rescan** on any library that previously stopped early. The queue lives for the current app session. Device permissions, server limits and the 256 MiB network file limit still apply.

## 0.1.0-beta.21 (private prerelease)

- Open Statistics and choose **Share statistics as an image** to preview a JPG for all libraries, a selected library or one book. Pick all time, the displayed year or a month selected in the chart.
- In book information, expand **Book statistics** for a card with the available cover, title, author, format, current progress and reading activity. A missing cover uses the Strigis initial.
- Choose **Save JPG** or **Share**. The system chooser receives only the image. Select 720 × 900, 1080 × 1350 (default) or 2160 × 2700 pixels in Settings → General.

## 0.1.0-beta.20 (private prerelease)

- Home loads less JavaScript. Reader, settings panels and other secondary screens load on demand.
- Continue reading requests just the selected book. The full shelf loads when you return to it.
- Local cover previews share pending requests and prioritize nearby cards. Remote previews still require a visible card.
- Ignore outdated shelf responses and prevent overlapping scan status requests.

## 0.1.0-beta.19 (private prerelease)

- Swipe through reading totals and pace on Home. Compare months in Statistics, open the books you spent the most time reading and expand Book statistics in any book's information panel.
- See reading days, average time per reading day, seconds per fixed-layout page and pages per hour in local statistics and exports.

## 0.1.0-beta.18 (private prerelease)

- Create separate libraries from the direct subfolders of a local or network folder. Preview the names, omit individual folders or prefix each name with its parent.
- Browse recent books in cover rows on Home. On phones, swipe across a row to see more books.
- See more books at once with a narrower sidebar, smaller desktop controls and denser grids and lists. Book details group secondary actions below the cover and reading button.
- Adjust reading settings from the bottom of the screen on portrait phones while keeping part of the current page visible. The new interface spacing leaves reading preferences unchanged.

## 0.1.0-beta.17 (private prerelease)

- Home opens directly on the shelves. Recently opened and Recently added show cover thumbnails, including online previews when available. The banner, Quick jump button and Ctrl+K shortcut have been removed.
- Libraries and Collections now share an overview, editing controls and an icon-only back arrow. Use a collection’s three-dot menu to edit it, add books or delete it. Both sections are directly accessible from the phone navigation bar.
- Show the first matching book’s cover on library folders in all four layouts, including on-demand previews of online books.
- Choose **Rescan** in a library’s three-dot menu to find new files, rebuild embedded covers and refresh cached previews of online books. The scan preserves custom covers and reports how many covers it reloaded.
- Expand Libraries in the sidebar or phone menu to open a library directly and see its book count. The Libraries heading still opens management.

## 0.1.0-beta.16 (private prerelease)

- Default to title order when opening a shelf. Folders stay above books, with numbered names in natural order. Newest first, author and series remain available.

## 0.1.0-beta.15 (private prerelease)

- Organize reading settings in a single tab bar with keyboard navigation and a dedicated My profiles tab. Keep the active tab when the selected scope supports it.
- Pause the speed reader's word display for local illustrations, tables and preformatted passages. Resume with Play or choose a viewing interval of 10, 20 or 30 seconds.
- Choose **In text** in Speed reading to follow a moving word highlight on the book page. The player remembers the choice per book, keeps the existing word display available and uses the reader's highlight color.

## 0.1.0-beta.14 (private prerelease)

- Navigate directly to pages, settings, libraries and collections with **Quick jump** or Ctrl+K. Search ignores case and diacritics.
- Refresh the visual hierarchy, typography, spacing and interaction states across the app. Preserve the owl, landscape, reading preferences and custom accent.
- Continue the latest book from Home with a visible progress meter. Jump directly from each shelf heading to its destination.
- Show reading progress and finished titles in all four library layouts. Keep active filters visible and individually removable. Use two toolbar rows on typical phone widths.

## 0.1.0-beta.13 (private prerelease)

- Choose a sync path with the folder browser. Sync selected data across all libraries on app and reading events. Schema 13 pauses previous accounts for review. Keep manual sync, network controls and individual category choices.

- Show book file sizes in localized decimal megabytes under **Preferred file**.
- Open the preferred file on book selection. Use the three-dot menu in all four book layouts to see book information, mark a title as read or unread, add it to a collection or toggle its favorite status.
- Use the three-dot menu on a folder to open it or add its indexed books and subfolders’ books to a flat collection. Existing members are skipped.
- Apply the four book layouts to folders as well. Show a representative cover in the gallery and detailed list when available.
- Keep **Refresh library** exclusively in the three-dot menu in the Libraries overview.
- Open the contents of a single local or network folder directly when switching a library to folder view. Libraries with multiple folder sources still offer a choice.
- Remove **Select page** from libraries. Individual checkboxes, batch actions and **Deselect all** remain available.

## 0.1.0-beta.12 (private prerelease)

- Show cover previews for visible network books before first open. Use companion images, Nextcloud previews and partial EPUB or CBZ reads. Keep the offline book download on demand.

## 0.1.0-beta.11 (private prerelease)

- Complete bare Nextcloud and WebDAV hosts with HTTPS in Cloud, library network folders and new synchronization accounts. Keep the port, installation path and credentials when completing the address.
- Check folder access before saving a connection. Explain why an explicit HTTP address cannot be used.

## 0.1.0-beta.10 (private prerelease)

- Refresh configured libraries in the background at launch. Disable this per library for manual updates from the three-dot menu. Cancellation stops the queue and completed entries remain available.
- Save Nextcloud, WebDAV, FTP and SMB connections under Cloud and reuse them across libraries. Authenticated DAV connections can also initialize a separate synchronization account.
- Back up your profile before starting this build. Schema 12 preserves existing network sources and enables startup refresh by default. Earlier builds cannot open an upgraded profile.
- Choose a local or network folder when creating a library. Indexing begins after confirmation.
- Use the three-dot menu on each library to edit its name and settings, manage sources, refresh or confirm removal.

## 0.1.0-beta.9 (private prerelease)

- Show a reading progress bar in book details with the latest saved percentage and a separate furthest position after backtracking.
- Keep the Strigis logo visible as a Home link above the expand button in the collapsed sidebar.
- Include the collection overview, expandable shortcuts and book picker from the local beta.8 build.

## 0.1.0-beta.8 (local)

- Open Collections for the full list and expand the sidebar to jump to a collection. Create, rename or delete collections from the overview. A library starts without any collections.
- Right-click a library book, press Shift+F10 or open the book's details to add it to a collection. In a collection, choose **Add books** to search and select several titles at once.
- Collections show only their members. They have no folder tree or folder filter. Removing a book from a collection leaves its library entry and reading history intact.
- Existing collections retain their library, memberships and sync scope. Schema 10 is unchanged from beta.7.

## 0.1.0-beta.7 (private prerelease)

- Open Libraries to manage named shelves and see their book counts. Rename without changing the library identity. Confirm removal before deleting catalog data.
- Move file, folder, network and configuration actions to the overview. Keep book links, reading, filters and folder navigation inside a library.
- Include beta.5 and beta.6 in the first distribution since beta.4. Back up older profiles before upgrading to schema 10.

## 0.1.0-beta.6 (local)

- Browse local and network folders by source, navigate subfolders and jump back along the folder path. Browse offline without fetching book contents.
- Switch between grid, cover gallery, compact list and detailed list with labeled icon buttons in any folder.
- Schema 10 stores directory listings, including empty folders, on this device. Back up the profile before upgrading.

## 0.1.0-beta.5 (local)

- Index network folder listings without fetching book contents. Download and validate a book at first open, cache it for offline use and show its availability in the library.
- Add an optional per-library setting to remove cached network copies when a book is marked Finished. Preserve progress, annotations, managed imports and server originals.
- Upgrade catalogs to schema 9. Back up the profile before upgrading. Earlier builds cannot read schema 9.

## 0.1.0-beta.4 (private prerelease)

- Sign the ARM64 release APK with a persistent, pinned Android certificate. Keep debug and unsigned inputs out of the installation downloads.
- Export selected diagnostic events to a chronological UTF-8 log file in the normal app. Select all filtered entries across pages and record sanitized update failures when monitoring is enabled.
- Switching from an installed debug build requires a verified backup before removing it. The app ID and database schema remain unchanged.

## 0.1.0-beta.3 (private prerelease)

- Added manual GitHub update checks under General and About, optional pre-releases and private access, and cancellable platform downloads verified against the release asset size and SHA-256.
- Added a floating book button with a progress ring. It resumes the most recently read available book in progress across all libraries, including when its preferred format has changed.
- Added a collapsible sidebar with independent desktop and tablet preferences. On phones the menu button and More open a side drawer that closes after navigation.
- Added [network folder selection](docs/NETWORK_FOLDERS.md) for Nextcloud, HTTPS WebDAV, passive FTP with explicit cleartext consent, Windows SMB and Android SMB document providers.
- Added incremental refresh, cancellable transfers and offline copies. Disconnecting preserves imported books and reading progress.
- Upgraded the catalog to schema 8. Connections are protected on this device and excluded from backup v1 and sync. Older app versions cannot open upgraded catalogs.
- Added German and English controls and a native directory provider interface for future cloud integrations.

## 0.1.0-beta.2 (private prerelease)

- Added a per-user Windows x64 NSIS installer and separate portable ZIP with an adjacent Data folder.
- Prepared an ARM64 Android debug APK and unsigned production APK and AAB for Android 11 or later. No store upload.
- Centralized release versioning and added annotated tag checks, pinned CI, artifact checksums, a CycloneDX inventory, additional offline notices and covered Rust sources.
- Added Windows and Android emulator screenshots, upgrade notes and a [release validation record](docs/stages/10-release-report.md). Catalog schema 7 and backup format v1 are unchanged since beta.1.

## 0.1.0-beta.1 (unreleased)

- Enable developer mode in Advanced to view platform details, timings, reader state, database checks, synchronization health and local events. Monitoring starts off.
- Review the exact contents of a support ZIP, export selected event codes or delete retained logs. No automatic uploads.
- Rebuild a page, save and reopen the reader, refresh the local sync queue or confirm SQLite optimization.
- Schema 7 tracks generated cover bytes and distinguishes connection tests from transfers. Repeated queue refreshes skip unchanged records. Older builds cannot open an upgraded database.
- Added deterministic scale tests, native and browser regressions, a [device checklist](docs/ACCEPTANCE.md) and [beta verification report](docs/stages/09-beta.md). Windows x64 and Android ARM64 test packages use debug settings.

## 0.1.0-alpha.8 (unreleased)

- Browse OPDS 1.x and 2.0 feeds, search, preview covers and download supported formats into local libraries. Catalog credentials use platform protection.
- Select 12 backup categories, export locally or to WebDAV, verify and preview, then merge or replace matching records. Replace saves a recovery point first. See [backup privacy and limits](docs/BACKUP_FORMAT.md).
- Review storage use, adjust cover and reader caches and clean up individual categories. SQLite upgrades to schema 6.
- Updated About with credits, build details and links derived from the verified Git remote. Documented [extension boundaries](docs/EXTENSIONS.md) and [security review](docs/decisions/0007-catalogs-recovery.md).

## 0.1.0-alpha.7 (unreleased)

- Added optional WebDAV and Nextcloud accounts with a connection test, protected credentials, manual and automatic sync, network restrictions and offline retry.
- Added 14 category switches, content-based edition matching and review of conflicting changes. Reading statistics can travel as timing samples without detailed session anchors. Original files and cover images stay local.
- Added versioned conditional writes, optional encrypted profiles, pending counts and a local diagnostic log. SQLite schema 5 requires this build or newer after upgrade. See [protocol and recovery](docs/SYNC_PROTOCOL.md).

## 0.1.0-alpha.6 (unreleased)

- Migrated existing positions to SQLite schema 4. Track the latest and furthest points separately, set a reading status or confirm a reset.
- Added searchable bookmarks and notes, plus four highlight colors and passage annotations on reflowable text. Original files stay unchanged.
- Added offline reading sessions, interruption recovery, activity charts, goals, streaks and per-book and per-library filters. Estimated movement and speed are labeled separately.
- Added filtered JSON and CSV exports, Markdown for marks, confirmed history and statistics deletion and local database checks. See [reading data and privacy](docs/decisions/0005-reading-data.md). Network synchronization remains disabled.

## 0.1.0-alpha.5 (unreleased)

- Added global defaults, format defaults, per-book overrides, four built-in palettes, named profiles, typography preview and private TTF or OTF import.
- Added configurable header, footer and overlay widgets, distraction-free and fullscreen modes, page brightness, dimming, night warmth and an optional screen-awake request.
- Added input mapping and reset, fixed-page pinch zoom, opt-in standard gamepad buttons and Android volume navigation and orientation requests.
- Added offline system speech and timed single or grouped word reading linked to the saved book position. Both modes require reflowable text. See [stage 5 limits](docs/stages/05-reading-profiles.md).

## 0.1.0-alpha.4 (unreleased)

- Added a local reader for reflowable EPUB 2 and 3, UTF-8 TXT, FB2 text, PDF and CBZ. Added limited DRM-free text reading for tested MOBI 6, dual MOBI and AZW3 files.
- Added contents, jumps, searchable text where available, reading percentages, keyboard and touch navigation, paginated and scrolling text, and fixed pages with spreads, manga direction, fit, zoom and pan.
- Saved a file-specific position per book in SQLite. Home shows recent reading progress and can resume an unfinished book.
- Added isolated parsing, restricted native reads, archive and image limits, rendering cancellation, local diagnostics, synthetic fixtures and offline license texts. See [supported subsets and verification](docs/stages/04-reader.md).

## 0.1.0-alpha.3 (unreleased)

- Added independent local libraries, Windows and Android file and folder selection, recursive refresh, cancellation and optional managed copies.
- Added SQLite migrations, content fingerprints, duplicate detection, missing-file tracking, relinking and preferred files for multi-format books.
- Added offline detection of EPUB, PDF, CBZ, MOBI, AZW3, FB2 and TXT, local metadata overrides and bounded cover thumbnails.
- Added searchable grid, gallery, compact, detailed and folder views with sorting, filters, series groups, favorites, collections and batch changes. Home links to recent additions and favorites.
- Added structured scan diagnostics and synthetic tests. Android device verification remains pending. Reading and synchronization remain future work.

## 0.1.0-alpha.2 (unreleased)

- Added responsive home, navigation and settings layouts, original owl icon variations, a launch screen and an offline lake illustration.
- Added automatic or manual English and German language selection, a configurable start page, custom accents, interface density, font scaling, high contrast and reduced motion.
- Migrated stage 1 preferences to a validated versioned document. Added reset confirmation and protection against overwriting newer documents.
- Added local license texts and a diagnostics screen with version, build, source revision, runtime, masked paths and SQLite schema.
- Added tests for navigation, localization, appearance, settings migration, responsive layouts and diagnostics privacy.

The reader, library, catalog and sync areas describe future functionality. This build opens no books.

## 0.1.0-alpha.1 (unreleased)

- Added the Strigis Reader launch window for Windows and the Android API 30+ scaffold.
- Added English and German preferences, light, dark and system themes, and version display.
- Added SQLite migration v1, structured startup events, Windows setup scripts, frontend and native tests, CI and project documentation.
- Aligned Android's transitive Jackson modules to 2.23.1 after advisory review.

Reading files and managing libraries remain on the roadmap.
