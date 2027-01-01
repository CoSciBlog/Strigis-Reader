# Backup format v1 and recovery

Introduced in 0.1.0-alpha.8. The backup version, SQLite user_version, preferences version and product version advance independently.

## Create and verify a copy

1. Open **Settings → Backup and restore → Create backup**. Choose the destination and categories. Back up original files separately.
2. Select encryption for private data. Use a unique passphrase of 12–1,024 characters. Keep it outside Strigis. Losing it means losing access to this backup. The sync passphrase does not automatically protect backups.
3. Only enable **Include sync logins and sync encryption passphrases in this encrypted copy** when you trust the destination and need to transfer a login. This requires encryption and the sync category. The app never exports OPDS logins, platform keys, sealed blobs or the backup passphrase. [Network library folders](NETWORK_FOLDERS.md), their credentials and imported files are excluded even when sync login export is enabled. Reconnect these sources on a new device.
4. Save the copy. The app validates the archive and checks its encoded contents before writing. To test the medium, choose **Restore**, select the saved source and choose **Verify and preview**. Cancel after inspecting the date, format and library list. No data changes at preview.

An unencrypted backup is readable by anyone with access. Even without book files or credentials, it can disclose library names, reading patterns, excerpts, notes, account labels, server addresses and folder names. Never place tokens in server paths, names or user-authored text.

### Destinations

- **On this device** stores a BLOB in the private SQLite database. Keep 1–20 copies, initially five. Each new copy, including automatic recovery points, expires the oldest copies beyond the limit. Reducing the limit below the current count requires confirmation. Export a file before replacing data if you need to keep an older copy. Device loss, database loss and uninstall can also remove backups.
- **Local file** writes a new `.strigis` file through the Windows save dialog or Android document picker. Select the destination carefully. An Android document provider can itself be cloud-backed. Strigis does not manage or prune exported files. Interrupted writes can leave an invalid file. Create a fresh file and verify it before deleting an earlier copy.
- **Network folder** works with an authenticated Nextcloud or HTTPS WebDAV connection saved under **Settings → Cloud**, independently of sync. Choose a folder within the connection. When saving a backup, you can also create a new folder. To restore, select the folder containing the backup. The app uses `strigis-folder-backup-v1-plain.json` or `strigis-folder-backup-v1-vault.json` and the same conditional writes and verification as below. Use distinct folders for independent copies. A folder needs listing and read access, plus write access for creation. Stored FTP and SMB connections are unavailable for this action. Mounted shares may be accessible through the operating system file picker.
- **WebDAV** uses an enabled WebDAV or Nextcloud binding, its network policy and existing HTTPS directory. Manual actions affect one object per profile and protection mode, `strigis-backup-v1-<profile>-plain.json` or `strigis-backup-v1-<profile>-vault.json`. Entering a passphrase when restoring selects the encrypted object. Before overwriting, the client validates the current object using the same passphrase. Conditional creation or replacement and a subsequent byte comparison follow [the provider protocol](SYNC_PROTOCOL.md). A conflict, unreadable object or changed password requires review. Keep an independent file. Server-side versions and retention belong to the server. No scheduled uploads occur through backup.

## What travels

| Group | Stored data |
| --- | --- |
| settings | Interface language and start destination |
| appearance | Theme, accent, density, interface font size, contrast and motion |
| profiles | Portable reader settings, named profiles, controls, widgets and matching book layers |
| libraries | Name, recursive scanning and import preference. No directories, file references or Android grants |
| metadata | User metadata overrides. Rescan files for embedded metadata and art |
| favorites | Favorite records, collection names and membership |
| progress | Latest and furthest positions, status and reading anchors |
| bookmarks | Bookmarks with titles, notes, colors and any selected text |
| annotations | Highlights and notes, including selected passages |
| sessions | Completed sessions and history samples |
| statistics | Timing and movement samples and the daily goal. Aggregates are recalculated |
| sync | Disabled connection configuration. Separate optional encrypted login per binding |

No original or managed books, catalog feeds, artwork, imported font binaries, system voice identifiers, cache policy, diagnostic log, remote reconciliation state or device keys. Sessions, history and statistics can describe the same activity. A complete session takes precedence by identifier. Record totals include projections and can exceed the number of books or sessions.

## Restore and error recovery

1. Pick a source, enter the passphrase for an encrypted copy and preview it. Check the source and server before accepting private data. A checksum on plaintext cannot establish who made it.
2. Choose categories and map libraries. Exact library IDs are preselected. Otherwise choose a destination explicitly or skip it. The unmatched count refers to the original matching library. When changing destinations the app checks actual file matches again during restore. Each target can be used once.
3. Book records require the same content fingerprint and format. No path, title or approximate edition guessing. On a new device, add the same books first. Alternatively select library definitions and create empty libraries, add the files and run restore again against those libraries. Missing matches are skipped.
4. **Merge** adds missing records and preserves existing ones. Existing defaults, including current interface settings, take priority. **Replace matching records** applies backed-up values to the selected records and settings. For selected collections it also replaces membership on matching books and can remove empty collections absent from the backup. It leaves unrelated records and files in place. It cannot remove items added since the backup. A recovery point is saved before replacement. It is an unencrypted snapshot in the private local database and excludes credentials.
5. Check the summary and confirm. To transfer an encrypted sync login, opt in again when restoring. New bindings start disabled. Existing credentials stay in place and incompatible server bindings are skipped. Verify the destination and supply missing credentials before enabling. Existing active sync profiles can publish restored reading changes on their next run. Disable automatic sync first if you need time to review them.

An expired preview needs fresh verification. A database error, conflicting target, invalid record or failure to make the required safety copy rolls back the transaction. A successful replacement can be revisited by selecting its recovery point and restoring matching records. Recovery restores selected data. It cannot rewind the entire database. If the interface cannot persist preferences, free local space and reopen the app. A pending preference change is retried at startup. Never discard the original backup until you have checked the result.

## Encoding and validation

The outer UTF-8 JSON uses the [v1 envelope](SYNC_PROTOCOL.md). Its fields are `version` (1), `scheme`, `salt`, `nonce`, `data` and `digest`. Binary fields use standard padded Base64. The digest is SHA-256 in hexadecimal over the decoded data bytes. Limit the whole envelope to 16 MiB. The writer reserves 1,024 bytes below 12 MiB for the inner document.

- `plain` uses empty nonce and salt and contains UTF-8 JSON data. The digest detects accidental corruption only.
- `aes256gcm` uses PBKDF2-HMAC-SHA256 with 600,000 iterations, UTF-8 passphrase, random 16-byte salt, 32-byte key and fresh 12-byte nonce. AES-256-GCM appends the authentication tag to the ciphertext. Associated data is the exact ASCII string `strigis/1/aes256gcm/backup/v1`. The client checks authentication before parsing. See the [security decision](decisions/0007-catalogs-recovery.md).

The inner object has `kind` equal to `strigis-backup`, `version` equal to 1, `stamp` in UTC epoch milliseconds, a nonempty `categories` array, `common` for global records and `shelves` for library records. Each shelf has an id, name, optional definition, rows, optional config and optional login. Records use the [sync record schema](SYNC_PROTOCOL.md) with no tombstones. An authenticated login must match its disabled configuration. At most 2,000 shelves and 50,000 records are allowed. Large libraries can be split by category.

Version 1 is the first supported file schema in this codebase. Reject unknown versions including 0 and 2, unknown groups, malformed or oversized data, unverified credentials and null records. Retry with a compatible app version, a correct passphrase or a verified earlier copy. Never edit version numbers to force acceptance. Future importers must decode historical versions independently and migrate in memory before applying changes.


## Diagnostics separation

The beta keeps backup format v1. The developer switch, diagnostic events, support previews, connection history and generated cover byte counter stay on the device. A support ZIP cannot restore a library. Use a Strigis backup and keep the original files separately.
