# Reader image options

In **Reading settings → Layout**, choose the scope for changes. Both options default to off. They use the existing global, format and book layers and saved profiles.

- **Fit images to the reading area** scales EPUB covers and illustrations within the available width and height, respecting margins and aspect ratio. Each fitted illustration reserves a full reading area even before decoding. In paginated mode a fitted illustration between paragraphs gets its own page. Text retains its normal width limit.
- **Enlarge images on click or tap** opens a modal viewer for EPUB illustrations and CBZ pages. Enter and Space also open a focused image. Zoom from 100% to 400% in steps of 50 percentage points. Select the percentage to fit again. Close with Escape, the close button or a click in the empty margin. When reader bars are hidden, the eye button returns to the book with both bars visible.

## EPUB image sizing

The normal paginated and scrolling views apply these rules automatically, including when fitting is enabled.

- Images sharing a heading with text follow the heading size. In prose, an image on the same line of markup as text follows the font size if its longest edge is at most 384 pixels or its dimensions are unknown. These symbols occupy one em in height and up to three em in width.
- A standalone image up to 256 pixels on its longest edge stays centered, within its natural width and a height limit of seven em or a quarter of the reading area, whichever is smaller.
- Other images use the illustration layout. These thresholds are heuristics. High-resolution logos may still appear as illustrations and low-resolution illustrations may appear as ornaments. Publisher CSS does not set image dimensions.

The archive reader checks up to 64 KiB of each image header before pagination, then decodes images on demand. A section can display up to 24 distinct local rasters in up to 512 places. The parser accepts a simple SVG wrapper with one direct image child referencing a local raster. It never renders the SVG itself or loads external URLs.

Output canvases are limited to 256 pixels on the longest edge for text symbols, 1100 for regular illustrations, 2200 when fitted and 3072 in the viewer. Zooming further cannot recover detail beyond the source resolution. CBZ retains its existing page fitting controls. PDF pages and text-only adapters do not expose embedded illustrations.

## Verification

The icon regression checks cover mixed headings, repeated text symbols, paragraph boundaries, standalone logos, local raster wrappers and rejected external links. Desktop and phone browser tests measure placement before and after enabling fitting. A separate local comparison parsed 186 sections in four EPUBs. Four were empty with the previous parser and none were empty with the new parser. The native decoder read all 110 raster files. Browser checks sampled each image category at both screen sizes. No private book contents are included in the test fixtures.

The icon update passed Biome, type checking, the web build, 66 frontend unit tests and 5 test scheduler checks. The reader and activity suites passed 115 cases with one desktop-only test skipped on phones. Rust passed 99 tests with three ignored. Physical Android testing remains open.

### Original fitting and viewer checks

Biome, type checking, the web build and 49 frontend unit tests passed. The reader suite passed 83 desktop and phone cases and skipped the desktop resize test on phones. Synthetic EPUB and CBZ books covered fitting, page turns, persistence, mouse and touch input, keyboard focus, zoom and hidden controls. A second layout pass could discard the focused image on desktop. The renderer now records the measured size after pagination to avoid that duplicate pass. Physical Android and assistive technology checks remain open.

The Windows x64 portable debug build started, mounted its WebView and shut down normally with an isolated schema 15 profile. The SQLite integrity, retained settings and log expiry checks passed.
