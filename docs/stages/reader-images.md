# Reader image options

In **Reading settings → Layout**, choose the scope for changes. Both options default to off. They use the existing global, format and book layers and saved profiles.

- **Fit images to the reading area** scales EPUB covers and illustrations within the available width and height, respecting margins and aspect ratio. Each image reserves a full reading area even before decoding. In paginated mode a fitted illustration between paragraphs gets its own page. Text retains its normal width limit.
- **Enlarge images on click or tap** opens a modal viewer for EPUB illustrations and CBZ pages. Enter and Space also open a focused image. Zoom from 100% to 400% in steps of 50 percentage points. Select the percentage to fit again. Close with Escape, the close button or a click in the empty margin. When reader bars are hidden, the eye button returns to the book with both bars visible.

The viewer uses local image data. The EPUB renderer accepts supported raster images in local image elements. It continues to skip SVG markup and external URLs. The reader limits decoded output canvases for inline EPUB images to 1100 pixels on the longest edge, 2200 when fitted and 3072 in the viewer. Zooming further cannot recover detail beyond the source resolution. CBZ retains its existing page fitting controls. PDF pages and text-only adapters do not expose embedded illustrations.

## Verification

Biome, type checking, the web build and 49 frontend unit tests passed. The reader suite passed 83 desktop and phone cases and skipped the desktop resize test on phones. Synthetic EPUB and CBZ books covered fitting, page turns, persistence, mouse and touch input, keyboard focus, zoom and hidden controls. A second layout pass could discard the focused image on desktop. The renderer now records the measured size after pagination to avoid that duplicate pass. Physical Android and assistive technology checks remain open.

The Windows x64 portable debug build started, mounted its WebView and shut down normally with an isolated schema 15 profile. The SQLite integrity, retained settings and log expiry checks passed.
