# ADR 0005 · Offline reading data

Accepted for 0.1.0-alpha.6. This decision covers local data and the contract a future synchronization implementation must respect. No provider, network queue or automatic upload is enabled.

## Source of truth

Use the existing private SQLite database. Schema 4 extends schema 3 in the same migration transaction. A random 128-bit identifier distinguishes this database installation without a hardware identifier. Reading timestamps are UTC Unix milliseconds. The migration converts the previous progress timestamps from seconds and seeds the furthest locator from the saved one. Where an old record lacks a section ordinal or adapter name, the anchor and format are retained. The next reader checkpoint supplies the adapter and ordinal. Old positions count as started books. No duration is inferred from them.

The reader owns one validated book and file pair. Each checkpoint updates the session and the work's position in one immediate transaction. The database derives the edition from that file. Progress includes a section key, UTF-16 offset, scroll ratio, zero-based section or page, fraction, adapter, file, edition, last read, last update, device, status and revision. The separate maximum retains its own file and anchor. A higher fraction replaces that maximum. Switching formats starts at the beginning unless the latest position belongs to that file. A bookmark in another format remains available for editing and tells the reader to open that format.

The latest position follows intentional backtracking. The maximum is approximate across editions, unequal chapters and changes from the previous page-based calculation. Reflow positions use word offset within equally weighted sections when text is available. Fixed pages use page or spread coverage. Completion is an explicit status. Reaching the final page or opening a short book does not prove completion. Opening an unread book moves it to reading. Re-reading retains the prior completion. Reset removes the progress row, including its start and completion flags. Existing sessions and notes survive.

## Session boundaries and replay

A session is a contiguous interval in one mode. The WebView assigns a random UUID and sends cumulative measurements with increasing revisions. It saves on start, after 300 ms of quiet navigation, at most roughly every three seconds during continuous rapid playback, and every 15 seconds while active. A mode change, background transition or reader close ends the interval. A new foreground interval has a new ID. Normal Windows close waits up to six seconds for the reader queue. A missed shutdown callback or crash leaves the last committed sample. Startup labels it interrupted without adding elapsed downtime.

A foreground timer checks wall and monotonic clocks. A gap above 30 seconds, backward time or a difference above three seconds ends the interval at its last observation. After two minutes without interaction or a playback cue the clock stops. The idle grace period can include time spent away and can undercount a long page. Session duration measures foreground engagement under this rule. It cannot establish attention.

A repeated checkpoint, older revision, different origin for an existing ID, closed session or deleted ID cannot add more time. One database retry uses the original revision. Session time is never added to a persisted aggregate. For dashboards, keep the highest revision per ID and take the union of active intervals before allocating milliseconds to local civil days. Simultaneous devices can contribute separate session counts. The displayed average divides unique time by distinct sessions. Time-zone changes regroup dates. Weeks start on Monday. A streak continues through yesterday until today ends.

Words count small positive movement within one text section. Fixed pages count adjacent forward turns after at least a second. Overlaps prorate movement. Speed uses text intervals with observed movement and at least ten seconds in total. Page speed uses a separate denominator of at least ten seconds from sessions with observed fixed-layout turns. Active days require positive elapsed time. The daily average divides union time by active days. The year and month views clip sessions to local calendar boundaries and prorate movement. Book rankings merge intervals separately per book, so overlapping devices can make the sum of book times greater than overall time. These are estimates. Skips, reflow, automatic playback and scripts without space-separated words affect them.

## Marks and privacy

Page bookmarks and standalone notes keep a point. Selection bookmarks, highlights and text annotations add a quote of up to 4,096 UTF-16 code units within one section. Block boundaries use one newline. Compare the quote at the offset before jumping or painting. A mismatch retains the record and reports the unavailable passage. Reader-created ranges use the CSS Custom Highlight API where present. Older engines use non-interactive rectangles behind the original text. A separate highlight takes precedence over a bookmark on the same range. The DOM never mounts saved HTML. Body and title limits are 12,000 and 180 characters. The database compares revisions for edits and deletes.

Removal creates a marker with entity type, ID, incremented revision, device and time, including on library cascades. Resetting progress allows a new row at a revision above the marker. History deletion removes session payloads and dates used by statistics. It keeps book positions, status, marks and the goal. SQLite deletion is logical. No secure erasure of disk pages, backups or user-created exports is promised.

A future provider must match works and files before interpreting local IDs, compare marker and record revisions, preserve divergent copies and surface concurrent edits. Revisions on independent devices alone do not establish causal order. A valid latest position and a furthest point serve separate purposes. Equal-revision conflicts require resolution before aggregation. Send only authorized record types. Never send source files, storage references or calculated totals.

## Local export version 1

The current library and book filters apply. Choose one dataset. The app writes UTF-8 through a native Windows save dialog or Android Create Document. Select local storage for offline use. The OS may also offer a user-configured remote provider. The app has no automatic upload. The native write limit is 64 MiB. The snapshot and export are built in memory. Filter large histories to reduce memory use.

| Dataset | Fields |
| --- | --- |
| statistics | total, today, week, month, year and average in milliseconds, days keyed by local YYYY-MM-DD, timeZone, goal in minutes, streak in days, distinct started, completed and current books, sessions, estimated words, pages and wpm, activeDays, activeBooks, dailyAverage in milliseconds per active day, secondsPerPage and pagesPerHour |
| history | session id, book, file, title, mode, state, started, ended, active milliseconds, initial and final anchors, estimated words and pages, revision, device and updated |
| marks | id, book, file, bookTitle, kind, title, body, quote, color, anchor, revision, device and updated |

JSON has version, dataset and rows. Statistics use one summary row. CSV has quoted comma-separated columns, doubled quotes, CRLF rows and JSON in anchor cells. Statistics CSV uses metric and value with a row per date. Text with a spreadsheet formula prefix is apostrophe-prefixed in CSV. JSON retains the exact text. Markdown is available for marks and uses indented literal text under kind headings. Treat these files as private. They are readable exports without encryption, source paths or book binaries. There is no import or restoration flow.
