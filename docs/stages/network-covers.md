# Network cover previews

2026-12-22 · branch `codex/network-book-covers` · based on beta.11

## Behavior

Opening a shelf with [network folders](../NETWORK_FOLDERS.md) can request artwork for visible online books. The shared jacket component observes visibility, coalesces requests by preferred file and runs up to two preview jobs at once. Leaving the viewport drops queued work. In-flight native requests can complete and populate the cache. Failure keeps the existing title card.

Native code resolves catalog IDs against the configured read-only source. It checks companion images first, then Nextcloud preview support, then embedded EPUB or CBZ artwork via a seekable range reader. The reader buffers at most 10 MiB and less than the full file size, with a limit of 64 reads. It stops starting reads after 30 seconds. Provider calls in progress may take longer. DAV requires matching partial responses. FTP uses restart offsets and SMB requires a seekable file handle. Transport buffering and Android provider caching are outside the app's control.

Generated JPEGs fit within 240 × 360 pixels and count against the existing cover limit. Network work runs outside the write transaction. The commit checks the preferred file, source, identity and revision and respects a concurrent manual cover. Previewing a book leaves its pending identity and reading state unchanged. Generated artwork does not retain an otherwise removable catalog entry. No schema, permission or dependency changes.

## Verification

- Rust formatting, Clippy and all 71 native tests including ignored cases passed. The loopback HTTPS fixture serves a Nextcloud image, a range-readable EPUB and a server ignoring ranges. Passive FTP checks the requested offset. The mapped SMB test covers CBZ, offline preview reuse, file replacement, ambiguous and matching companion files, and cleanup.
- Biome, Vue type checking, Vite build, 33 Vitest tests and 118 Edge scenarios across desktop and phone layouts passed. Browser tests use synthetic IPC. The queue test covers concurrency, deduplication, cancellation and stale responses.
- The Windows Tauri development build completed. The Android ARM64 Rust target passed a locked compile check.

## Limits

Only EPUB and CBZ support embedded extraction before opening. Other formats require a companion image or a server preview. Missing sizes, unsupported archive layouts, oversized images, restricted partial reads or offline sources can leave a title card. Startup checks do not detect changes to companion images alone. Use [Rescan](library-editor.md#manual-rescan) to reload cached online previews. Live Nextcloud, FTP and SMB servers and physical Android devices were not tested.
