# ADR 0008 · Local developer diagnostics

Accepted 2026-12-21 for 0.1.0-beta.1.

## Decision

Make diagnostic history a device preference in a separate app-data database. Keep basic version and consistency information available without recording events. Users enable monitoring in Settings → Advanced and developer options. Diagnostic settings stay out of preference transfer, backup and synchronization. Changing devices or restoring a backup must never silently turn monitoring on.

The Rust bridge accepts a closed command enum and fixed frontend signals. Policy lookup, configuration and viewing existing daily files work while monitoring is disabled. The trusted local UI can change that policy. The switch controls collection and provides no user authentication. The dashboard samples while visible at 1.25 second intervals with one request in flight. Incremental event polls use ascending identities, show newest first and render 40 entries per page. Narrow containers use a native section picker.

After beta.23 the same level filter and event allowlist feed one private log file per local calendar day. The viewer reads at most 8 KiB per page and validates the codes again. A separate local policy can prune expired files on startup, the first logged event of a new day, changing the retention period and listing files. Zero disables expiry. The setting does not change the rolling database entry count. Manual log deletion includes both stores. See [settings and logs](../stages/settings-and-logs.md).

## Measurements

| Display | Source and lifetime |
| --- | --- |
| Build and runtime | Cargo version, Android version code, Git short revision, build script timestamp, debug assertions, architecture, Tauri and SQLite versions. OS and WebView numbers are optional. Windows uses AnalyticsInfo and [Tauri webview_version](https://docs.rs/tauri/latest/tauri/fn.webview_version.html). Android reads the OS release and WebView provider. Capabilities identify compiled integrations. Permissions, voices and connectivity can still vary. |
| Startup | Monotonic time from native entry to a frontend animation-frame callback after loading the enabled policy. Includes initialization and IPC. Excludes process creation and earlier OS work. Enabling mid-session requires a restart for this sample. |
| Frame interval | Mean of 60 visible animation intervals on the performance panel. Repeat on demand. It measures callback scheduling. GPU rendering cost is unknown. |
| Reader | Live adapter details, layout, position, failures and render timing inside a book. On close the latest summary remains in memory without a title, file ID, anchor text or path. Text cache size counts encoded text. The display also reports canvas estimates where available. |
| Native operations | Scoped timers measure preparation, scans, sync and background work and track active tasks. Reader open and render durations are separate UI measurements. The latest completed sample replaces the previous one. |
| SQLite | Connections opened through the catalog factory while enabled use SQLITE_TRACE_PROFILE. Store count, latest and maximum duration and a list of up to 20 classified statements taking at least 50 ms. Never serialize SQL, bind values or query plans. Some statements round to zero. |
| Memory | Windows working set or Android process VmRSS. Other renderer processes are excluded. The storage view separates on-disk categories. |
| Synchronization | Reuse the provider's report, last clean success and most recent 40 operations per profile. Schema 7 labels new probes, identifies old successful probes and leaves unclassifiable old failures unknown. A connection test can replace the latest operation report. Network state is a local policy hint. A server check requires explicit action. |

Missing samples display as unavailable. Current timings are volatile. Disabling monitoring drops the in-memory measurements and reader summary and stops new diagnostic writes. Existing fixed application console codes and the sync protocol's operational history remain separate.

## Safety and failure handling

- A separate WAL journal stores a sequence, timestamp, severity and approved event code. The subsystem is derived on read. Reject unknown codes on both sides of storage. The default threshold is Info and the default retention is 500 entries. Configurable limits are 100–5,000. Evict old entries on insertion and retention changes. Deletion invalidates the prepared export. Previous exports remain under user control.
- The frontend reports error and unhandled rejection categories. Rust sanitizes native failures and attempts a nonblocking journal lock on panic. No stack, payload, title, raw OS error or promise rejection value enters the report. An OS kill, early startup error, locked journal, WebView termination or process abort can leave no event. A journal failure must not block reading.
- Read-only catalog checks count tables declared by compiled migrations and run SQLite integrity and foreign key checks in a snapshot. The user must confirm [PRAGMA optimize](https://www.sqlite.org/pragma.html#pragma_optimize). It acquires the writer guard. The interface accepts no arbitrary queries.
- Rebuild drops cached reader content and rerenders the current position. Reload drains position writes, closes the adapter and remounts one reader. A failed drain prevents reload. Sync refresh recomputes pending digests from local records. Only test, sync and retry request provider traffic from the panel. Conflict decisions stay in the account workflow.
- Reports are local. ZIP format 1 contains a single UTF-8 diagnostics.json with system, direct dependency versions, database summary and selected logs. Optional configuration covers diagnostic policy and cache limits. Recent includes at most ten events. Native code holds the exact reviewed JSON under an opaque ticket. A changed selection requires a new preview. Saving uses a picker with no native path argument from the WebView. Credentials, sync endpoints, account names and content records have no field in this format. See [the security review](../security_best_practices_report.md).

## Tradeoffs

Timing callbacks and local writes introduce overhead during monitoring. Keep comparison runs on the same settings. The narrow vocabulary limits root-cause analysis but allows support without transferring arbitrary user data. Debug uploads, process dumps, remote consoles and a SQL editor are outside this design.

## Beta.4 log files

Monitoring is available in normal release builds and defaults to off. A user can replace the selection with all entries matching the current filters across pages. Both JSON and text exports reselect the requested IDs from the local allowlisted journal and reject expired selections. Log files contain a build version, OS, CPU architecture and chronological rows with UTC times, level, subsystem and event code. Update access, integrity, check and download failures use fixed network codes. Cancellations are excluded. Filenames, credentials, response bodies and user content are never included. No persistent plaintext log is created until the user picks a destination.
