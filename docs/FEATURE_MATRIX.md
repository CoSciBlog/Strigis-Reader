# Feature matrix

| Area | Stage 3 status | Boundary |
| --- | --- | --- |
| Windows 11 | Built and launched | x64 debug, native diagnostics verified |
| Android 11+ | Debug APK built | ARM64, signature and metadata verified, device launch pending |
| Branding | Implemented | Original logo in About, owl variation, icons and splash assets |
| Home | Interface complete | Recent additions and favorites open real book details. Reading activity remains empty |
| Navigation | Implemented | Sidebar, rail, bottom bar, More dialog, settings list and detail panes |
| Phones, tablets and foldables | Responsive layout | Portrait and landscape browser tests, physical hinge and device testing pending |
| Internationalization | Implemented | Automatic, German and English, fallback, localized dates, numbers and duration plurals |
| Appearance | Implemented | System, light, dark, accent palette, custom hex color and two densities |
| Accessibility | Partial | 85–150% text, motion reduction, high contrast, keyboard, focus and accessible names. Full assistive technology review pending |
| General and advanced | Implemented | Start page, language, confirmed reset |
| Storage and privacy | Information available | Local settings, privacy policy and diagnostics access. No cache controls yet |
| Settings persistence | Implemented | WebView document v2, v1 migration, validation, future-version protection. Export and sync pending |
| Diagnostics | Implemented | Local runtime and build facts, masked paths, schema, log level and uptime |
| About and licenses | Implemented | Version, disclosure, MIT text and selected upstream notices offline |
| SQLite | Schema 3 | Transactional upgrades, separate works, editions, files, references, metadata and reading data tables |
| Library sources | Implemented | Multiple libraries, file and folder selection, recursive refresh, incremental scans, cancellation, optional private copies, missing files and relinking |
| Native file access | Windows and Android | Windows paths and Android SAF, persisted read grants. Android device exercise pending |
| Discovery | Implemented | Grid, gallery, compact, detailed and folder views. Search, filters, sorting, series groups, favorites, collections and batch membership |
| Formats | Detection and indexing | EPUB, PDF, CBZ, MOBI, AZW3, FB2, TXT. Switch preferred files within grouped works. No rendering |
| Metadata and artwork | Implemented with limits | Local overrides, offline extraction, bounded thumbnails. See [format limits](stages/03-libraries.md) |
| History and statistics | Planned | No reading sessions or metrics collected |
| Reader, gestures and text-to-speech settings | Planned | Settings categories present. No book rendering or speech |
| OPDS, synchronization, backups and extensions | Planned | No accounts, network transfers or backup operations |
| Distribution | Development only | No public release, installer, portable build or signed release bundle |
| PDF reflow, CBR, DJVU | Deferred | Outside initial format scope |

See [project context](PROJECT_CONTEXT.md) for requirements and optional features. See [testing](TESTING.md) for verification scope.
