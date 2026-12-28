# Network downloads and offline search

2026-12-23 · Windows x64 and Android ARM64

## User controls

Open **Settings → Storage and cache → Download manager** or use the Libraries overview menu. Book and folder downloads join a session queue. Jobs share the scan channel. Each job uses one to four workers and retries transient failures up to five times with increasing delays. Pause stops the active request. Resume skips completed books and transfers an interrupted file from the beginning. A running transfer can take time to reach a cancellation check. Closing the app discards manual jobs.

Transfer speed uses received bytes over elapsed time. Remaining time needs known sizes and is approximate, particularly after retries or skips. Direct OPDS acquisitions show progress separately. The platform connection indicator cannot guarantee that a given server is reachable. The Wi-Fi option restricts book downloads, including direct acquisitions. Metadata refreshes and previews can still use other connections.

Select **Keep offline** under **Edit library** to include indexed descendants of a network source and new files discovered on later scans. Use the three-dot menu on a subfolder to select just that branch. Pins survive restarts. Removing a pin stops future automatic selection and leaves existing copies eligible for cleanup. Review queued jobs separately. Preloading uses the preferred files of the next two or three numbered volumes in the same library and series. Missing series information prevents prediction.

## Device policy

An optional interval checks all folder libraries while the app is active. Suspended or closed apps do not start scheduled scans. Startup refresh preferences remain separate. The manager checks for due work on activation and every 15 seconds. Cleanup runs when idle after saving rules and approximately hourly. Zero disables each optional threshold. Cache limits apply to network book copies per library, excluding covers and imported OPDS books. A full cache stops new transfers. Lowering a limit or setting an expiry can remove older, unpinned copies with a known remote source. Local originals stay in place. Space checks sample the target volume before and during transfers and cannot reserve space against other writers.

## OPDS

Expand **Offline search** for a saved catalog and select **Update search index**. The app follows supported same-origin navigation, pagination and detail links. The snapshot contains searchable metadata and a hashed identity. It excludes credentials, acquisition links, cover data and book bytes. A successful update replaces the previous snapshot in a transaction. Cancellation, errors and limits preserve the prior index. Limits are 500 pages, 64 MiB of feed data and 50,000 entries per build. Searches read only the local database. Deleting a feed also deletes its index.

## Verification and follow-up

Native fixtures exercise SMB retry, Wi-Fi and free-space checks, cancellation, protected cache entries and OPDS rebuild failure. Unit tests cover series ordering and the queue. Browser tests exercise pinning, pause, resume, policy changes and unpinning on desktop and phone layouts. Live server performance, device sleep, Wi-Fi handover and concurrent large transfers on physical Android devices still need acceptance testing.
