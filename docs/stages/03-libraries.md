# Stage 3 completion report

**0.1.0-alpha.3 · Build 3 · 2026-12-21 · feature/local-libraries**

Started from the clean stage 2 documentation commit 371c64c. Reviewed the permanent instructions, project context, architecture, roadmap, development log, previous implementation and stage report. Both debug builds identify implementation commit **9c2b913117f0**. Verification documentation follows separately.

## Delivered

- Migrated SQLite schemas 1 → 2 → 3. Logical books, editions, files and multiple references are separate. Reading and synchronization tables are reserved for later stages. See [architecture](../ARCHITECTURE.md).
- Added independent libraries, native selections, recursive and shallow scanning, progress, cancellation, incremental refresh, duplicate detection and missing-file recovery. Copies are optional. Library removal retains originals and private copies.
- Added localized search, sort, filtering, series groups, favorite and collection batches, grid, cover gallery, compact list, detailed list and folder browsing. Home links to real additions and favorites. Book details show available formats, locations and metadata. The preferred file can be changed without opening a reader.
- Added an offline metadata provider interface, per-book overrides, editable cover art, bounded thumbnails and fixed-code JSON diagnostics. No online provider or log upload is configured.

## Verification

Used the existing Windows toolchain with pnpm 11.25, Rust MSVC, Tauri 2, JDK 25, Android SDK 37 and NDK 29. Run commands from [testing](../TESTING.md). All book samples were generated from original text, binary fixtures and pixel data in temporary storage.

| Check | Result |
| --- | --- |
| pnpm format and pnpm lint | Passed, 32 files |
| pnpm build with vue-tsc | Passed, production JS 78.64 kB gzip |
| pnpm test | 8 passed |
| pnpm e2e | 16 passed in installed Edge using the Playwright fallback. The Browser plugin was unavailable |
| cargo fmt --check and cargo clippy --locked --all-targets -- -D warnings | Passed |
| cargo test --locked | 12 passed including schema upgrades, rollback and downgrade refusal |
| pnpm audit and scripts/inventory.py | No known matches returned. Inventory includes 140 npm, 412 Cargo and 80 Maven entries |
| pnpm windows | Built x64 debug application. Scoped UI Automation verified the responsive window, Libraries creation control, storage.ready, version, embedded revision, architecture and runtime in Diagnostics |
| pnpm android | Built ARM64 debug APK. Verified StoragePlugin in DEX and implementation hash in the packaged Rust library |
| aapt2 and apksigner | io.github.cosciblog.strigisreader, versionName 0.1.0-alpha.3, versionCode 3, min SDK 30, target 37, arm64-v8a, launchable MainActivity and valid APK v2 signature. No broad storage permissions |

The catalog tests exercised Unicode paths, nested folders, independent libraries, private copies, incorrect and correct relinks, multiple references, all seven detectors, malformed and encrypted samples, cover generation and local edits. A simulated provider returned 1,000 content URIs. Cancellation after ten entries followed by refresh added the remaining 990. Permission denial and a second interruption preserved the index. This checks the storage contract on Windows. The Android picker, provider behavior and persisted grants still require device verification.

Playwright used a test-only IPC fixture on 1440×960 and 360×740 viewports for browsing, switching files, editing metadata, folder filtering and batch favorites. Screenshot review led to a more compact phone toolbar. Existing navigation, German, English, responsive layouts and preference tests passed. The native Windows smoke test used the packaged app. Native dialogs were not automated.

## Local artifacts

| Ignored file | SHA-256 |
| --- | --- |
| src-tauri/target/debug/strigis-reader.exe | E663DA07806E39A564E1024C59609B8687615BB61660E1DCC180607D1188CA7E |
| src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk | 981D784D7EEC015108461012E9EFD6D8AF7F9A0B938CB6C94E4A900F90D3CE8E |

## Format limits

Detection is bounded and best effort. It cannot certify that every page is readable. There is no DRM handling or document rendering.

| Format | Checks and limits |
| --- | --- |
| EPUB | ZIP mimetype, container and package metadata. Supports common cover references and Calibre series fields |
| CBZ | First sorted supported image and optional ComicInfo.xml. Large first images can prevent indexing |
| PDF | Header, startxref offset and EOF. Reads simple literal information fields in the last MiB. No page rasterization or full object parser |
| MOBI and AZW3 | Palm records, BOOKMOBI and MOBI markers, version, name and selected EXTH fields from the first 12 MiB. Hybrid books and legacy encodings can be incomplete |
| FB2 | UTF-8 FictionBook XML up to 16 MiB including inline artwork |
| TXT | TXT extension, nonempty UTF-8 sample up to 64 KiB without NULs. Filename supplies the title |

Archive preflight limits the conventional central directory to 8 MiB and 20,000 members. ZIP64 and split archives are outside the supported scope. XML inputs have a 120,000-node limit. Cover inputs are limited to 8 MiB, 8,192 pixels per axis and a decoder allocation budget. Thumbnails fit 240×360 pixels. Automatic cover bytes have a 32 MiB budget. Manual replacements remain until reset or removal.

## Remaining limits

- ADB listed no device and no emulator image was installed. Physical Android, foldable, rotation, screen reader and SAF restart checks remain pending. The debug manifest includes network permissions from the app and tooling. Library operations require no remote services.
- Refresh can miss changes that preserve both modification time and size. Matching on title alone when author and identifier are absent can produce false groups. A manual override replaces the full metadata snapshot. Changed content has a new file identity.
- Browsing pages contain 24 results. Search and sorting currently load all summaries for one library. The 1,000-document test does not establish a performance ceiling. Evicted covers fall back to generated typography. Managed copies and persisted Android grants do not yet have a cleanup screen.
- Windows skips reparse points. Tauri used the Windows symlink copy fallback during Android packaging. MSVC emitted a linker message and the Android tools emitted compatibility warnings. No OS security settings were changed.
- No remote CI run, push, tag or publication. Work stops at stage 3. Reading, OPDS, synchronization and backup operations remain outside this stage.
