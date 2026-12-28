# Library pagination

The first row shows the folder and book counts with the page size on the right when more than 12 entries are available. When results span multiple pages, the row below accepts a page number and shows the total number of pages. Press Enter or use the arrow to jump. The footer provides first, previous, numbered, next and last page buttons. It highlights the current page and reduces the number of buttons on narrow screens. After navigation, focus returns to the summary above the results.

Page sizes are 12, 24, 48 and 96. The default is 24. A size change keeps the first entry of the previous page in the new range. This choice lasts for the current shelf view. Folders and direct books share a page. Descendant counts do not affect page boundaries. Selections survive page changes. Filters and folder navigation reset the page.

## Coverage

The regression fixture combines 30 folders and 107 books. Tests exercise a split page, out-of-range input, the first and last page, selection, resizing, search and narrow layouts. Browser tests simulate the native catalog. Physical Android testing remains open.

Lint, type checking and the web build completed successfully. All 59 unit tests and 54 library, collection and network browser checks passed. German layouts were inspected at 320, 360, 640 and 1,180 CSS pixels. Windows and Android ARM64 debug builds succeeded.
