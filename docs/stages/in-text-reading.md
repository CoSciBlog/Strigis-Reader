# In-text speed reading

Open Speed reading from the reader tools or press R. Choose **In text** and press Play. Use the previous and next controls to move one word at a time. Returning to **Word display** restores the configured group size. Switching presentation pauses playback. Existing profiles default to Word display.

The new mode uses word segmentation and the same UTF-16 offsets as the text viewport. Punctuation can extend a pause without taking a separate turn. The transient range is painted above saved annotations and cleared on exit. On WebViews without CSS highlights, translucent rectangles follow the range. Neither implementation changes the original book, creates annotations or adds a synchronization category.

Only reflowable books have a text layer for this feature. PDF and CBZ remain unsupported. Segmentation depends on the system's language data. A word split across columns can have only its first part visible. The fallback needs verification on older Android hardware.

Regression checks in `src/reader/profiles.test.ts` and `tests/reader.spec.ts` cover word boundaries, pauses, profile validation, playback, position restoration, page and scroll boundaries, resize and cleanup.

Local verification passed for lint, type checking, the frontend build, 37 unit tests, 56 Edge reader tests and German desktop and phone previews with synthetic text. The Windows portable preview was built and its archive checked separately from the published beta. No Android device test or publication was performed.

## Illustrated word display

In Word display, **Images and tables** defaults to Pause. Play proceeds to the next item. Timed playback holds the current item for 10, 20 or 30 seconds independently of word speed. Previous and Next step through these items individually. An unreadable image pauses playback for review.

The player draws embedded EPUB raster images through the existing bounded decoder. It renders parsed HTML tables and preformatted blocks from inert data, without publisher scripts or styles. Table cells support simple headers and spans up to 64. Nested tables are simplified. Embedded cell images get separate stops. SVG, external images, fixed pages and image resources unavailable through the source adapter remain outside this mode. Plain text and flattened FB2 input have no structural table metadata.

Verification passed for lint, type checking, 39 frontend unit tests, 62 desktop and phone reader tests, and two additional German layout checks. Playback tests include manual stops, cancellation of timed continuation, an unreadable image and restoration on a table. The separate Windows portable preview passed archive and embedded asset checks. Device testing remains pending.
