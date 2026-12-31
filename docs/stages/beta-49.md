# Strigis Reader 0.1.0-beta.49 · build 57

The top-right corner saves a bookmark at the active reader position. A filled ribbon opens the existing notebook, where deletion requires confirmation. The corner sits outside the page-turn gesture surface. The top widget row leaves room for it, and the focus-mode exit stays at the opposite edge. All controls overlay the page without resizing the text column.

For reflowable text, native selection handles and mouse selection feed a four-color palette on the opposite side of the reading area. An exact match updates an existing highlight using its revision. Annotations remain independent. A selection bookmark stores the start offset and a character number without copying the quote into the bookmark. Highlights keep the selected text and logical separators between paragraphs. Storage and optional sync use the existing reading data categories and schema 17.

## Limits

PDF and CBZ support position bookmarks only. Selections must be text within one section and at most 4,096 UTF-16 units. A WebView without CSS Custom Highlight support can display the saved quote in the notebook. The operating system controls native touch selection menus. Physical Android testing and assistive technology checks remain open. Windows packages are unsigned.

See the [release notes](../../RELEASE_NOTES.md) for installation and the [distribution checklist](../RELEASING.md#github-attachments) for downloads.
