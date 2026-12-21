# Architecture

The stage 1 boundary is a single Tauri 2 window. Desktop enters through `src-tauri/src/main.rs`. Android's Kotlin activity hosts the same frontend and Rust library via the mobile entry point. The frontend is packaged locally in production. No app command, general filesystem API, remote font, account service or telemetry endpoint is exposed.

## Startup and state

1. Rust resolves the per-app data directory, opens `strigis.sqlite3`, migrates it and closes the connection. A failed initialization stops startup and emits a fixed error event.
2. Vue mounts the launch screen. Pinia validates persisted choices against supported languages and themes. Missing choices follow the device locale and theme. Unsupported languages fall back to English. Vue I18n message keys are checked against the English dictionary.
3. Native radio groups provide keyboard and touch control. CSS follows system color changes, keeps tap targets at least 48 CSS pixels high at default font size and stacks rows on narrow screens. The unmodified source logo is framed with CSS. Only its rendered contrast changes in dark mode.
4. Only language and theme are kept in WebView localStorage under `strigis.preferences.v1`. Malformed or unavailable storage produces a localized warning. A successful write clears it. Dev-server and packaged origins may hold separate choices. Do not store credentials here.

## Storage and diagnostics

Append ordered SQL files to `src-tauri/migrations` and the list in `database.rs`. SQLite's user_version tracks the last successful migration in the same immediate transaction. Reject newer schemas. Migration 1 creates an empty settings table for future durable settings. Avoid dual writes when moving preferences into SQLite.

JSON events on stderr contain level, event and version only. The known events are storage.ready, storage.failed and startup.failed. Paths and database error details stay out of app events. OS and build tooling may emit their own diagnostics. No persistent log collection is configured.

## Future boundaries

Keep book identity separate from format and location. A future platform storage interface will handle Android content URIs and Windows paths. Independent format adapters will translate document positions into durable locators. A single active reader will own navigation while progress remains per book. Sync providers should receive only eligible reading data and metadata, with explicit conflict handling. See [the decision record](decisions/0001-foundation.md).
