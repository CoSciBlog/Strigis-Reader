# Startup and shelf performance

2026-12-23 · maintenance report

## Changes

Home keeps the navigation shell, shared styles and summary available immediately. Secondary views and reader code load from local application assets on demand. Activity data uses immutable snapshots to avoid proxying every session. A loading message and a localized error state cover deferred views.

Direct library reading links resolve the selected book by both library ID and book ID. A missing edition falls back to the existing shelf and book information flow. Closing a direct reader loads the shelf. A scan that completes during the initial shelf query can trigger a fresh query. Superseded responses cannot overwrite newer shelf data. Scan polling skips ticks while a request is pending and ignores responses from stopped timers.

Local artwork shares pending requests by cover ID within a queue of four concurrent reads and a 240 px vertical prefetch margin. Network artwork keeps its independent visible-only queue with two slots. Leaving the viewport drops unnecessary queued work.

## Measurements

Compare production Vite previews of beta.19 and the optimized implementation in desktop Edge on the same host. Use a fresh browser context for each navigation, discard one warm-up per case and take the median of nine runs. Count decoded JavaScript resource bytes using the browser performance API. Simulate native responses in memory.

| Scenario | Beta.19 | Optimized |
| --- | ---: | ---: |
| Home JavaScript | 745,021 B | 282,191 B |
| Navigation to first Home statistic with 10,000 synthetic sessions | 177.0 ms | 100.6 ms |
| Direct reading link JavaScript | 745,021 B | 434,661 B |
| Book rows returned before opening a title in a 3,000-book library | 3,000 | 1 |
| Navigation to native reader request | 180.5 ms | 165.2 ms |

The Home fixture returns empty featured shelves and one minute per session. Observe the first statistics value appearing in the DOM. For the direct link, use a single TXT edition per synthetic book and stop at the open_reader invocation. The comparison excludes native process startup, database latency, file decoding, network access and page rendering. Timing depends on hardware and load. Manual testing on physical Android devices remains pending.

## Verification and limits

Rust tests cover library scoping and missing books. Frontend tests exercise shared previews, cancellation and concurrency. The desktop and phone scenarios verify that resuming a book bypasses shelf loading until exit. A normal shelf visit still fetches the complete library for client-side filtering. See the [feature matrix](../FEATURE_MATRIX.md).
