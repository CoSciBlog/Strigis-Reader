# Reader widget zones

## Footer progress

With **Reading settings → Widgets → Progress bar → Bar position** set to the footer, hiding the controls keeps progress and any chapter markers at the bottom of the reader, inside the system insets. This works independently of the optional widget overlay. Showing the controls moves the bar back to the top of the footer. The text keeps the same space during the switch.

The [other positions](beta-36.md) and Off retain their behavior. Reading settings and menu customization still hide the bar. Speech and speed reading keep their existing playback layout.

The regression reproduced on desktop and phone before the fix. After the change, 119 Edge reader tests passed with one desktop-only test skipped in the phone profile. The checks cover progress updates, marker visibility, reopening a book, toggling menus without moving the text and focus mode. The production web build, type check, lint, formatting and 71 frontend unit tests passed. Physical Android insets remain unverified.

## Independent overlay layout

In Reading settings → Widgets, choose Menu bars or Overlay. Each has its own six zones. Turn on “Show overlay when menus are hidden” and enable “Hide header and footer when reading” in Controls. Tapping the center then swaps the menu bars and overlay without moving the page. Focus mode and playback hide the overlay.

The default overlay is off. Its top right zone contains battery level if available, local time and section position. In a comic, the section position is the current page and page count. In an EPUB it refers to the current section and section count. Each occupied zone gets a compact translucent background. The overlay does not intercept gestures. Disable it to hide the values without losing the layout.

When only the outer zones have content, they share the full row. A long title uses the space left by short indicators on the opposite edge. An occupied center stays centered. Text that still does not fit ends in an ellipsis.

Version 1 preferences now store an independent list of overlay zones per widget and a global enable flag. Existing widgets marked to stay visible inherit a copy of their menu positions on upgrade. Resetting the appearance keeps both sets of positions. Older versions do not understand independent overlay zones.

### Overlay verification

Biome, type checking, the production web build and 61 unit tests passed. The Edge reader suite passed 99 tests with one desktop-only test skipped in the phone layout. Tests covered a long title next to the clock and battery, independent selections, migration, reopening and unchanged page geometry. The ARM64 debug APK built successfully and its signing certificate matched the previous reader controls debug build. The battery measurement was simulated. No physical Android device was tested.

## Original zone layout

The global and in-book widget editors share six checklists. The top and bottom rows each offer left, center and right positions. Each of the 13 widgets can appear in multiple positions and shares its styling across those positions. The zone buttons count configured values, including values that a particular book or device cannot provide.

Reader preferences still use document version 1. On load, older visible widgets map to the corresponding row and alignment. Hidden widgets have no checked zone. Existing overlays stay visible when the bars are hidden. The manual focus mode still removes all widgets. Older app versions cannot represent multiple placements.

Reflow page counts refer to the current section. Time estimates depend on available text and reading speed. Battery values depend on the device. Missing readings stay hidden.

### Original verification

Biome, type checking and the production web build passed. All 48 unit tests and 74 Playwright reader tests passed. Desktop and phone layouts covered German global settings, multiple independent placements, page count formatting, hidden bars and reopening. The Windows portable debug build started and closed successfully using an isolated test profile. The phone tests emulated touch in a browser. Native Android battery readings were not tested.
