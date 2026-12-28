# Reading data without a book download

Update all clients before the first sync. Sync the device with existing reading data first. On the other device, scan the same network folder and sync again. Open **Book information** for the reading position and expand **Bookmarks and notes** for bookmarks, highlights and notes. Opening the reader still requires the book. Sync itself reads the catalog and exchanges reading data only.

Without a matching catalog entry, review the file name, progress and saved marks in **Settings → Sync**. Scan the source or use **Match edition** to choose an equivalent entry. Library and source labels help distinguish local candidates. Only the name, size and folder hash accompany content identification in the [sync index](../SYNC_PROTOCOL.md#identity-and-category-scope).

## Limits

The folder is relative to the scanned source. Different roots, unknown sizes, duplicate entries or changed names may require a manual match or a verified file. Identical listings on unrelated servers can look alike until the file is checked. A first download with an unexpected digest is rejected. Manual edition links require user judgment. Selective backups keep their previous verified-file rules.

## Verification

Local tests use synthetic catalogs and snapshots. They cover progress, marks, first download, ambiguous paths, different verified contents, legacy snapshots, deletions and a device with no library. Browser tests exercise both book information and unmatched previews on desktop and phone layouts. Live multi-device sync and physical Android testing remain open.

On 2026-12-28, 109 Rust tests including loopback WebDAV and scale tests, 67 frontend unit tests and 267 browser cases passed. The phone project skipped one desktop resize case. Clippy, frontend lint, type checking, the frontend build and a Windows debug build passed.
