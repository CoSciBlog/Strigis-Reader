# Strigis Reader 0.1.0-beta.50 · build 58

A selection saved through the palette, corner or notebook keeps its exact text, section and offset. Gold is the default bookmark color. The notebook shows the saved passage in its current color and allows recoloring. A separate highlight on the same text keeps its color and survives deleting the bookmark. The ribbon follows the start of the bookmarked selection.

The reader checks the saved text against the current edition before painting. WebViews with CSS Custom Highlights use a separate lower-priority bookmark layer. The fallback draws rectangles behind the original text runs to preserve selection, layout and speech offsets. Schema 17 and backup format v1 are unchanged. Optional bookmark sync and backups can include quoted text even when the highlights category is disabled.

## Limits

Point bookmarks from earlier versions lack the original selection length. They remain navigable. To highlight one, select the desired text again. PDF and CBZ support position bookmarks only. Selections must be in one reflowable section and fit in 4,096 UTF-16 units. Partly overlapping ranges can blend in the fallback. Physical ARM64 device and assistive technology testing remain open. Windows packages are unsigned.

See the [release notes](../../RELEASE_NOTES.md) for installation and the [distribution checklist](../RELEASING.md#github-attachments) for downloads.

## Local verification

Built locally from `4494a42c6db2`. Version, documentation, formatting, lint, type, Clippy and frontend checks passed. The 499 passing tests include 12 release checks, 5 scheduler tests, 74 frontend unit tests, 111 Rust tests, 4 Android unit tests and 293 browser tests. The phone project skipped one desktop-only window resize check.

Desktop and phone tests cover failed writes and retry, paging, reopening, exact jumps, recoloring, removing a bookmark independently of a highlight, EPUB reflow and a simulated WebView without CSS Custom Highlights. Native tests cover preserving quotes and colors, revision updates, deletion and selective backup restore.

In a read-only Android 16 x86_64 emulator, WebView 133 ran the release frontend with synthetic TXT content and a simulated persistent storage bridge. A long press and top-right tap saved a gold word. A second long press and palette tap highlighted a different word in mint. After a cold restart both words retained their colors at the selected occurrences. The red corner opened the notebook with both colored quotes. This test did not install the signed ARM64 package.

The Windows portable app upgraded a synthetic schema 16 profile, retained settings, passed the SQLite integrity check and closed normally. Both Windows binaries carry the expected revision. The frontend used for tests matched the final build and its asset names were present in the APK. Android signing matches beta.49 and the version code increases from 57 to 58. The Android App Bundle was validated locally and excluded from publication.

The dependency inventory matched 681 entries. No dependencies were added. Both ZIPs include license and credit documents. The notices ZIP includes five covered source archives. No new advisory scan was run.

## Download checksums

| Package | SHA-256 |
| --- | --- |
| Android ARM64 | `0d4c89b62e818127dbe6f16ff81d6cb9129468a04a246cf26f70a7da0a465fc2` |
| Windows x64 setup | `4c186034755c069704d2aa4678a1f101b56a25b9c369ce0fdbf2fc0646f94621` |
| Windows x64 portable | `55e1de8f6711b10dff80c1d67182fcb4fa8cf82a83bb45a5328bad13d8fe8ec2` |
| Third-party notices | `3231da1d128c6ca12e25fc3d96c147672cf7cdece87ada4200ad7f203a5ce65f` |
