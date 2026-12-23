# Reliable page turns

## Findings and changes

- On wide displays the reader listened only inside the centered text column. The surrounding reading surface now handles pointer and wheel input too. Text width, pagination and the configured edge zones within the column stay unchanged. A tap outside an open side panel dismisses it without turning the page.
- A second input during a slow render could cancel the first operation and request the same page again. Relative turns now wait for the page to be measured. A direct jump supersedes the pending destination. Held-key repeats are suppressed during loading.
- Horizontal swipes on fitted fixed pages could be cancelled by the browser. The reader reserves horizontal movement for page turns when the page fits. Wider pages retain horizontal panning. Vertical scrolling and pinch controls remain available.
- Two taps at different locations within the double-tap delay previously discarded the first action. Both taps now count separately. A double tap in the same zone within 32 CSS pixels and 260 ms still triggers the configured double-tap action. Double clicks on blank column padding no longer select a nearby word. Double clicks on the text itself retain native selection. Small successive wheel deltas accumulate in paged mode.

## Coverage

Reader tests use synthetic publications, a deliberately delayed comic page, keyboard events, edge clicks, taps and browser touch input. Phone layouts are simulated in Edge. Physical Android gesture handling and individual device drivers still need device testing.

## Verification

- Formatting, linting, type checking and the web build completed successfully.
- All 58 unit tests passed.
- The reader suite passed 95 checks in Edge, including the 1,000-page PDF scenario. The desktop-only panel sizing check was skipped in the phone project.
- Local Windows and Android ARM64 debug builds completed successfully.
