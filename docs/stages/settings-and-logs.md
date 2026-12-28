# Settings, network backups and daily logs

## Scope

Cloud and Synchronization now live in Settings. OPDS stays in navigation. Settings combines appearance with accessibility and advanced settings with developer options. The separate Privacy tab is gone. The floating resume button stays hidden throughout Settings. Older links to Cloud, Synchronization and the merged categories resolve to their settings panels.

Schema 14 increases the generated cover limit to 2,048 MiB and the reader cache to 24 sections. The migration copies existing cover and section values, download location and backup count. New profiles still start with 32 MiB and three sections. Larger values consume more storage or memory. Section changes apply on the next book open. The per-file download limit is unchanged. Back up the entire closed profile before upgrading. An older binary cannot open schema 14.

## Control hints

Hold a supported control for 550 ms or pause on it after Tab or Shift+Tab. A press that shows a hint consumes the resulting click. The hint disappears 2.8 seconds after release, on scrolling, on the next press or with Escape. Moving more than 10 CSS pixels before the delay cancels the hint.

Use a localized `data-tip` for explanations. Icon buttons can reuse their existing translated description, title or accessible name. For sliders and native pickers, hold the label so the control remains available for dragging or selection. Book tiles and reading surfaces keep their existing gestures.

`tests/tooltips.spec.ts` covers touch, mouse, keyboard dismissal, translation and preservation of accessible descriptions. The library and reader suites check the layout switch and reader geometry. Phone tests use browser emulation. Physical Android and screen reader checks remain open.

## Backup and restore

Choose **Network folder** on either tab. The picker sends a saved connection ID and a relative folder. Native code resolves credentials and uses the same DAV path construction as network libraries. The [backup format](../BACKUP_FORMAT.md) and selective preview remain unchanged. A manual operation uses the selected connection independently of enabled sync accounts. Check network costs and use encryption when appropriate. Each folder has separate objects for plain and encrypted copies. Existing copies must verify before replacement.

Only authenticated Nextcloud and HTTPS WebDAV connections are available in this picker. The target directory must already exist. Servers must support conditional writes and strong entity tags. FTP and SMB are unavailable as direct backup providers. No scheduled upload or server retention policy is implied.

## Diagnostics

Under **Advanced and developer options**, enable **Developer mode** to capture usage and error codes at the current log level. **Daily logs** lists available dates even after recording stops. The default level records page names, reader events and errors. The local file contains epoch milliseconds, severity and a fixed event identifier. Raw route parameters, paths, credentials, book text, titles and exception messages are excluded. The viewer reads backwards in bounded pages. It never accepts a caller-supplied path.

The private folder is `diagnostic-logs` alongside the diagnostics database. A file named `YYYY-MM-DD.log` is created on the first qualifying event of that local day. Files are outside the rolling database log, backups, support ZIP and synchronization. Optional expiry keeps 1–3,650 calendar days including today. Expiry runs on policy change, startup, first activity on a new day and file listing. There is no background job while the app is closed. Automatic deletion defaults to off, so disk usage can grow while recording. Delete diagnostic logs to clear both the journal and the daily files.

## Verification

- Biome, Vue type checking, production web build, Rust formatting and Clippy passed. All 45 Vitest tests, 184 Playwright cases and 88 Rust tests including normally ignored fixtures passed.

- Desktop and phone checks exercise navigation, hiding the floating button, folder selection for creation and restore, and reading logs with expiry on and off. Browser tests use a simulated native bridge.
- Native fixtures cover schema migration, retained cache preferences, DAV path and mode separation, conditional read and write over loopback HTTPS, event filtering, paging, deletion and retention across restarts.
- Windows x64 debug and portable builds succeeded. A hidden portable startup with a synthetic schema 13 profile migrated to schema 14, preserved 85 MiB and five cached sections, passed SQLite integrity checks, recorded startup and WebView events in today's file and expired an old test file.
- Android ARM64 debug APK built. Android Build Tools verified its v2 debug signature and reported arm64-v8a with minimum API 30. This development build uses the current package ID and a debug key, so it cannot update a release-signed installation. No package was published.
- No production cloud credentials, personal books or installed profiles were used. Live server compatibility, physical Android devices and assistive technology remain unverified.

## Sidebar cleanup

The sidebar, collapsed rail and phone drawer now omit the duplicate About shortcut. Open **Settings → About and licenses** for app details, updates and licenses. The existing `#about` route and saved About startup preference remain supported.

The navigation tests check the expanded and collapsed sidebar, the phone drawer with enlarged text, opening About in Settings, navigating to Diagnostics and returning to the same settings section. Biome, type checking, the web build, 45 unit tests and 32 desktop and phone browser tests passed.
