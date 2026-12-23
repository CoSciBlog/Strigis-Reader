# Reading statistics

## Using the reports

- On Home, scroll the statistics row horizontally to see inventory, activity, completions, time and available pace measurements. The heading opens Statistics.
- Choose a library or book in Statistics. The annual chart opens on the latest year with reading time. Select a month to inspect that period and move the calendar to it. Select the same month again or choose **Full year** to return to the annual totals.
- The ranking lists books by active time in the selected period. Open a cover to inspect the book. Artwork uses available local thumbnails only. A book without a thumbnail retains its title and a fallback cover.
- Expand **Book statistics** in book information for lifetime measurements and a year or month breakdown. Resetting progress preserves measured sessions. Deleting reading history removes those sessions.
- Exports retain the library and book filters and include all dates. The period selector affects the annual panel and calendar only.

## Data and limits

The inventory includes unread works with a preferred file. Books with time have a positive session interval in the selected period. Completion counts use the saved completion date, which holds only the latest completion per title. A title can be marked finished without any measured time. The average per reading day excludes days without measured time. There is no estimate of time spent reading before session recording began.

The Home and detail queries omit local anchors and device identifiers. Detail measurements load on expansion. Synchronized history-only samples stay out of statistics, and local sessions take precedence over projections with the same ID. The [measurement rules](../decisions/0005-reading-data.md) apply to all views. The chart rounds hours to one decimal place. Selecting a month shows the duration in smaller units. No database migration or new synchronization category is needed.

## Verification

- Rust formatting, Clippy and all 80 Rust tests passed. The new database test covers unread inventory, book scoping, history-only projections and duplicate statistics samples.
- Frontend formatting, lint, type checking, 42 unit tests and the web build passed. Tests cover overlap, revision replay, year boundaries, empty months, separate pace denominators and completion dates.
- All 162 desktop and phone browser scenarios passed. After the final presentation and year selection changes, the six affected scenarios passed again. These tests use synthetic records and simulate native commands.
- The Windows x64 debug application built successfully. The frontend build retains the stream compatibility and chunk size warnings. The Windows linker reports import library creation.
- The Android ARM64 debug APK built successfully and passed ZIP integrity and ABI checks. Gradle reported deprecated APIs and Java compatibility options. Physical device validation remains open.
