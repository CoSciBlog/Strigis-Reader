# Rescan all libraries

Open **Libraries** and use the three-dot menu next to **New library**. **Rescan all libraries** checks the libraries listed at that moment in order, including those with automatic refresh disabled. The menu appears once a library exists. Individual library menus are unchanged.

The batch shares one progress report and one cancellation flag. Cancelling leaves completed changes in place and stops the remaining work. Users can create another library during the scan. Its initial indexing waits for the current batch.

Each library uses its own source and recursion settings. Manual rescans look for new files and reload eligible covers while preserving custom artwork. OPDS feeds remain on demand. A scan does not acquire new catalog books. The report shows totals across libraries without a separate breakdown for each one.

## Verification

The native subfolder test checks the default initial refresh followed by a full batch with a CBZ cover in one library and a new file in another. The overview browser test exercises keyboard access, cancellation, retry, updated counts and the availability of library creation on desktop and phone layouts.
