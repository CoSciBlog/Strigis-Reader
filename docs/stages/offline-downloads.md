# Offline downloads from the library

## Behavior

The [network folder guide](../NETWORK_FOLDERS.md) describes the English and German book, details and folder actions. A book download uses the preferred format. Folder downloads operate on a snapshot of the entire indexed subtree in the selected source. Search, filters and pagination do not narrow it. The confirmation shows the number of pending files and the known size, flagging unknown sizes. The app skips files that are already available locally.

One download can queue behind a refresh or scan. Queued work can be cancelled separately. An active transfer shares the existing progress and cancellation channel. The app keeps completed copies and reports added, skipped and failed files. A bad book can be skipped. A connection or storage failure stops the batch to avoid repeated failed requests. Retry the folder to pick up remaining files.

## Implementation and privacy

The UI sends library, book and file IDs. Native code verifies membership and resolves each remote entry through its configured source. Grouping by folder allows consecutive requests to reuse a provider and one directory listing. The same size, revision, fingerprint, format and content checks apply as when opening a book. A temporary file becomes a private cache entry after validation. The download does not open a reading session or record reading progress. Diagnostic events omit paths, filenames and credentials.

## Limits

- Keep the app open. The queue is in memory. An active provider call can take time to return after cancellation.
- Repeat the folder action to include files indexed after confirmation. The selection is not a permanent synchronization rule.
- The existing 256 MiB per-file ceiling, format limits and optional cleanup when marking books finished still apply. The displayed total excludes unknown sizes and does not guarantee available disk space.
- Live Nextcloud, WebDAV, FTP and SMB tests and physical Android device checks remain outstanding.

## Verification

- Biome, Vue type checking and the production web build passed. All 45 Vitest tests passed, including source boundaries, nested paths and unknown sizes.
- All 178 Playwright cases passed in desktop and phone layouts. A subsequent run of all 26 network cases also passed, including two new active cancellation checks. Browser tests use a simulated native bridge.
- Rust formatting and Clippy passed. All 84 native tests passed with ignored cases included. System folder fixtures exercise cancellation, offline reopening with a saved position, duplicate requests, invalid book and file pairs, and damaged input.
- The Windows debug build passed and the executable was verified as x64. No user library was opened for testing.
- The Android debug APK built for arm64-v8a. APK Signature Scheme v2 verification passed. Package inspection confirmed API 30 minimum and API 37 target. It uses the debug signing identity and cannot update a release-signed installation.
- Build warnings included large web chunks, Windows linker output, symlink fallback to a copy, deprecated Java 8 source and target options, and Gradle deprecations.
