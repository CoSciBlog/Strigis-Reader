# Strigis Reader product context

Strigis Reader is an original open-source e-book and comic reader. Stage 1 of 10 establishes a testable shell. Development and release documents are in English.

## Project context

Strigis Reader is a standalone, offline-first reading application inspired by the general functionality of modern e-book readers. Create an original application and user interface.

The initial release targets these platforms.

- Windows 11
- Android 11 and newer (minimum API level 30)
- Android smartphones, tablets and foldables

Future platforms may include Linux, macOS and iOS. Avoid architectural decisions that unnecessarily prevent future platform support.

The development computer runs Windows 11. The repository is hosted on GitHub.

The original project logo lives at the following path.

assets/design/logo-01.png

Preserve the original logo and use it as the foundation for the application's visual identity.

## Technical architecture

Prefer these technologies.

- Tauri 2
- Vue 3
- TypeScript
- Vite
- Rust
- Kotlin for platform-specific Android functionality where necessary
- SQLite
- Pinia
- Vue I18n
- Material Design 3
- Vitest
- Playwright where applicable
- Cargo Test
- GitHub Actions

Verify current compatibility, maintenance status, performance, security and licensing before installing dependencies. Record architectural decisions and justify any necessary deviations.

## Confirmed product requirements

These describe the product across ten stages. See [the feature matrix](FEATURE_MATRIX.md) for what works now. Optional items are listed separately below.

### General requirements

- Open-source application.
- MIT license for the project's own original code, provided dependencies permit the intended distribution model.
- Offline-first functionality.
- No mandatory online account.
- One local user profile initially.
- German and English interface languages.
- Architecture prepared for additional translations.
- Light, dark and system themes.
- Custom accent colors and reading profiles.
- Responsive layouts for smartphones, tablets, foldables and Windows computers.
- Accessibility and adjustable interface elements.


### Libraries and files

- Multiple independent local libraries.
- Reference books in their original locations.
- Optional import into application-managed storage.
- File explorer and folder-based libraries.
- Grid, cover and list views.
- Favorites, collections, series and search.
- Group multiple file formats belonging to the same book.
- Store metadata separately without modifying original book files by default.
- Embedded, manually edited and optionally downloaded metadata.
- Local cover and metadata cache.
- Never automatically synchronize original book files.

### Initial supported file formats

- EPUB
- PDF
- CBZ
- MOBI
- AZW3
- FB2
- TXT

Support DRM-free files only.

Defer the following features.

- PDF text reflow
- CBR
- DJVU

Design the application to support additional formats through independent reader adapters.

### Reader functionality

- Font family, size, weight and line-height adjustment.
- Adjustable margins, paragraph spacing and text alignment.
- Single-page, double-page and continuous scrolling modes where appropriate.
- Comic and manga reading modes.
- Left-to-right and right-to-left navigation.
- Table of contents, chapter navigation and text search.
- Configurable touch gestures and touch zones.
- Keyboard, mouse and supported hardware button controls.
- Day, night and custom reading themes.
- Night light and screen brightness controls where supported.
- Text-to-speech using system voices initially.
- Speed-reading modes including single-word presentation and highlighted words.
- Multiple books may remain in progress, but only one reader session is active at a time.
- Configurable reader overlays and status widgets.

Plan support for these reader widgets.

- Book title
- Chapter title
- Current page
- Total pages
- Reading percentage
- Current position
- Remaining chapter reading time
- Remaining book reading time
- Clock
- Device battery level
- Customizable widget positions and visibility

### Reading data

- Reading progress.
- Bookmarks.
- Highlights.
- Notes and annotations.
- Reading sessions and reading statistics.
- Reading history.
- Reading goals.
- Exportable notes and statistics.
- Automatic reading position restoration.

### Synchronization

- Prioritize Nextcloud and generic WebDAV.
- Support multiple configurable cloud accounts.
- Manual and automatic synchronization.
- Configurable synchronization intervals.
- Offline synchronization queue.
- Individually configurable synchronization categories.
- Optional encryption of synchronized data.
- Synchronize reading progress, bookmarks, notes, highlights, statistics, settings and relevant metadata.
- Never upload original book files through progress synchronization.
- Prefer the latest valid reading position by default.
- Detect conflicts and notify the user.
- Do not silently overwrite conflicting data.
- Preserve the ability to add Google Drive, OneDrive and Dropbox later.

### Additional functionality

- OPDS catalog support.
- Local and cloud backups.
- Secure storage of credentials.
- Credentials may only be included in backups when explicitly enabled and securely encrypted.
- Configurable caching.
- Import and export of application settings.
- Extensible provider and plugin architecture.



- No mandatory telemetry.

### Distribution

- Android APK for direct installation.
- Android AAB for Google Play.
- Windows installer.
- Windows portable distribution where technically feasible.
- GitHub Releases.
- English documentation, changelogs, release notes, credits and license information.

## Optional future features

- Optional future PIN and biometric protection.
- Optional future dictionary, translation and AI features.
- Future AI integrations may include Ollama and OpenAI.
- Any future advertising must be optional and disableable.
- Linux, macOS and iOS are possibilities, without a delivery commitment.

## Implementation assumptions

Stages 1 through 10 use a single WebView, device-local preferences and an app-data SQLite database. Stage 2 prioritizes interface design, localization, accessibility and diagnostics. Stage 3 adds local library management, metadata and format detection. Stage 4 adds a single active reader with position restoration across books. Stage 5 adds local profiles, reader widgets and mappings, display controls, speech and RSVP. Stage 6 adds reading records, annotations, history, local goals, statistics and exports. Stage 7 adds [optional synchronization](SYNC_PROTOCOL.md) to explicitly linked libraries. Stage 8 adds OPDS, [backup and recovery](BACKUP_FORMAT.md), storage management and [provider boundaries](EXTENSIONS.md). Stage 9 adds [opt-in local diagnostics](decisions/0008-diagnostics.md), workload profiles and [beta acceptance checks](ACCEPTANCE.md). See the [adapter decision](decisions/0003-reader.md) for format limits, [reading controls decision](decisions/0004-reading-controls.md) for platform behavior and [reading data decision](decisions/0005-reading-data.md) for storage, measurement and privacy. The application ID is io.github.cosciblog.strigisreader. Confirm ownership and store availability before publishing. Stage 10 prepares a local beta distribution. See [the final report](stages/10-release-report.md) for missing release evidence, signing and manual checks.

Original code uses MIT. Third-party terms and artwork are separate. Use Semantic Versioning, Conventional Commits and consistent native and frontend versions starting at 0.1.0-alpha.1. No push or publication without authorization and verification.

Strigis Reader is developed with the assistance of generative AI and AI-powered coding tools, including OpenAI Codex.

Post-stage development adds [read-only network folders](NETWORK_FOLDERS.md) in beta.3. Network sources coexist with local library folders and remain separate from optional reading data synchronization.
