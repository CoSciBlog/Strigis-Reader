# Strigis Reader 0.1.0-beta.50 · build 58

A selection saved through the palette, corner or notebook keeps its exact text, section and offset. Gold is the default bookmark color. The notebook shows the saved passage in its current color and allows recoloring. A separate highlight on the same text keeps its color and survives deleting the bookmark. The ribbon follows the start of the bookmarked selection.

The reader checks the saved text against the current edition before painting. WebViews with CSS Custom Highlights use a separate lower-priority bookmark layer. The fallback draws rectangles behind the original text runs to preserve selection, layout and speech offsets. Schema 17 and backup format v1 are unchanged. Optional bookmark sync and backups can include quoted text even when the highlights category is disabled.

## Limits

Point bookmarks from earlier versions lack the original selection length. They remain navigable. To highlight one, select the desired text again. PDF and CBZ support position bookmarks only. Selections must be in one reflowable section and fit in 4,096 UTF-16 units. Partly overlapping ranges can blend in the fallback. Physical ARM64 device and assistive technology testing remain open. Windows packages are unsigned.

See the [release notes](../../RELEASE_NOTES.md) for installation and the [distribution checklist](../RELEASING.md#github-attachments) for downloads.
