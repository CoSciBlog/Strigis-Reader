# Strigis-Reader

<img src="assets/design/logo-01.png" alt="Strigis Reader" width="220">

Strigis Reader is an offline-first e-book and comic reader in development for Windows 11 and Android 11+. **0.1.0-beta.1** adds optional local diagnostics and reduces the work needed to maintain large libraries and sync queues. The interface supports English and German. Use **Settings → Accessibility** for larger interface text, high contrast and reduced motion.

Open **Libraries → New library** in the installed app. Choose **Add files** or **Add folder**. The default keeps files in place. To keep copies, change **Library settings** before adding sources. Select a book, choose the preferred format and press **Read**. Home offers a shortcut to resume a recent unfinished book.

Read reflowable EPUB 2 and 3, UTF-8 TXT, FB2 text and a [limited DRM-free MOBI and AZW3 subset](docs/stages/04-reader.md). PDF and CBZ support single pages, spreads, vertical scrolling, zoom and manga direction. Use the arrow keys or tap the page edges to turn pages. Shift plus an arrow changes sections. Reading works without an account or a network connection.

To sync, add the same books locally on both devices. In **Synchronization → Add account**, link one library to an existing HTTPS folder and a named profile. Start with **Test connection** before enabling transfers. Use the same profile name, encryption mode and, if encrypted, passphrase on both devices. Original files and covers stay local. See the [setup and recovery guide](docs/stages/07-synchronization.md) before sharing private reading data.

## Catalogs and backups

Use **OPDS catalogs → Add catalog** with a direct HTTPS feed address. Choose a book, format and destination library, then select **Download book**. Feed navigation, pagination, search and cover previews depend on the catalog. Only supported direct acquisitions on the same origin are offered. Books remain available locally when you disconnect.

Open **Settings → Backup and restore** to keep a copy on this device, save a file or use an enabled WebDAV account. Choose categories and use encryption for sensitive data. Protect your passphrase separately. Keep your original books too. Backups exclude them. Preview a backup and match libraries before applying changes. See [restore instructions](docs/BACKUP_FORMAT.md).

Use **Settings → Storage and cache** to review usage, trim generated covers, remove interrupted downloads or clear the sync log. Cache clearing preserves downloads, originals and custom covers.

## Troubleshoot a problem

Developer mode is off by default. In the installed app, open **Settings → Advanced**, enable **Developer mode**, then choose **Diagnostics dashboard**. Restart with monitoring enabled to measure startup. Reproduce the problem and filter **Event log** by subsystem, level or event code. Inside a book, **Reader diagnostics** can rebuild the page or save the current position and reload.

For a support request, select individual events and open **Support bundle**. Check the preview before saving. The ZIP is unencrypted and can reveal timestamps, software versions and library sizes. Keep it private. Strigis never sends it automatically. Delete retained events from the log viewer and disable monitoring in Advanced when done. See the [security guide](SECURITY.md) and [device checklist](docs/ACCEPTANCE.md).

This is a test build. Back up important reading data before upgrading. Schema 7 prevents earlier builds from opening the upgraded database.

## Personalize reading

Open **Settings → Reader** to set defaults for all books or one format. Inside a book, open **Reading settings** to override individual values, import a private font or save a named profile. Changes apply immediately. Controls and widgets are shared. Use **Reading tools** (the three dots) for fullscreen and distraction-free reading. Double-tap toggles the controls by default.

For reflowable text choose **Text-to-speech** to use an installed offline voice or **Speed reading** for timed word groups. The gear opens playback options. Stopping either mode returns to the passage in the book. See [the reading guide](docs/stages/05-reading-profiles.md) for shortcuts and platform differences.

## Keep track of reading

Open **Reading tools → Bookmarks and notes** to save a point. Select a passage in reflowable text first to highlight or annotate it. Book details show the latest and furthest positions. Choose **Finished** there when you finish a book. Resetting progress requires confirmation.

Open **Statistics** for active time, daily goals, a calendar and book or library filters. **Reading history** lists individual sessions. Both views offer local exports and confirmed history deletion. Exported files can contain private text. See [the data guide](docs/decisions/0005-reading-data.md) for what gets stored and how the estimates work.

## Start on Windows

Install the prerequisites in [BUILD.md](docs/BUILD.md), then run these commands in PowerShell from the repository root.

```powershell
./scripts/setup-dev.ps1 -DesktopOnly
. ./scripts/environment.ps1
pnpm tauri dev
```

For Android, run setup without `-DesktopOnly`, load the environment again and run `pnpm android`. The current debug APK targets ARM64. No account is required to use the app.

## Project guides

- [Product context](docs/PROJECT_CONTEXT.md), [roadmap](docs/ROADMAP.md) and [feature matrix](docs/FEATURE_MATRIX.md)
- [Architecture](docs/ARCHITECTURE.md), [testing](docs/TESTING.md) and [stage 9 report](docs/stages/09-beta.md)
- [Contributing](CONTRIBUTING.md), [security](SECURITY.md), [conduct](CODE_OF_CONDUCT.md) and [changelog](CHANGELOG.md)

Original code uses the [MIT license](LICENSE). See [credits](CREDITS.md) and [third-party notices](THIRD_PARTY_NOTICES.md) for artwork and dependencies.

Strigis Reader is developed with the assistance of generative AI and AI-powered coding tools, including OpenAI Codex.
