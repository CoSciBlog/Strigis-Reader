# Reader header and footer

## Behavior

**Hide header and footer when reading** is off by default. It applies to all books and is available under **Settings → Controls and gestures** and **Reading settings → Controls**. The center zone toggles both bars. A new reading session starts with the bars hidden even if the previous session ended with them visible.

The existing edge widths, directional actions, double tap and stored center action stay intact. The optional upper and lower widgets remain visible outside focus mode. Escape can reveal the bars for keyboard users. On a zoomed page, a center tap still works while dragging pans the page. A failed render restores access to the reader controls.

## Verification

Biome, type checking and the production web build passed. All 46 Vitest tests and 70 Playwright reader tests passed. The portable Windows debug build started and closed successfully with an isolated test profile. The documentation and version checks passed.

The reader tests cover mouse clicks and emulated touch, page turns with the bars hidden, repagination, reopening, restoration of a custom center binding and zoomed comic pages. Physical Android touch behavior was not verified.
