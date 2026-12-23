# A single folder is the library root

In folder view, a library with one directory source opens directly on its books and child folders. The library name stays in the heading. The path shows only real subfolders. Going up from the first subfolder returns to the contents of the library, where the back link leads to the library overview. From deeper levels, the tree button jumps to the root.

The heading menu offers the whole folder’s collection and eligible download actions. Network folders retain the existing offline pin control. Loose books remain visible at the top level and stay outside operations scoped to the source. Multiple sources still have a picker. The change uses the current catalog and requires no migration or rescan.

## Verification scope

Unit coverage checks loose books, direct books and nested counts. Browser tests cover local and simulated network sources, going up, jumping to ancestors, switching layouts and libraries, folder actions and pagination. The browser bridge uses synthetic data. Physical Android navigation and a live network share require separate device testing.

Lint, type checking and the web build completed successfully. All 59 unit tests and 52 Edge checks for libraries, collections and network folders passed. Local Windows and Android ARM64 debug builds completed successfully.
