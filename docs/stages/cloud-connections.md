# Shared Cloud connections

2026-12-22 · Development after beta.9 · Schema 11

## Behavior

Open **Cloud** in the sidebar or the phone drawer. Add, check, rename or remove a Nextcloud, HTTPS WebDAV, passive FTP or SMB connection. Each library chooses a folder beneath the selected root. A shared connection stays available until its last library folder is disconnected and the user confirms removal. Existing independent network folders keep their previous behavior.

An authenticated DAV login can initialize a separate synchronization account. This is an explicit choice. Connection creation alone schedules no transfers. See [network folder setup](../NETWORK_FOLDERS.md) for provider requirements and removal behavior.

[Desktop](../screenshots/cloud-desktop.png) · [Phone](../screenshots/cloud-phone.png) · Synthetic connections

## Creating a destination

Use **New folder** when selecting a sync path or creating a backup on an authenticated Nextcloud or HTTPS WebDAV connection. **Create folder** writes one child to the server and opens it. **Use selection** accepts a sync path in the form. Canceling the selection leaves the remote folder in place. Restore and library browsing have no folder creation command.

The app validates one name and the 512-byte DAV destination path limit. A saved connection includes its configured base path. The server must grant write access. A duplicate, a missing parent or a server refusal leaves the form available for correction. Direct OneDrive, Dropbox and Google Drive library grants remain read-only.

For this addition, 103 native tests, 67 frontend unit tests and 20 targeted desktop and phone browser tests passed. The local HTTPS fixture covered Nextcloud and WebDAV paths, duplicate names, denied writes and missing parents. Browser tests used simulated native requests. A live cloud account and a physical Android device were not tested.

## Original verification

- Formatting, Biome, Vue type checking, the frontend production build and 30 Vitest tests passed.
- All 106 Edge cases passed at desktop and phone widths, using synthetic data and mocked native requests. Tests include failed authentication, provider switching, FTP consent, renaming, confirmed removal, use in new and existing libraries and explicit sync setup.
- Rust formatting, Clippy and 68 native tests passed, including opt-in tests. Mapped SMB storage exercises reuse at different depths, blocked removal, refresh and disconnection without fetching books. Tests also cover vault identity, saved roots and DAV sync destination selection.
- The Windows x64 test build and Android ARM64 cargo check passed. The frontend build retains the Vite warnings about large chunks and stream compatibility.

## Limits

Back up a closed profile before migration. Beta.9 cannot open a schema 11 database. Connections are local to this device and excluded from backups. A new endpoint or login requires a new connection. Test real servers, Android network permission and the SMB document picker on a physical device before distribution.
