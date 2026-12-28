# Large scans and library creation

## Behavior

Choose **New library** while an existing scan runs. The picker, network browser, source validation and single or batch creation work independently of the active scan. Saved libraries appear before indexing. The application queues their initial scans behind startup refresh and manual jobs. A count shows how many libraries are waiting. Cancellation targets the current job. Cancelling startup skips the remaining startup refreshes and leaves newly added libraries queued.

The queue survives view changes within one session. After an application exit, the saved sources remain available for the next startup refresh or a manual rescan. A scan that stopped in a previous version needs another refresh. There is no stored cursor for partial scans.

## Using the shelf during a scan

The overview and individual three-dot menus stay available during startup, manual and queued scans. Open a library, change its name or settings, edit metadata, set favorites or manage collections while scanning. Changes to source options apply the next time the scanner opens that library. Finishing a scan leaves an open menu in place.

Additional rescans, file and folder imports, network folder connections and relinking use the same queue. File pickers open when their job reaches the front. Notifications show waiting scans and report background failures. After a webview reload, the queue waits for a detected native job to finish.

Removing a library or disconnecting a source still needs exclusive access. If the scanner is active, retry the removal after it finishes. The app never schedules a deletion for later.

## Safeguards

- Local traversal has no application file count cutoff. The relative folder budget is now 16 KiB, also used for network walks. OS and provider path rules can be stricter.
- Network traversal has no total entry cap. Each listing permits 50,000 entries. DAV and FTP responses allow 32 MiB. DAV parsing allows 1.5 million XML nodes. Recursion allows 128 levels and at most 100,000 pending directory paths. These bounds protect mobile memory and limit cyclic paths. Individual listings still need to fit in memory.
- A listing rejected for size or malformed directory data leaves the previous network snapshot and absent-file flags intact. Other sibling folders can still contribute new books. Authentication, transport and database failures can interrupt a source. The 256 MiB network file limit and format limits are unchanged.
- Creation and shelf edits share a lock separate from the scanner. Maintenance excludes both edits and scans. Index and collection assignment transactions acquire the SQLite write lock before reading rows they may update. The scanner and cancellation channel remain single-owner.

## Regression coverage

The startup and overview browser tests hold a scan open while using both menus, editing a library and enqueuing more work. A reload scenario checks that queued work waits for a recovered job. The native network test pauses a provider listing, saves a library rename and favorite, and checks that removal stays protected.

Synthetic tests cover a 10,000-entry DAV response above the old byte and node bounds, a network walk with more than 50,000 entries after an oversized sibling, preservation and later reconciliation, a deep local provider tree, concurrent creation, and blocked removal. Phone and desktop browser tests exercise queue order, startup cancellation, navigation and partial results. A physical Android device and the original Nextcloud instance remain untested. See the release report for final verification.
