# Strigis synchronization protocol v1

The client exchanges one bounded snapshot per explicitly linked profile. [ADR 0006](decisions/0006-sync.md) describes the provider interface and [the stage guide](stages/07-synchronization.md) covers setup. This format is independent of the local database schema.

## Destination and access

Use a generic HTTPS WebDAV collection URL or a Nextcloud installation root. Nextcloud appends `remote.php/webdav/` to that root. Append each nonempty remote folder segment as an encoded path segment. Reject traversal segments, URL credentials, queries and fragments. The folder must exist when sync runs. The folder picker can create one child with an explicit authenticated MKCOL request using the same collection URL as browsing. For Nextcloud the picker uses `remote.php/dav/files/<user>/`. Only HTTP 201 confirms creation. Supply credentials separately through Basic authentication. For Nextcloud use an app password. No redirect following, proxy discovery, custom CA configuration, HTTP fallback or certificate skip is provided.

New accounts use the internal v1 name `reading`. The two filenames remain `strigis-v1-<profile>-plain.json` and `strigis-v1-<profile>-vault.json`. Existing accounts retain their internal name for compatibility. A custom legacy name cannot be selected on a fresh install. To switch, sync the authoritative device first, then set up a new account in a separate folder on both devices. Changing the directory clears the local reconciliation base and rebinds the secret. No remote files are deleted.

Schema 13 pauses legacy accounts until saved for application-wide use. Only one app-wide destination can be enabled. A transfer considers all libraries, skips ambiguous file hashes, and applies collection memberships alongside the matching books. Empty collection names stay local. Indexed network books can match before download. No book bytes or covers are sent.

Automatic transfers are serialized and concurrent events coalesce. Startup, resume, opening and closing the reader, mark edits and each minute of visible reading trigger sync. Background and exit are best effort. Windows allows up to six seconds for checkpoint and sync. No periodic jobs are requested by new settings.

1. Test connection uses PROPFIND with Depth 0. This checks access. It cannot certify write permissions or conditional-write behavior.
2. GET returns a snapshot with a strong quoted ETag. Only a new client without a recorded generation may start from HTTP 404. Reject an invalid, missing, oversized or older previously acknowledged snapshot.
3. Compute a plan from local data, the server and the last acknowledged base. Skip network writes if nothing needs publishing. Use PUT with If-None-Match * for creation or If-Match with the fetched ETag for replacement.
4. GET again after a successful PUT or 409/412. Accept exactly the proposed bytes. A different result requires a fresh reconciliation. If a reply is lost after commit, a retry can observe the existing bytes without another write. Require server support for strong ETags, atomic conditional writes and read-after-write. A server ignoring preconditions is unsafe.
5. Check cancellation, then compare the local source again inside an immediate transaction. Apply downloads, base changes and queue removal together. On local divergence, retry against fresh snapshots. WebView preferences are deferred until the next serialized preferences match the expected digest. A crash before local acknowledgement leaves the remote object available for the next run.

Each HTTP request has up to three attempts with waits of 0.5 and 1 second for transport failures, timeouts and HTTP 408, 429, 500, 502, 503 or 504. New settings use a 30-second timeout per attempt. Cancellation is cooperative between record comparisons, requests, read chunks and during backoff. An in-flight blocking call or key derivation can take time to return. Previously committed data is reconciled on the next run.

## Wire format

The outer UTF-8 JSON object has six fields. All binary values use standard padded Base64 except the hexadecimal digest.

| Field | Rule |
| --- | --- |
| version | Integer 1 |
| scheme | plain or aes256gcm, must agree with the binding |
| salt | Empty for plain, otherwise 16 random bytes |
| nonce | Empty for plain, otherwise 12 random bytes |
| data | Plain UTF-8 document bytes or ciphertext with the 16-byte authentication tag appended |
| digest | Lowercase SHA-256 of decoded data, including any tag. Detects accidental damage |

The inner JSON document has `version` 1, `profile`, nonnegative integer `generation` and a `records` object keyed by category and stable ID separated by a colon. Reject duplicate record keys, unsupported versions and mismatched profiles. Limit the envelope to 16 MiB, the outgoing document to 12 MiB minus 1 KiB, records to 50,000 and individual live payloads to 512 KiB before category-specific limits. Each change set increments generation once.

Each record carries `device` (32 hexadecimal characters from the installation), `rev` (positive integer), `modified` (Unix milliseconds), `book` (identity or null) and `data` (typed payload or null for deletion). New revisions start at 1. An accepted edit increments the server revision for that key. Timestamps for fields without local edit times represent observation time. No timestamp alone decides causality.

## Identity and category scope

**Update every device before syncing.** The inner v1 document can now include an optional `books` object. Clients through beta.43 reject unknown fields. Updated clients can read older snapshots and fill missing names when an exact match is available, even without edits to reading records.

Each book identity has a stable `fingerprint`, a `format` and hashed `work` and `identifier` hints. For a known file the initial key is the full file SHA-256. App-wide sync adds one index entry per eligible address with live data. The entry contains a base file name (`name`), positive byte `size`, SHA-256 of the relative parent folder (`folder`, backslashes converted to slashes and outer slashes stripped), and the verified SHA-256 (`content`, initially null for an unverified listing). Hash inputs use UTF-8. A listing created before download uses SHA-256 of `strigis/listing/1/<folder hash>/<decimal size>/<name>` as its key. Its address stays stable as the content digest becomes available. Hints already published stay with tombstones to deliver deletions. The sync file never carries source roots, credentials, absolute paths or local book IDs. File names are visible to the storage provider in plain mode and folder hashes can be guessed. Use encrypted sync for private records.

Match a unique content digest and format first. When a content digest is unavailable, match a unique listing by exact name, parent hash, byte size and format. Keep the local file pending until download and check known remote content against the actual bytes at that time. A listing match is provisional. Different verified digests do not match by name. Metadata similarity only ranks candidates. Manual links associate one remote address with one selected, same-format local file. Verify equivalent text, chapter structure or page order before confirming. Recreate the binding to clear manual associations. Two live editions cannot silently occupy one local progress or book-level slot.

For unmatched entries, the local profile stores a read-only preview of enabled progress and annotation categories from the last successful sync. The preview does not create library books or upload edits. Scanning the corresponding source and syncing again can apply those records. See [online reading data](stages/online-reading-data.md).

| Category | ID and payload |
| --- | --- |
| progress | File fingerprint. Latest anchor, section, adapter, fraction, dates, status and furthest anchor with its file fingerprint |
| bookmarks | Mark UUID. Bookmark anchor, title, body, color and any selected text, even when highlights are disabled |
| highlights | Mark UUID. Highlight anchor, selected quotation, color and associated fields |
| notes | Mark UUID. Standalone notes and passage annotations with anchor, title, body, quote and color |
| sessions | Session UUID. Finalized intervals including origin, mode, state, anchors, active duration, words and pages |
| statistics | Session UUID. Time, mode, state and movement estimates without anchors. Compute aggregate totals locally |
| history | Session UUID. Time, mode and state without anchors or movement estimates |
| goals | global. Daily target in minutes |
| profiles | global for named, format and global styles, controls and widgets. File fingerprint for each book layer. Exclude voice IDs and font bytes |
| settings | global. Language choice and initial screen |
| appearance | global. Theme, accent, density, font size, reduced motion and contrast |
| metadata | File fingerprint. Manually stored overrides including custom fields |
| collections | File fingerprint for sorted membership names. Legacy library-wide names are preserved remotely and ignored in app-wide mode |
| favorites | File fingerprint. Boolean true or a tombstone |

New accounts start disabled with progress, bookmarks and highlights selected. Each toggle governs its own projection. Full sessions inherently contribute to both statistics and history. Detailed sessions take precedence over separate samples with the same UUID. History-only samples do not count as statistics. Removing a category stops new changes for it. Previously stored server records remain in the snapshot. Write-back preserves other categories. The engine never selects original file bytes, source paths, private import copies, cover blobs, search terms or credentials. Annotations may contain selected text and users may type sensitive data into fields. Inspect categories before enabling a profile.

## Conflict and failure behavior

- Keep per-key acknowledged revision, digest of canonically key-sorted JSON data, deletion flag and identity. Build a durable queue of changed keys and digests on account refresh or a requested run. Recompute from persisted source records after edits or restart. A separate requested flag retains deferred runs, including downloads with no local changes.
- Equal values converge without another write. A unilateral change travels to the unchanged peer. A missing previously acknowledged live local record with an available matching edition generates a tombstone. An absent edition alone never implies deletion. Retain tombstones. A missing known remote key, reduced revision or altered data at a known revision fails closed.
- Independent changes to one key require review. Keep local, keep remote or merge when offered. Bind decisions to both data digests and the remote revision. A stale decision requires new review. Distinct UUIDs stay separate. A delete versus edit cannot be merged.
- For progress, suggest the most recent last-read value, using modification time if necessary. A merge keeps that position and the highest recorded furthest point. Clock skew may mislead this suggestion. Choose explicitly if clocks differ. Compatible collections use set union. Compatible marks with matching title, quote, anchor and color join both bodies within the length limit.
- Responses and failures persist as fixed result codes, numeric HTTP status, retry count, elapsed milliseconds, record counts and snapshot size. Keep the last 40 events per account. Logs exclude headers, URLs, credentials, titles, note text and payloads. Conflict metadata lives separately. Removing the profile clears its queue, credentials, base, choices and local log. It leaves local library records and remote files intact.

## Encryption and recovery

For encrypted mode, use a separate passphrase of 12–1,024 characters. Feed its exact UTF-8 bytes to PBKDF2-HMAC-SHA256 with 600,000 iterations and a fresh random salt. The 32-byte result keys AES-256-GCM. Generate a new nonce on each write. Authenticate the exact UTF-8 string `strigis/1/aes256gcm/<profile>` as associated data. Use ring for randomness, derivation and authenticated encryption. Check the mode, digest and authentication tag before parsing or applying the document. The iteration choice follows the [OWASP PBKDF2 guidance](https://cheatsheetseries.owasp.org/cheatsheets/Password_Storage_Cheat_Sheet.html). Future changes to these parameters require a new protocol version.

Encryption protects reading records against disclosure and unnoticed modification by storage providers without the passphrase. The server still sees credentials used for access, the directory, profile name, encryption mode, timing, sizes and traffic. Offline guessing remains possible. Use a unique high-entropy passphrase. The plaintext checksum is unkeyed. Anyone controlling unencrypted storage can read and replace its contents. Even encrypted storage can be deleted, withheld or replayed. A retained local base catches some rollbacks. A fresh device cannot establish freshness independently. Compromised devices, code running under the same user, memory inspection and local reading databases are outside the encryption boundary. No key escrow, passphrase reset, hardware-backed key guarantee or remote wipe is available.

To restore on another device, import the same books, configure the same destination, encryption mode and exact passphrase, then sync and review. A new server app password restores access only. If the device vault is invalidated, remove the binding and enter credentials again. If the passphrase is wrong, correct it in account settings. The client cannot recover a lost passphrase. If local data remains available, preserve it and create a **new sync folder** with a new passphrase. Keep the old snapshot until recovery is settled. Do not mix modes to repair corruption. If the server regresses or loses data, suspend automatic runs, preserve local data and server versions, and restore the last valid snapshot or start in a separate folder.
