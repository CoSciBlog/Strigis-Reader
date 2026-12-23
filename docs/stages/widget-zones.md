# Reader widget zones

The global and in-book widget editors share six checklists. The top and bottom rows each offer left, center and right positions. Each of the 13 widgets can appear in multiple positions and shares its styling across those positions. The zone buttons count configured values, including values that a particular book or device cannot provide.

Reader preferences still use document version 1. On load, older visible widgets map to the corresponding row and alignment. Hidden widgets have no checked zone. Existing overlays stay visible when the bars are hidden. The manual focus mode still removes all widgets. Older app versions cannot represent multiple placements.

Reflow page counts refer to the current section. Time estimates depend on available text and reading speed. Battery values depend on the device. Missing readings stay hidden.

## Verification

Biome, type checking and the production web build passed. All 48 unit tests and 74 Playwright reader tests passed. Desktop and phone layouts covered German global settings, multiple independent placements, page count formatting, hidden bars and reopening. The Windows portable debug build started and closed successfully using an isolated test profile. The phone tests emulated touch in a browser. Native Android battery readings were not tested.
