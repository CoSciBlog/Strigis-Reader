# Architecture

Strigis Reader runs in a single Tauri 2 window. Windows enters through `src-tauri/src/main.rs`. Android's Kotlin activity hosts the same frontend and Rust library. Production assets are local, including illustrations, icons and license texts. No general filesystem, credentials or account API is exposed.

## Navigation and interface

`src/navigation.ts` defines the typed destination and settings registries. Explicit hash links support Back and reload without a server-side router. An empty hash opens the configured start page. Unknown destinations fall back to Home. App.vue handles focus and scroll after navigation. Unavailable features use PlannedFeature.vue. Home displays only empty shelves, the local date and a working personalization link.

A full sidebar becomes a narrow navigation rail below 64rem. Below 42rem a bottom bar and More dialog replace the rail. At very small widths relative to text size the bar retains accessible names and hides visible labels. Settings uses the actual content width to switch between two panes and a list with detail navigation. A horizontal two-segment media query separates navigation and content where the WebView exposes fold geometry. Other devices use available width. Safe-area insets protect controls in edge-to-edge layouts.

`tokens.css` owns semantic colors, type, spacing, radii, elevation, density, transition and focus values. `theme.ts` combines OS preference, local settings and accent contrast adjustment. The selected color is retained in storage. Derived foreground colors target a contrast ratio of 4.5 on the panel or 7 in high contrast. High contrast removes the illustrated background. Both the OS motion preference and the app switch disable transitions.

## Local settings and translation

Pinia owns preferences. `src/preferences.ts` validates the portable version 2 document, ignores unknown fields and constrains interface text to 85–150% in 5% increments. The document is written to the WebView origin's localStorage under `strigis.preferences`. On first use, existing v1 language and theme choices migrate from `strigis.preferences.v1`. The legacy key is retained for rollback. Newer documents are read-protected against replacement. A storage error shows a localized warning. Reset requires confirmation.

`settingsDocument` is the allowlist for future sync and export. Keep credentials, paths, build details and usage data outside it. Dev-server and packaged origins have separate storage. No cloud synchronization or settings transfer is implemented.

Locale files live in `src/locales`. To add a locale, copy en.json, translate each key including plural forms, and register it with its native name in messages.ts. Keep the key parity tests up to date. Automatic selection follows browser language changes, with English fallback. Intl formats the date and numbers. Vue I18n selects localized duration units. Product names, version identifiers and legal texts retain their original wording.

## Storage and diagnostics

Rust opens the private strigis.sqlite3 database and applies ordered SQL files in one immediate transaction. SQLite user_version tracks the last successful migration. Newer schemas are rejected. Stage 2 keeps database schema 1 and its empty settings table. The SQLite schema and the preference document version evolve independently.

The read-only `diagnostics` command returns a startup snapshot. It uses the actual SQLite schema, Rust target OS and architecture, Tauri and SQLite runtime versions, fixed info log level and the Git revision from build.rs. The filesystem prefix becomes $DATA plus the known application identifier or $APPDATA when the app root is platform-specific. A database filename is appended to that alias. No username or raw directory path crosses the bridge. The frontend adds the application version, milestone build number and elapsed WebView time. Browser preview explicitly excludes native fields.

JSON events on stderr contain level, event and version only. The known events are storage.ready, storage.failed and startup.failed. No persistent log collection or upload is configured.

## Future boundaries

Keep book identity separate from format and location. A future storage interface will handle Android content URIs and Windows paths. Independent format adapters will translate document positions into durable locators. A single active reader will own navigation while progress remains per book. Sync providers should receive only eligible reading data and metadata, with explicit conflict handling.

See [foundation decisions](decisions/0001-foundation.md) and [interface decisions](decisions/0002-interface.md).
