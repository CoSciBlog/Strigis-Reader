# Large scans and library creation

## Behavior

Choose **New library** while an existing scan runs. The picker, network browser, source validation and single or batch creation work independently of the active scan. Saved libraries appear before indexing. The application queues their initial scans behind startup refresh and manual jobs. A count shows how many libraries are waiting. Cancellation targets the current job. Cancelling startup skips the remaining startup refreshes and leaves newly added libraries queued.

The queue survives view changes within one session. After an application exit, the saved sources remain available for the next startup refresh or a manual rescan. A scan that stopped in a previous version needs another refresh. There is no stored cursor for partial scans.

## Safeguards

- Local traversal has no application file count cutoff. The relative folder budget is now 16 KiB, also used for network walks. OS and provider path rules can be stricter.
- Network traversal has no total entry cap. Each listing permits 50,000 entries. DAV and FTP responses allow 32 MiB. DAV parsing allows 1.5 million XML nodes. Recursion allows 128 levels and at most 100,000 pending directory paths. These bounds protect mobile memory and limit cyclic paths. Individual listings still need to fit in memory.
- A listing rejected for size or malformed directory data leaves the previous network snapshot and absent-file flags intact. Other sibling folders can still contribute new books. Authentication, transport and database failures can interrupt a source. The 256 MiB network file limit and format limits are unchanged.
- Creation uses a separate lock and independent library IDs. Maintenance still excludes both creation and scans. Index transactions acquire the SQLite write lock before reading rows they may update. The scanner and cancellation channel remain single-owner.

## Regression coverage

Synthetic tests cover a 10,000-entry DAV response above the old byte and node bounds, a network walk with more than 50,000 entries after an oversized sibling, preservation and later reconciliation, a deep local provider tree, concurrent creation, and blocked removal. Phone and desktop browser tests exercise queue order, startup cancellation, navigation and partial results. A physical Android device and the original Nextcloud instance remain untested. See the release report for final verification.
