# Stage 7 · Synchronization

2026-12-21 · 0.1.0-alpha.7 · build 7 · codex/webdav-sync

Reviewed the project rules, previous reports, catalog, reader, exports and reading data model at clean revision 4f51ba1. Implemented the stage 7 brief in `57a57ac6e7e8`. See [the architecture decision](../decisions/0006-sync.md), [wire format and recovery](../SYNC_PROTOCOL.md) and [feature matrix](../FEATURE_MATRIX.md).

## Connect two devices

1. Add your own books to a local library on each device. Locations can differ. The app can match identical file contents. Sync never supplies missing book files.
2. Create a private remote folder. In **Synchronization → Add account**, enter a display name, provider, server, existing folder, profile name and local library. For WebDAV enter the HTTPS collection endpoint. For Nextcloud use the installation root, including its subfolder, and generate an app password in the account security settings. Enter the username and password in their separate fields. Keep secrets out of addresses and display names.
3. Choose plain or encrypted mode before saving. In plain mode the server can read all synchronized fields. In encrypted mode store the separate passphrase somewhere safe. The client cannot recover it for you. Repeat the same mode, name, folder and passphrase on both devices. A lost server password and a lost encryption passphrase have different [recovery procedures](../SYNC_PROTOCOL.md#encryption-and-recovery).
4. Save with synchronization disabled. **Test connection** checks access to the collection. Edit the account to enable transfers. The default selection shares progress and bookmarks including bookmark notes. Review all 14 switches before enabling more. Full sessions include data used in both history and statistics. Disable unwanted categories on every device. Turning a category off leaves existing remote data in place.
5. Choose **Sync now** on the first device, then on the second. Inspect pending changes, the last successful run and **Sync diagnostics and log**. No new profile requires an automatic schedule. Configure startup, resume, reader close, Wi-Fi only, mobile data or an interval from 15 to 1,440 minutes as desired. Zero disables intervals. A requested run blocked by network policy or a transient error can retry on startup, resume or reconnection.
6. Review divergent changes. Compare local and remote summaries. Use **Keep local**, **Keep remote** or **Merge** where offered, then sync again. Check the last-read suggestion if device clocks differ. Import an unmatched file, or confirm a same-format manual association only after verifying equivalent layout and text. Similar metadata alone does not establish equivalence.
7. For separate accounts use separate libraries and profile destinations. One binding can own each device-wide category. Remove an account to forget its local secrets and queue. Remote snapshots, local reading data and originals remain. Changing a destination or encryption mode requires a new binding.

## Verification

- Ran `pnpm format`, `pnpm lint`, `pnpm test`, `pnpm build` including Vue TypeScript checks, and `pnpm e2e --workers=3`. All 24 Vitest and 56 Edge Playwright cases passed. The browser suite exercised 28 scenarios in both desktop and phone layouts with mock native IPC. Reviewed captures of both conflict screens.
- Ran Cargo formatting and its check, locked all-target Clippy with warnings denied, locked tests and the separately enabled [loopback HTTPS fixture](../TESTING.md#synchronization). All 32 ordinary Rust tests and the additional HTTPS test passed. Total across suites was **113 passed**.
- Validated two databases with different identifiers and paths, encrypted transfers, wrong passphrases, interrupted writes, stale decisions, clock skew, duplicates, tombstones, corrupt or missing remote files, grouped formats, explicit matching, category separation, deferred settings and DPAPI account isolation. A synthetic TXT file stayed unchanged. The decoded snapshot excluded the source name, original bytes and Base64 content. Separate checks excluded private paths and cover data.
- The HTTPS run used a generated certificate and credentials. It caught the transport's wrapped certificate errors and initial rejection of PROPFIND. The corrected test verified certificate rejection, 401, depth-zero probing, 503 backoff, dropped response after commit, conditional recovery and stale ETag rejection. Production trust settings remained unchanged.
- Installed an x86_64 debug build over stage 6 on a dedicated Android API 36 emulator with synthetic books. The encrypted account showed eight pending changes. Verified Android Keystore reuse across app upgrades, interval edits, retry logging and foreground cancellation against an unreachable loopback endpoint. Observed the registered JobScheduler service, forced a run and inspected the resulting sanitized retry events. Fixed a refresh race with a new periodic job and verified the edited profile after rescheduling. Removed the test account and confirmed job removal. Removed the debugging forward and stopped the emulator.
- Built the artifacts below using `pnpm windows` and `pnpm android`. Windows UI Automation verified the German cloud account screen, library creation control, history export, statistics, goal form, reader settings, local voice controls, database check, build revision and schema 5. APK inspection verified version code 7, minimum API 30, target 37, ARM64 only, the implementation revision, storage and reader plugins, CloudJob, JNI entry point and APK Signature Scheme v2 debug signature.
- Refreshed the [dependency inventory](../dependencies.csv) with `python scripts/inventory.py`. The run recorded 673 packages and printed no advisory IDs. See [toolchain and setup](../BUILD.md) and [third-party notices](../../THIRD_PARTY_NOTICES.md). Vite continues to warn about sax stream compatibility and the PDF chunk size. Windows printed linker output. Android reported Java and Gradle deprecations and used Tauri's copy fallback for the native library.

## Debug artifacts

| Ignored file | SHA-256 |
| --- | --- |
| src-tauri/target/debug/strigis-reader.exe | EBC862B043FEE87819BAACB8EF8D477A7AEDFA806EB9EB444D5EA90F7076BFEC |
| src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk | 7270E905FD732BFFE78EE972C33B3428DC4FE18C0DBB205355FD474A1083EBBE |

## Remaining limits

- No live Nextcloud instance, external WebDAV account or physical ARM64 device was used. Nextcloud URL construction and the shared DAV transport were tested separately. Validate both installed clients against the intended server before relying on it. Servers need publicly trusted HTTPS, strong ETags and correct conditional writes. The connection test alone does not establish these properties.
- Snapshot size, retained tombstones and the count of synchronized records bound library capacity. There is no remote pruning, recovery escrow or background Windows service. Android jobs are best effort and interface preferences require the app to run. Physical network transitions, OEM battery policies, cold starts and reboot behavior need device testing.
- Local positions remain one per work. Distinct live records targeting a single slot can require separating editions or resolving the source data. Manual matching does not translate anchors between editions. Conflict summaries omit note text. Plain profiles trust the storage provider. Keep independent copies of important data.
- The upgrade to schema 5 is forward-only. No push, tags, publication, OPDS, general backup or future provider implementation. Stage 8 remains a proposal pending its own brief.
