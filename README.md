# Strigis Reader

<img src="assets/design/logo-01.png" alt="Strigis Reader owl and book" width="220">

Strigis Reader is an offline-first e-book and comic reader for Windows 11 x64 and Android 11 or later. Open your own files, adjust the page to suit your eyes and return to your place without an account. English and German are built in.

**[0.1.0-beta.48 · prerelease](https://github.com/CoSciBlog/Strigis-Reader/releases/tag/v0.1.0-beta.48)** · Build 56 · [Release notes](RELEASE_NOTES.md) · [Changelog](CHANGELOG.md) · [Verification report](docs/stages/beta-48.md)

Beta.48 adds a [chapter image size slider](docs/stages/reader-images.md#epub-image-sizing) and an [Android update installer](docs/stages/android-updates.md). Install this APK manually once to use the installer for future updates. **Update all devices before syncing.** Versions through beta.43 cannot read the [file name index](docs/stages/online-reading-data.md).

**Back up your closed profile before upgrading.** Beta.40 migrates the database to schema 17. Beta.39 and earlier cannot reopen an upgraded profile.

## Quick start

1. [Install the Windows or Android build](#install-a-test-build) for your device.
2. Open **Libraries → New library** and [choose a source](#create-a-library). A local folder works offline. A network folder lists files you can download later. An OPDS catalog lets you browse online and choose individual books.
3. Open a title to start reading. Return to **Home → Recently opened** to continue. [Reading settings](#personalize-reading) let you change the layout and save a profile.

[Reading formats](#reading-formats) · [Statistics](#keep-track-of-reading) · [Sync](#synchronize-selected-data) · [Catalogs and backups](#catalogs-and-backups) · [Troubleshooting](#troubleshoot-a-problem) · [Project guides](#project-guides)

![Home in German with a synthetic reading shelf](docs/screenshots/compact-home.png)

## Navigate your reading space

Home shows cover rows in **Recently opened** and **Recently added**. Swipe across either row on a phone to browse more books. Select a cover or title to read. Open a book’s three-dot menu in either row or in **Favorites** for book information, reading status, collection membership and favorites. **Download book** is available for online titles. A book icon appears when artwork is unavailable. Use the floating book button to resume the last active book at its saved position.

Use the sidebar or phone navigation to switch pages. Search for individual books inside a library. The shelf headings link to history, libraries, favorites and statistics. Each library layout shows saved progress and completed titles. Remove one filter using its × button or clear all. With a mouse, hover or focus a cover to select it. Touch layouts keep selection controls visible.

## Choose how to read

Open **Reading settings** for [tabbed controls](docs/stages/reading-tabs.md). The [settings panel](docs/stages/compact-interface.md) opens below the text on portrait phones and beside it on larger screens. Use My profiles to save a style or restore inherited settings. Press R or open Speed reading from the reader tools in a reflowable book. **In text** follows one word at a time on the original page. **Word display** pauses for local illustrations, tables and preformatted passages. Choose automatic continuation in playback settings if you prefer. See [speed reading and format limits](docs/stages/in-text-reading.md).

## Install a test build

Use only a trusted build and compare its SHA-256 with the corresponding entry in SHA256SUMS.txt. The Windows builds are unsigned. The Android download is signed. Check the certificate SHA-256 against [the pinned fingerprint](scripts/android-cert.sha256). Back up your reading data and originals before trying a new version.

| Target | Installation |
| --- | --- |
| Windows 11 x64 | Close Strigis and run the per-user NSIS setup executable. Keep Microsoft Edge WebView2 Evergreen up to date. Setup may download it if missing. Uninstall through Installed apps. Leave profile deletion off to keep your data. |
| Windows x64 portable | Extract the whole portable ZIP into a private, writable folder. Run Strigis-Reader.exe with WebView2 already installed. The adjacent Data folder includes your catalog and browser profile. Close the app before moving it. Protect this folder like a backup. |
| Android 11+ ARM64 | Install the file ending in `android-arm64-signed.apk`. Update Android System WebView. A failed unsigned install needs no cleanup. An installed debug build has a different signer. Export and verify your backup and preserve original files before removing a debug build. Removal erases app data. |

[Build and signing instructions](docs/RELEASING.md) cover local artifacts, prerequisites and upgrade paths. The portable and installed Windows editions keep separate profiles. Credentials protected by Windows may need re-entry on another device.

## Save a log file

Open **Settings → Advanced and developer options → Developer mode** in the regular app. Reproduce the problem and open **Diagnostics dashboard → Event log**. Filter by text, level or subsystem. Select individual events or **Select all matches**, then **Save selected as log file**. Review the file before sharing it. Timestamps use UTC. Turn monitoring off when done. Clear stored entries separately in the event log. No diagnostic upload runs automatically.

## Check notifications

Open the bell in the upper right to view scan progress, queued downloads, sync conflicts and errors. A dot means work is active or waiting. A number shows unread messages. You can cancel scans and manage downloads here even after switching pages. Clearing the history leaves active jobs running. The [notification center](docs/stages/notification-center.md) keeps the latest 50 results until you close or reload the app.

## Refresh libraries

Libraries with local or network folders can refresh on startup. OPDS catalogs open on demand. Open **Libraries → ⋮ → Edit library** and clear **Refresh automatically on startup** to update a library manually. Use **⋮ → Rescan** after the startup checks finish or are cancelled. This searches the selected library for new files, rebuilds local embedded covers and reloads cached previews of online books. Custom covers stay in place. To check every library, open the three-dot menu beside **New library** and select **Rescan all libraries**. One progress report covers the whole batch. Cancelling stops the remaining work and keeps completed changes. [Network folders](docs/NETWORK_FOLDERS.md) list filenames and directories on refresh. Use **⋮ → Download book** or **⋮ → Download folder** to save books and indexed subfolders for offline reading. Opening an online book also saves a copy.

Open **Libraries → ⋮ → Edit library** and select **Keep offline** for each network source you want to keep on this device. Choose **Save changes** to include its subfolders and new books found on later scans. To keep just one subfolder, use its three-dot menu in folder view. Open **Settings → Storage and cache → Download manager** to pause or resume jobs, set Wi-Fi and storage rules, schedule foreground scans and preload the next two or three series volumes. Manual jobs last for the current session. Resume keeps completed files and restarts the interrupted ones.

## Check for updates

Open **Settings → General** or **Settings → About and licenses** and select **Check for updates**. Test builds include pre-releases by default. Change the checkbox to search for stable versions only. No background check runs. The request sends no reading data.

If GitHub requires access to this project, expand **Access private releases**. Use a fine-grained GitHub token restricted to CoSciBlog/Strigis-Reader with read-only Contents access for [listing releases](https://docs.github.com/en/rest/releases/releases#list-releases) and [downloading assets](https://docs.github.com/en/rest/releases/assets#get-a-release-asset). The app keeps the token in memory for this view. Alternatively, open [Releases on GitHub](https://github.com/CoSciBlog/Strigis-Reader/releases) in a signed-in browser.

Back up your profile first. Choose **Download update** and keep the view open. Strigis checks the size and SHA-256. A checksum verifies transfer integrity only.

On Android, builds with the [in-app installer](docs/stages/android-updates.md) show **Install update** after verifying a signed ARM64 release. If prompted, allow installs from Strigis Reader, return to the app and confirm the update in Android. You can revoke this permission afterwards. **Save APK separately** still opens the document picker. Older builds through beta.47 require one manual upgrade to get this feature.

On Windows, choose a new file name, close Strigis and install the downloaded package manually. For portable upgrades keep your existing Data folder.

## Create a library

Open **Libraries → New library** from the sidebar or bottom bar. Give the library a unique name. Pick a source or leave it empty to add files later.

| Source | What happens when you select **Create library** |
| --- | --- |
| **Choose folder** | Strigis indexes supported local files. |
| **Add network folder** | Strigis lists files and folders. Open a book to cache it or [download a folder for offline reading](docs/stages/offline-downloads.md). |
| **Choose OPDS catalog** | Strigis links one or more catalogs. Open a catalog above the book list and choose which books to download. |

You can create another library during a scan. New folder scans wait their turn. See [large library scans](docs/stages/large-scans.md).

To create several libraries, choose the parent folder under **New library** and enable **Create a library for each subfolder**. For network folders you can enable this before **Use selection**. Check the preview and deselect any folders to skip. Enable **Prefix names** to turn `Travel` into `Books - Travel` when the parent is `Books`. Existing names are unavailable. Confirm the count to create the libraries and start indexing. Each library includes its deeper folders. Files directly in the parent folder are skipped.

Open the three-dot menu beside a library to add more files or folders, manage network connections or refresh the index. **Edit library** lets you change its name, include subfolders, copy new local sources into app storage or clear cached copies of finished network books. Select **Save changes** to apply your choices. **Delete library** asks for confirmation before removing the library’s local catalog, reading data and collections. Original files and imported copies remain on disk. Select the library name to open it. Use the back arrow beside the library name to return to the overview.

Open **Settings → Cloud → Add connection** to save a reusable login and optional base folder on this device. For Nextcloud or WebDAV you can omit `https://`. Strigis completes the address and checks folder access when you choose **Check and save**. Choose the saved login under **Cloud connection** when adding a network folder to any library. You can also use an authenticated Nextcloud or WebDAV login to create a separate synchronization account.

Select **OneDrive**, **Google Drive** or **Dropbox** to use an existing provider folder. Windows uses File Explorer and Android requires a document provider that allows folder selection. Direct API sign-in with your own registered app is available for OneDrive and Dropbox on both platforms and Google Drive on Windows. See [account setup and permissions](docs/stages/cloud-drives.md). The [download manager](docs/stages/offline-manager.md) supports offline copies of these books.

For Nextcloud, HTTPS WebDAV, passive FTP or SMB, see [network folder setup](docs/NETWORK_FOLDERS.md). Refresh lists filenames without downloading books. Visible books can show [cover previews](docs/NETWORK_FOLDERS.md) before first open. Strigis stores the thumbnail separately from the offline book. The first open retrieves the file and reads metadata and artwork. Later opens work offline. To reclaim space, enable **Remove cached network copies when marked as Finished** in that library’s settings and use **Mark as read** in the book’s three-dot menu. Existing imports are preserved. FTP is unencrypted and requires explicit consent. SMB uses the Windows account or a compatible Android document provider.

Select a book to open its preferred file immediately. Closing the reader returns to the list with your search and folder intact. Use the book’s three-dot menu to open **Book information**, mark it as read or unread, add it to a collection or change its favorite status. A heart identifies favorites. Marking a book unread keeps the saved position. To change the preferred file, open **Book information** and choose a format. If the preferred file is missing, Strigis opens this dialog so you can select another file or relink the original.

After you start reading, use the floating book button in the lower right to return to the last saved position. Home offers a shortcut to resume a recent unfinished book.

To start in folder view every time you open a particular library, choose **⋮ → Edit library → Open in folder view by default** and save. **Include subfolders** controls scanning separately. The **Folders** icon beside the sorting control switches the view for the current visit.

With one local or network folder, the library opens its contents directly. With multiple folders, choose a source first. Select the library name in the path to reach individually added files. The path above the results lets you jump back to any parent. Use the up arrow to go back one level. Select **Folders** again to show all matching books together.

Tap the layout icon to cycle through grid, cover gallery, compact list and detailed list, then back to grid. The icon shows the current layout. The separate **Folders** button toggles folder browsing. Switching layouts keeps the current folder, page and selection.

All four layouts show the first matching book’s cover in the current sort order. If no books match directly inside a folder, the first match in its subfolders supplies the cover. Empty folders and books without artwork keep the folder or cloud icon. A folder count includes matching books in its descendants. Search and filters hide branches without matches. Individual files appear at the library root. For older libraries, enable **Library settings → Include subfolders** and refresh to include empty folders.

Organize favorites, tags and series. Search and edit metadata without changing the source files. A book can have several file formats. Choose one in its details.

![Windows library grid with original test titles](docs/screenshots/library.png)

## Collections

Open **Libraries** or **Collections** from the sidebar or the phone navigation bar. The arrow beside each sidebar heading expands shortcuts with book counts. On a phone, tap **More** for these shortcuts.

Select **New collection**, enter a name and choose its library. Each collection’s three-dot menu offers **Edit collection**, **Add books** and **Delete collection**. Select the collection name to browse its books. Use the back arrow beside the collection name to return to the overview. New libraries start with no collections.

Right-click a book in its library or focus it and press Shift+F10. Choose a collection from the list. On touch devices, open the book’s three-dot menu and select **Add to collection**. A check mark identifies books already included.

In folder view, open a folder’s three-dot menu and select **Add folder to collection**. Choose a collection in the same library. Each option shows how many books it will add. The action includes all indexed books in the folder and its subfolders, even when search, filters or pagination hide some of them. Existing members are skipped. The collection stays flat. Repeat the action to include books indexed later.

To add several books, open a collection and choose **Add books**. Search by title or author and check the books you want. Selection survives changes to the search. Select books in the collection and choose **Remove from collection** to unlink them. Removing a collection leaves the books and their reading data in the library.

Collections show a flat list or grid. Each belongs to one library, and sync associates its members with matching books in their own libraries. Adding a network title does not download the book.

[Collection menu](docs/screenshots/collection-menu-desktop.png) · [Phone shelf](docs/screenshots/collection-shelf-phone.png) · [Phone picker](docs/screenshots/collections-phone-picker.png)

## Reading formats

| DRM-free input | What to expect |
| --- | --- |
| EPUB 2 and 3 | Reflowable text, navigation, [optional book CSS](docs/stages/epub-styles.md) and local raster images, including simple SVG wrappers around a single raster. Publisher scripts, vector graphics and fixed layout are excluded. |
| PDF | Fixed pages, zoom, spreads, outlines and search when text is available. No reflow or OCR. |
| CBZ | Naturally sorted static JPEG, PNG, GIF or WebP pages, including manga direction. |
| TXT and FB2 | UTF-8 text. FB2 pictures and note links are unsupported. |
| MOBI and AZW3 | Limited MOBI 6, dual MOBI and KF8 text with uncompressed or PalmDOC records. No HUFF/CDIC. |

Tap the page edges or use the arrow keys to turn pages. Shift plus an arrow changes sections. See [verified reader subsets](docs/stages/04-reader.md). No DRM handling, CBR or DJVU. Files may index successfully and still exceed reader safety limits.

![A synthetic short story open in the native Windows reader](docs/screenshots/reading.png)

These screenshots show the running Windows beta.2 portable build. The [Android home screen](docs/screenshots/android.png) was captured in the x86_64 emulator test build. The books, names and story are original test fixtures.

## Personalize reading

In **Reading settings → Layout**, turn on **Fit images to the reading area** to scale EPUB covers and illustrations without cropping. Chapter icons and small symbols scale with the surrounding text. Small standalone logos stay centered and compact. Enable **Enlarge images on click or tap** separately to open EPUB images or CBZ pages in the [image viewer](docs/stages/reader-images.md). Use the plus and minus buttons to zoom. Select the percentage to fit the image again.

Open **Settings → Reader** to set defaults for all books or one format. Inside a book, open **Reading settings** to override individual values, import a private font or save a named profile. Changes apply immediately. Controls and widgets are shared. Double-tap toggles the controls by default.

Enable **Settings → Appearance and accessibility → Fullscreen app** to use the whole screen. On Android, swipe in from an edge to reveal the status and navigation bars briefly. On Windows, press Escape outside dialogs to leave fullscreen. In **Reading settings → Screen**, choose **Follow app setting**, **On** or **Off**. The **Fullscreen** button under **Reading tools** temporarily changes the current session. Closing the book restores the app setting.

Open **Reading settings → Widgets** to choose a zone at the top or bottom of the page. Select left, center or right, then check the values to show there. Each zone accepts multiple widgets. For example, put the time at the top right, page numbers at the bottom center and remaining reading time at the bottom right. Under **Widget appearance** you can change the style of a value and keep it visible while the bars are hidden.

To start each book with more room for the page, enable **Hide header and footer when reading** under **Settings → Controls and gestures → Touch and taps** or **Reading settings → Controls**. Tap or click the center zone to show both bars, then tap it again to hide them. The edge zones keep their usual actions. Turning the option off restores your previous center tap action.

For reflowable text choose **Text-to-speech** to use an installed offline voice or **Speed reading** for timed word groups. The gear opens playback options. Stopping either mode returns to the passage in the book. See [the reading guide](docs/stages/05-reading-profiles.md) for shortcuts and platform differences.

## Keep track of reading

Tap the top-right corner to bookmark a position. Select text first to keep the bookmarked passage highlighted, or tap a color to highlight it separately. Open **Reading tools → Bookmarks and notes** to revisit, recolor or remove saved passages. Selection bookmarks include the quote in optional bookmark sync and backups. Book details show the latest and furthest positions. Choose **Finished** there when you finish a book. Resetting progress requires confirmation.

Swipe the **Reading statistics** row on Home to compare shelf size, completed books, active time and pace. Open **Statistics** for daily goals, a calendar and book or library filters. In **Year in review**, choose a year and select a month to narrow the figures and the list of books ranked by time. Select **Full year** to return. Open a title and expand **Book statistics** for its lifetime and yearly figures. The calendar follows the chosen month. Exports cover all dates for the selected book or library.

In the annual view, explore the heatmap or open **My year in books**. Compare reading time to the previous month or year. Below the report, explore your pace by genre, author or device, see estimated finish dates and plan time for unread books. Clear the book and library filters to create challenges and turn on badges. These settings stay on this device.

Choose **Share statistics as an image** to preview a JPG for all libraries, a library or one book. Pick Violet, Forest or Sunset before saving or sharing. A book card includes the available cover and reading progress. Set **Statistics image resolution (JPG)** in **Settings → General**, then choose **Save JPG** or **Share**. [Image export options](docs/stages/statistics-images.md) cover date ranges and supported sizes.

Reading days count local dates with measured activity. Speed estimates need at least ten seconds of sessions with measurable text movement or fixed-layout page turns. **Reading history** lists individual sessions. Both views offer local exports and confirmed history deletion. Exported files can contain private text. See [the data guide](docs/decisions/0005-reading-data.md) for what gets stored and how the estimates work.

**Settings → Appearance and accessibility** offers text scaling, high contrast and reduced motion. The reader also supports custom typography, day, night and sepia presets, optional overlays and adjustable controls. Voice and device features depend on the operating system.

For a short hint, hold a supported button, icon or settings label for about half a second. Release it without activating the action. With a keyboard, pause after tabbing to the control and press Escape to dismiss the hint. Holding a book on the shelf still opens its context menu. Text selection in the reader is unchanged.

## Synchronize selected data

To sync, add the same books on both devices. In **Settings → Synchronization → Add account**, select a saved cloud login or enter your credentials. Browse to the same HTTPS folder and use the same encryption mode and passphrase. Test the connection, choose categories, enable sync and save. This applies to every library. Original files and covers stay local.

To create a destination on Nextcloud or WebDAV, select **Browse folders → New folder** in the parent folder. Enter one name and select **Create folder**. Strigis opens the new folder. Select **Use selection** to change the sync path. Creating a folder writes to the server immediately, even if you later cancel the selection. The same action is available when choosing a network backup destination.

If upgrading from beta.12 or earlier, edit and enable one account to approve the wider scope. Sync runs on startup, resume, book open and close, changes to bookmarks and highlights, and every minute of visible reading. Windows attempts a final transfer at exit. Android attempts it when the app is backgrounded. A forced stop can interrupt transfers. Check **Sync now** before switching devices if necessary.

Use Nextcloud or another WebDAV server that supports conditional writes and strong ETags. Choose only the categories you want to send. Review conflicts and unmatched editions before relying on another device. [Protocol and privacy](docs/SYNC_PROTOCOL.md).

## Catalogs and backups

Choose **Libraries → New library → Choose OPDS catalog**. Select saved catalogs or add a new one. For an existing library, open its three-dot menu and select **OPDS catalogs**. Clear a selection to unlink it. A saved catalog can serve several libraries.

Open a catalog above the library's book list to browse online. Downloads go directly into this library. Folder scans skip catalogs. Only downloaded books count toward the library total and appear in offline searches. [Schema 15 and testing notes](docs/stages/opds-library-sources.md).

You can also use **OPDS catalogs → Add catalog** with a direct HTTPS feed address. Choose a book, format and destination library, then select **Download book**. Feed navigation, pagination, search and cover previews depend on the catalog. Only supported direct acquisitions on the same origin are offered. Books remain available locally when you disconnect. To search a catalog without a connection, expand **Offline search** and select **Update search index** while online. Repeat this step to refresh the snapshot. It stores metadata only.

Open **Settings → Backup and restore** to keep a copy on this device, save a file, use an enabled WebDAV account or select **Network folder**. For a network folder, pick an authenticated Nextcloud or HTTPS WebDAV connection saved under **Settings → Cloud** and browse to a folder or create one. Synchronization can stay off. Select that folder again to restore. Each folder holds one plain and one encrypted backup. Enter the passphrase to select the encrypted copy. Choose categories and use encryption for sensitive data. Protect your passphrase separately. Keep your original books too. Backups exclude them. Preview a backup and match libraries before applying changes. See [restore instructions](docs/BACKUP_FORMAT.md).

Use **Settings → Storage and cache** to review usage, trim generated covers, remove interrupted downloads or clear the sync log. Cache clearing preserves downloads, originals and custom covers.

## Troubleshoot a problem

Developer mode is off by default. In the installed app, open **Settings → Advanced and developer options**, enable **Developer mode**, then choose **Diagnostics dashboard**. Restart with monitoring enabled to measure startup. Reproduce the problem and filter **Event log** by subsystem, level or event code. Inside a book, **Reader diagnostics** can rebuild the page or save the current position and reload.

Open **Daily logs** in the same settings section to read local files by date. They record event codes and severity at the selected log level while developer mode is on. Turning it off leaves existing files available. Optional automatic cleanup keeps 1–3,650 calendar days including today. Saving the limit removes expired files immediately. Clearing the event log also deletes the daily files. These files are excluded from backups and sync.

For a support request, select individual events and open **Support bundle**. Check the preview before saving. The ZIP is unencrypted and can reveal timestamps, software versions and library sizes. Keep it private. Strigis never sends it automatically. Delete retained events from the log viewer and disable monitoring in Advanced when done. See the [security guide](SECURITY.md) and [device checklist](docs/ACCEPTANCE.md).

| Symptom | First check |
| --- | --- |
| A title is missing or unreadable | Refresh the library, restore the original location or renew Android document access. Check the format limits above. |
| The app cannot start | Verify WebView2 or Android System WebView and access to a writable profile. Use the same or a newer schema-compatible build. Avoid deleting the database. |
| No speech voice | Install a local voice in the document language. Select a reflowable title. |
| Sync waits or fails | Check HTTPS, the account, connectivity policy, server write permissions and strong ETags. Android may interrupt a background transfer. |
| Android rejects an upgrade | Check ABI, code and signer. Back up all data before changing signing identities. |

## Development on Windows 11

The single-window Tauri 2 application uses Vue, TypeScript, Pinia and Vue I18n. The Rust host owns SQLite, validation, storage and network operations. Android uses Kotlin for document grants, device services and jobs. Independent format adapters share a reader lifecycle. See [architecture](docs/ARCHITECTURE.md).

Install the prerequisites in [BUILD.md](docs/BUILD.md), then run these commands in PowerShell from the repository root.

```powershell
./scripts/setup-dev.ps1 -DesktopOnly
. ./scripts/environment.ps1
pnpm tauri dev
```

For Android, run setup without `-DesktopOnly`, load the environment again and run `pnpm android`. This requires the project's local signing identity. Contributors can build unsigned inputs with `pnpm tauri android build --apk --target aarch64`. No account is required to use the app.

Run `pnpm lint`, `pnpm test`, `pnpm build` and `pnpm e2e` before submitting changes. Follow [the test guide](docs/TESTING.md) for native integration and device checks. Branch from the intended base, keep translations aligned, add regression tests and submit only synthetic fixtures.

## Project guides

- [Subfolder libraries](docs/stages/subfolder-libraries.md), [library overview](docs/stages/library-overview.md), [cover previews](docs/stages/network-covers.md) and [collections](docs/stages/collections.md)
- [Reading statistics](docs/stages/reading-statistics.md), [settings and backups](docs/stages/settings-and-logs.md) and [performance](docs/stages/performance.md)
- [Product context](docs/PROJECT_CONTEXT.md), [roadmap](docs/ROADMAP.md) and [feature matrix](docs/FEATURE_MATRIX.md)
- [Architecture](docs/ARCHITECTURE.md), [testing](docs/TESTING.md) and [release preparation](docs/RELEASING.md)
- [Contributing](CONTRIBUTING.md), [security](SECURITY.md), [conduct](CODE_OF_CONDUCT.md) and [changelog](CHANGELOG.md)

## Credits and licensing

The original code uses the [MIT license](LICENSE). See [Credits](CREDITS.md) for contributors and artwork provenance. The [third-party notices](THIRD_PARTY_NOTICES.md) and [dependency inventory](docs/dependencies.csv) describe components with separate terms.

In the app, open **Settings → About and licenses** to review the credits, MIT text and third-party notices offline. The release includes a separate notices ZIP with license texts and covered source archives.

Strigis Reader is developed with the assistance of generative AI and AI-powered coding tools, including OpenAI Codex.
