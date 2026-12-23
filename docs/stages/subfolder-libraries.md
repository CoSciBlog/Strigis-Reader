# Libraries from subfolders

## Behavior

**New library** still creates one library by default. Choose a local or network parent, enable **Create a library for each subfolder** and review the direct children. The preview selects available names by default. You can toggle individual folders, select all or include the parent name. For example, selecting `Books/Travel` creates `Travel` or `Books - Travel`. The prefix option appears when the parent has a name. An existing name is disabled until a change of prefix makes it available.

Each confirmed folder becomes an independent recursive source. Empty folders can have libraries. Files directly under the parent are excluded. Future siblings require another selection. Adding sources to an existing library keeps its original behavior.

## Implementation

The native catalog retains the child locators behind a one-use preview ticket. Android document URIs stay under their original tree grant. A network preview lists one directory and seals the connection input in memory. Saved connections keep a relative path for each child. Network books remain on demand.

Library and source records commit together. A failed insert leaves the preview available for correction. Initial indexing runs after commit, shares progress across libraries and honors cancellation. Cancelling indexing keeps the created libraries and any completed entries. Use **Rescan** to finish an interrupted library.

## Verification

- All 79 Rust tests passed, including atomic rollback, single-use tickets, a mapped share with direct and saved configurations, nested path resolution and the loopback HTTPS fixture. Formatting and Clippy passed.
- Lint, type checking, the frontend build, 40 unit tests and 162 browser scenarios passed. The six new scenarios cover prefix changes, omitted folders, existing names, a saved network connection, initial indexing and switching back to one library when no children exist.
- The [desktop preview](../screenshots/subfolders-desktop.png) and [phone preview](../screenshots/subfolders-phone.png) use synthetic data.
- The Windows x64 application and Android ARM64 APK built successfully in debug mode. The APK passed the archive integrity check and contains only ARM64 native libraries. Gradle reported deprecated APIs. The frontend build retains the existing stream compatibility and chunk size warnings. The Windows linker reports import library creation.

The browser tests simulate native calls. The new flow still needs testing against a live server and a physical Android document provider.
