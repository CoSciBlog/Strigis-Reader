# ADR 0009 · Read-only library folders

Accepted for the beta.3 development branch on 2026-12-21.

## Context

Readers want to select a directory on several kinds of servers, combine it with local sources, reconnect on demand and open books offline. The sync provider operates on a single mutable object. The library needs directory enumeration and read access without remote writes.

## Original decision (beta.3)

Use the native `network::Folder` trait with `root`, `list` and `fetch`. `Config::open` validates the provider, account and starting directory. The UI can browse child names and supported-file counts. Each save revalidates the directory. Only the native scanner receives file locators. The scanner controls recursion, cancellation, limits, hashing, temporary storage, metadata validation and per-file transactions. The reader opens the managed copy.

- Nextcloud and WebDAV share a DAV adapter and the existing HTTPS client policy with redirects disabled. Parse bounded multistatus documents, require the parent collection, validate single children and rebuild URLs from their decoded names. Never pass an arbitrary response URL to the client.
- Use suppaftp with passive binary transfers. Pin the data host to the control peer. Require an explicit cleartext choice. Skip non-file and non-directory MLSD entries. No active mode or remote writes.
- Use Windows UNC shares and persisted Android document trees. This delegates account handling to the OS or provider. It avoids embedding a second SMB authentication stack. The evaluated Rust smb 0.13 client exceeded the project's Rust 1.92 toolchain and introduced an unresolved dependency advisory. Android needs a tree-capable provider. A live share and physical device remain acceptance items.
- Schema 8 stores an encrypted connection bound to the source ID and library ID using the platform vault. Only the provider and display label are needed for listing. The source locator is a digest for duplicate detection. Relative revision hints use a network prefix and cannot reach the reader. Disconnect removes those hints and the sealed connection while retaining an archived source for managed references. Removing a library cascades to its connection records.
- Protect catalog metadata and imported copies as private profile data. The vault covers connection details. Display labels, folder names, metadata and local copies remain accessible to the profile owner. OS grants and saved OS logins have a separate lifecycle.

## Consequences

Refresh is an explicit import. It consumes disk space and preserves old copies after a remote deletion or change. No server writer, file mirroring, account synchronization or arbitrary extensions are introduced. A future OAuth provider can map its opaque folder IDs and paginated responses to this interface. See [extension contracts](../EXTENSIONS.md) and [operating limits](../NETWORK_FOLDERS.md).

## Amendment for beta.5

Schema 9 promotes active network hints to remote references. A scan only indexes directory entries. A provisional file has a device-local ID and a filename-derived title. The native reader resolves each component from the configured root, streams a bounded download to a private temporary file, hashes it and validates it before publishing the cached copy. On first open, update the existing book and edition in place. Preserve overrides. Cached bytes are addressed by SHA-256 in the local network-cache directory. A verified handle can be reused without duplicating the file on every read. Never treat a server-provided filename as a cache path.

Preserve distinct book IDs when two paths have matching bytes. They can share cache storage. Only canonical content hashes participate in reading sync and backup matching. Entries that have never been opened and additional paths with duplicate content remain device-local. A provider with missing size and revision metadata cannot reliably signal changes during a listing.

Automatic eviction defaults to off and runs only after a local Finished action commits. Remove only references with a connected, available remote counterpart. Keep bytes while any other cache reference exists. Existing managed imports are independent. If deletion fails, the reading status remains committed and the app reports the cleanup error. See [network folder behavior](../NETWORK_FOLDERS.md).
