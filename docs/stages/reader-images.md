# Reader image options

In **Reading settings → Layout**, choose the scope for changes. Image settings use the existing global, format and book layers and saved profiles. Both switches default to off.

- **Image size in chapter headings** scales EPUB chapter graphics from 50% to 200% in steps of ten percentage points. At 100% the usual book or fallback size applies. The setting leaves body text, inline symbols, covers and illustrations unchanged.
- **Fit images to the reading area** scales EPUB covers and illustrations within the available width and height, respecting margins and aspect ratio. Each fitted illustration reserves a full reading area even before decoding. In paginated mode a fitted illustration between paragraphs gets its own page. Text retains its normal width limit.
- **Enlarge images on click or tap** opens a modal viewer for EPUB illustrations and CBZ pages. Enter and Space also open a focused image. Zoom from 100% to 400% in steps of 50 percentage points. Select the percentage to fit again. Close with Escape, the close button or a click in the empty margin. When reader bars are hidden, the eye button returns to the book with both bars visible.

## EPUB image sizing

The normal paginated and scrolling views apply these rules automatically, including when fitting is enabled.

- For an image sharing a heading with text, a positive CSS percentage width uses the heading's content width. The default size preserves the aspect ratio and is limited to 30% of the line, four em in height and a quarter of the reading area's height. Missing dimensions, unsupported widths and **Ignore book CSS** fall back to a one-em icon. The slider scales either size up to half the line width and 40% of the reading area's height.
- In prose, an image on the same line of markup as text follows the font size if its longest edge is at most 384 pixels or its dimensions are unknown. These symbols occupy one em in height and up to three em in width.
- A standalone image up to 256 pixels on its longest edge stays centered, within its natural width and a height limit of seven em or a quarter of the reading area, whichever is smaller.
- Other images use the illustration layout. These thresholds are heuristics. High-resolution logos may still appear as illustrations and low-resolution illustrations may appear as ornaments.

The archive reader checks up to 64 KiB of each image header before pagination, then decodes images on demand. A section can display up to 24 distinct local rasters in up to 512 places. The parser accepts a simple SVG wrapper with one direct image child referencing a local raster. It never renders the SVG itself or loads external URLs.

Local browser checks used original headings, stylesheets and raster images from two supplied EPUBs. At a 470 CSS pixel text width, the 15% square and 24% landscape ornaments measured about 70 and 113 pixels wide. At 704 pixels they measured 106 and 169 pixels. Synthetic regression tests cover style precedence, bounds, inline symbols, the book CSS switch, image fitting and text offsets.

Output canvases are limited to 256 pixels on the longest edge for text symbols, 1100 for regular illustrations, 2200 when fitted and 3072 in the viewer. Zooming further cannot recover detail beyond the source resolution. CBZ retains its existing page fitting controls. PDF pages and text-only adapters do not expose embedded illustrations.

## Verification

The icon regression checks cover mixed headings, repeated text symbols, paragraph boundaries, standalone logos, local raster wrappers and rejected external links. Desktop and phone browser tests measure placement before and after enabling fitting. A separate local comparison parsed 186 sections in four EPUBs. Four were empty with the previous parser and none were empty with the new parser. The native decoder read all 110 raster files. Browser checks sampled each image category at both screen sizes. No private book contents are included in the test fixtures.

The icon update passed Biome, type checking, the web build, 66 frontend unit tests and 5 test scheduler checks. The reader and activity suites passed 115 cases with one desktop-only test skipped on phones. Rust passed 99 tests with three ignored. Physical Android testing remains open.

### Original fitting and viewer checks

Biome, type checking, the web build and 49 frontend unit tests passed. The reader suite passed 83 desktop and phone cases and skipped the desktop resize test on phones. Synthetic EPUB and CBZ books covered fitting, page turns, persistence, mouse and touch input, keyboard focus, zoom and hidden controls. A second layout pass could discard the focused image on desktop. The renderer now records the measured size after pagination to avoid that duplicate pass. Physical Android and assistive technology checks remain open.

The Windows x64 portable debug build started, mounted its WebView and shut down normally with an isolated schema 15 profile. The SQLite integrity, retained settings and log expiry checks passed.
