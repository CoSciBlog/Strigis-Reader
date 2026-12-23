# Feature matrix

| Area | Current status | Boundary |
| --- | --- | --- |
| Windows 11 | Built and launched | x64, WebView2, native diagnostics and isolated portable profile |
| [App updates](../README.md#check-for-updates) | Manual GitHub checks and cancellable verified downloads | Windows x64 setup or portable, Android ARM64 signed release APK. Private access requires a token for in-app requests. Manual installation |
| Android 11+ | ARM64 packages | API 36 x86_64 emulator exercised. Physical ARM64 validation pending |
| Branding | Implemented | Original logo in About, owl variation, icons and splash assets |
| [Startup and direct reading](stages/performance.md) | Deferred views, single-book resume and bounded cover queues | Full shelf still loaded on return for filtering |
| [Large scans](stages/large-scans.md) | Create libraries during startup and manual scans, then index them in order. No aggregate network entry cutoff | Session queue. Individual listing, memory, path and file safeguards remain |
| Shelf controls | Implemented | Individually removable filter chips and reading indicators in grid, gallery and list views. Positions remain stored when marked unread |
| [Home and quick resume](stages/home-covers.md) | Implemented | Recently opened and recently added titles show local or online covers. Direct reading links, progress, favorites and a scrollable summary of inventory, reading time and pace. The floating button resumes the latest active book using its saved file and position. |
| Navigation | Implemented | The Strigis logo links to Home in both the expanded sidebar and the icon rail. Desktop and tablet layouts remember separate choices. Phones have a dismissible side drawer and bottom shortcuts. Settings list and detail panes |
| Phones, tablets and foldables | Responsive layout | Portrait and landscape browser tests, physical hinge and device testing pending |
| Internationalization | Implemented | Automatic, German and English, fallback, localized dates, numbers and duration plurals |
| [Appearance](stages/compact-interface.md) | Implemented | System, light, dark, accent palette, custom hex color and two densities. Compact pointer controls, touch targets and a phone sheet for reading settings |
| Accessibility | Partial | 85–150% text, motion reduction, high contrast, keyboard, focus and accessible names. Full assistive technology review pending |
| General and advanced | Implemented | Start page, language, confirmed reset and device-local developer switch (off by default) |
| Storage and privacy | Implemented | Database, thumbnails, text, temporary downloads, completed downloads, sync logs and backups. Clear generated covers, temporary downloads or logs separately. Download location choice when roots differ |
| [Settings](stages/settings-and-logs.md) | Implemented | Cloud and synchronization in Settings. Combined appearance and accessibility, advanced and developer options. Generated covers up to 2,048 MiB and up to 24 reader sections. |
| Network folder backup | Implemented | Browse authenticated Nextcloud and HTTPS WebDAV connections without enabling sync. One plain and one encrypted backup per folder. |
| Daily log files | Opt-in | Local date, severity and allowlisted events. Paged viewer, optional calendar-day expiry and manual deletion. |
| Settings persistence | Implemented | WebView document v2, v1 migration, validation, future-version protection. Optional sync and selective backup export |
| Diagnostics | Implemented | Runtime and build facts, masked paths, schema, log level, uptime, local consistency checks and anonymous reading record counts |
| About and licenses | Implemented | Logo, version, runtime, credits, AI disclosure, MIT text, offline notices and fixed repository, documentation and issue links |
| Developer dashboard | Opt-in | Build and platform facts, host resident memory, visible frame sample, reader and native operation timings, task activity, last reader snapshot and safe reload |
| Event log and crash signals | Local | Five levels, 13 subsystems, filter, search, copy, retention and deletion. Save selected events or all matches as JSON or UTF-8 logs. Update errors use fixed codes. Best-effort panic and error codes only. No native dumps or telemetry |
| Support ZIP | Manual | Exact JSON preview, selected events, optional settings and recent events, version and schema summary. Unencrypted. No automatic upload |
| Database and sync tools | Implemented | Read-only integrity and counts, slow query classes, confirmed optimization, provider diagnostics, local queue refresh, test, run and retry. No SQL console |
| SQLite | Schema 10 | Transactional upgrades, separate works, editions, files, references, metadata, reading records, deletion markers, account bindings, queues, feeds, recovery, storage policy, generated cover bytes and probe status |
| [Cloud connections](stages/cloud-connections.md) | Implemented | Device-wide Nextcloud, WebDAV, FTP and SMB connections with optional base folders, checks, rename and guarded removal. Nextcloud and WebDAV accept bare hosts and require HTTPS. New sync accounts can copy authenticated DAV logins. |
| [Network folders](NETWORK_FOLDERS.md) | On-demand reading | Multiple Nextcloud, HTTPS WebDAV, passive MLSD FTP and SMB folders per library. Listing-only refresh, validation on download or first open and offline cache. Optional eviction on marking a book Finished. Prior managed imports are retained. FTP requires explicit cleartext consent. SMB uses Windows credentials or an installed Android document provider. Live server validation pending. |
| [Offline downloads](stages/offline-downloads.md) | Implemented | Book menus and details cache the preferred network file. Folder menus include indexed descendants with confirmation, progress, cancellation and reuse of existing local files. |
| [Online covers](stages/network-covers.md) | Implemented | Visible online titles use companion images, Nextcloud previews or partial EPUB and CBZ reads. The thumbnail cache is separate from offline book copies. |
| [Libraries from subfolders](stages/subfolder-libraries.md) | Implemented | Local folders and network connections. Direct children become independent libraries with an optional parent prefix. Deeper folders stay inside each library. New sibling folders require a new selection. |
| [Library overview](stages/library-editor.md) | Implemented | [Expandable library shortcuts](stages/library-editor.md#sidebar-shortcuts) with book counts, optional local or network folder during creation, three-dot menu for [manual rescans and cover reloads](stages/library-editor.md#manual-rescan) and source actions, combined name and settings editor, confirmed deletion and direct access to book views |
| [Collections](stages/collections.md) | Implemented | Flat collections per library. [Shared back arrows, overview cards and three-dot menus](stages/collections.md#shared-shelf-controls) with libraries. Add books from the overview or open collection, book menus and details, or a folder subtree. Searchable multi-selection and membership removal. |
| Library refresh | Implemented | Once per app launch by default, per-library opt-out and manual refresh only via the three-dot menu in the Libraries overview. Sequential queue with cancellation and per-library error reporting. No continuous monitoring |
| Local library sources | Implemented | Multiple libraries, file and folder selection, recursive refresh, incremental scans, cancellation, optional private copies, missing files and relinking |
| Native file access | Windows and Android | Windows paths and Android SAF. Emulator tree grant survived process restart. More providers and revocation tests pending |
| Discovery | Implemented | Grid, cover gallery, compact list and detailed list for folders and books. All four show the [first book’s cover](stages/library-folders.md#first-book-covers) on each folder when available. Independent [folder navigation](stages/library-folders.md) with local and network sources, breadcrumbs, subtree counts and offline browsing. A single folder opens directly in libraries. Folders first, with folders and books each sorted by title by default. Search, filters, alternate book sorting, series groups, favorites, collections and batch membership. Library selection uses individual book checkboxes. Book clicks open the preferred file. Each book menu offers information, read and unread status, collection assignment and favorite controls. |
| Formats | Detection and indexing | EPUB, PDF, CBZ, MOBI, AZW3, FB2, TXT. Switch preferred files within grouped works and see each known file size in MB. Indexed files can exceed reader limits |
| EPUB 2 and 3 | Reflow subset | Spine, navigation or NCX, headings, paragraphs, local raster images. No publisher CSS, scripts, SVG or fixed layout |
| FB2 and TXT | Text subset | UTF-8. FB2 headings, paragraphs and verse. No embedded pictures or note links |
| MOBI and AZW3 | Limited text subset | Verified standalone MOBI 6 with EXTH, dual MOBI and KF8. DRM-free, uncompressed or PalmDOC only. No HUFF/CDIC |
| PDF | Fixed pages | PDF.js, outline labels and searchable text where available. No selection, XFA, annotations or OCR |
| CBZ | Fixed pages | Natural sorting, JPEG, PNG, GIF and WebP decoded to static pages. No text search or selection |
| Reader controls | Implemented | Text selection, pagination and font size for reflow. Single, spread, fit, zoom, pan and manga for fixed pages. Both support continuous scroll, direction, contents and jumps |
| Progress and diagnostics | Implemented | Book details show the latest saved position as a bar and percentage, plus the furthest position if higher. Five statuses, manual completion, confirmed reset and reader metrics. Host process only, separate WebView processes excluded |
| Metadata and artwork | Implemented with limits | Local overrides, offline extraction, bounded thumbnails. See [format limits](stages/03-libraries.md) |
| Bookmarks and notes | Implemented | All readable formats. Titles, editable text, search, type filters, jumps and confirmed deletion |
| Highlights and annotations | Reflow only | Four colors, exact quote and section offset. Up to 4,096 UTF-16 units in one section. Inline paint requires CSS Custom Highlight support |
| [History and statistics](stages/reading-statistics.md) | Implemented | Foreground sessions, idle cutoff, recovery, local calendar, weekly and annual charts, month selection, book rankings, goals, streaks, activity and pace by library and title. Page rates require fixed-layout turns. |
| [Statistics images](stages/statistics-images.md) | Preview, save and share JPEG cards by library or book, with weekday chart and available artwork | Three device-local resolutions. Live share target acceptance pending |
| Reading data controls | Implemented | JSON and CSV, Markdown for marks, local file pickers and confirmed history and statistics deletion. [Data model and limits](decisions/0005-reading-data.md) |
| Reading profiles | Implemented | [Tabbed settings](stages/reading-tabs.md) for global, format and book layers. Four palettes, named snapshots, live preview, typography and one private TTF or OTF up to 5 MiB. Hyphenation depends on WebView dictionaries |
| Reader widgets | Implemented | Thirteen widgets in header, footer or top and bottom overlays. Shared preferences. Estimated time and speed require reflow. Unknown values stay hidden |
| Gestures and hardware | Implemented with platform limits | Adjustable tap zones, horizontal swipes, double tap, pinch on fixed pages, mapped keyboard and mouse controls. Android volume keys and standard gamepad buttons opt-in |
| Reader display | Implemented | Distraction-free mode, fullscreen, local brightness, dimming, simulated warmth and optional screen awake. Android orientation requests are subject to device policy |
| Offline text-to-speech | Reflow only | Installed Windows or offline Android voices, sentence playback, rate, pitch, sleep timer, optional advance. Resume restarts the current segment. Android audio output awaits testing on a device with a voice |
| Speed reading | Reflow only | Single-word highlighting on the original page or a separate one-to-five-word display. Adjustable timing, automatic page following, per-book mode and original content offsets |
| Illustrated speed reading | Word display | Local EPUB raster images, parsed HTML tables and preformatted blocks. Pause by default or continue after 10, 20 or 30 seconds |
| WebDAV and Nextcloud sync | Implemented, opt-in | One active destination across all libraries. Browse an existing HTTPS folder. Basic or app password and strong ETags. Tested against a loopback fixture. Live Nextcloud validation pending |
| Categories and matching | Implemented | 14 categories. Exact file digest and format, manual edition links. Original files and covers excluded |
| Scheduling | Platform dependent | Manual, startup, resume, background, book open and close, a minute of visible reading, mark changes and queued retry. Windows waits up to six seconds at exit. Android background delivery is best effort |
| Conflict review and protection | Implemented | Revision checks, tombstones, compatible merges, DPAPI or Android Keystore and optional authenticated encryption. See [protocol limits](SYNC_PROTOCOL.md) |
| OPDS | 1.x and 2.0 subset | Named HTTPS feeds, Basic login, navigation, search templates, pagination, details, covers and cancellable direct downloads. Same origin only. No DRM, lending, OAuth or external CDNs |
| Backup and restore | Implemented | [v1 format](BACKUP_FORMAT.md), 12 groups, local files, 1–20 on-device copies, manual WebDAV slot per profile and protection mode, optional encryption and recovery before replacement. Match books by file contents and format |
| Extensions | Documented | [Compiled provider interfaces](EXTENSIONS.md). No runtime plugins, Dropbox, Google Drive, OneDrive, AI calls, PIN or biometric unlock |
| Windows distribution | Local beta | Current-user NSIS installer and portable ZIP with adjacent Data folder. WebView2 required. Unsigned. No MSI or Windows ARM64 |
| Android distribution | Local beta | Signed ARM64 release APK, minimum API 30, target 37. The AAB stays a local build input. No store upload or physical ARM64 launch |
| Release automation | Private prereleases | Central version tracker, tag guard, pinned CI, [release guide](RELEASING.md), SHA-256, CycloneDX inventory and third-party texts. Local Android signing with pinned certificate. Windows signing and public distribution pending |
| PDF reflow, CBR, DJVU | Deferred | Outside initial format scope |

See [release verification](stages/10-release-report.md) for packaging limits. See [project context](PROJECT_CONTEXT.md) for requirements and optional features. See [reading limits](stages/04-reader.md), [platform coverage](stages/05-reading-profiles.md) and [testing](TESTING.md) for verification scope.
