# Notification center

## User experience

The bell in the application header opens a side panel on larger screens and a bottom sheet on phones. A dot indicates active or queued work. A number indicates unread results. Opening the panel marks the history as read. Escape, the close button and a click outside dismiss it. Keyboard focus returns to the bell.

- A live area shows startup and manual scans, queued library counts, download jobs and pending synchronization changes or conflicts. Users can cancel a scan and pause, resume, retry or cancel downloads from the panel.
- The history lists recent results in reverse chronological order with local times. Scan reports include file counts and available failure reasons. Collection, catalog and synchronization actions can link to their destination.
- Users can dismiss a single entry or clear the history while work continues. Input validation, book details and controls needed inside an open dialog stay with their respective tasks.

## Implementation and limits

The directory store owns progress sampling across route changes. Scan polling stops when the job ends. Downloads use the existing transfer sampler and share the same controls with the storage settings. Only the latest 50 results are held in memory. Active jobs live separately. Reloading the WebView clears the history. No system notification permissions, background service, extra log files or schema changes are required.

## Verification

Unit tests cover ordering, unread counts, dismissal, retention and report classification. Playwright exercises the bell, keyboard focus, queue controls, partial results, navigation, sync and action links on desktop and phone layouts with simulated native commands. Browser coverage does not replace physical Android testing.

Local verification on 2026-12-23 passed Biome, Vue type checking, 58 unit tests, the web build and both debug builds (Windows x64 and Android ARM64). The final Edge run passed 213 cases and skipped the desktop-only case on phones. Targeted axe checks reported no violations in the German panel during and after a scan at desktop and phone sizes.
