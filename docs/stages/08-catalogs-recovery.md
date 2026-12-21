# Stage 8 · Catalogs, backup and storage

2026-12-21 · 0.1.0-alpha.8 · build 8 · codex/catalogs-and-recovery

Reviewed the permanent project instructions, previous reports, stage 7 synchronization, local library indexing, reader security, settings and recovery paths at e309053. The implementation and tests are in `c1525855216f`. The branch stays local. No tag or public release.

## Try it

1. Create a local library. In **OPDS catalogs**, add a name and a direct HTTPS feed URL. Use a separate username and password if required. Saving a catalog alone does not browse it.
2. Select **Browse**. Open a collection or publication, use the offered page and search controls, and check the description and available cover. Choose an offered format and destination, then **Download book**. Stay on this screen for progress or cancel. After completion use **View in library**. Disconnecting or removing a catalog leaves the downloaded file available.
3. In **Settings → Backup and restore**, select the destination and categories. Use encryption for sensitive material. Verify and preview the copy, map libraries explicitly and choose the restore policy. Merge preserves existing records including current settings. Replace writes a local recovery point first. Read [backup v1](../BACKUP_FORMAT.md) before transferring private data.
4. In **Settings → Storage and cache**, inspect the size breakdown, adjust limits or clear a single eligible category. Default limits are 32 MiB for generated covers and three text sections. New downloads offer a second app-owned location only when the two native roots differ.
5. In **About**, review the logo, version, runtime, credits, AI-assisted development disclosure and offline license texts. The repository, documentation and issue links derive from the package repository checked against Git origin. Remote pages were not opened during testing.

See [the feature matrix](../FEATURE_MATRIX.md), [security decision](../decisions/0007-catalogs-recovery.md), [extension contracts](../EXTENSIONS.md) and [build instructions](../BUILD.md).

## Verification

| Check | Result |
| --- | --- |
| pnpm format and lint | 82 files checked, clean |
| pnpm test | 24 Vitest cases passed |
| pnpm build | vue-tsc and Vite passed |
| pnpm e2e --workers=3 | 62 passed across desktop and phone, including six new catalog, backup and storage cases |
| Cargo fmt check and locked Clippy | Passed with all targets in the host workspace and warnings denied |
| Locked Rust suite | 41 passed. The one ignored HTTPS test ran separately and passed |
| Total automated tests | 128 passed, no failures |
| Windows x64 | pnpm windows built the debug executable. Native WebView2 smoke checks and local consistency check passed |
| Android | API 36 x86_64 emulator exercised. pnpm android produced the ARM64 debug APK. Signature v2, revision, ABI, plugins and job JNI symbol verified |

### Evidence and boundaries

- Native parser tests cover Atom, OpenSearch, JSON groups, multiple acquisitions, hostile links, invalid XML and encoded queries. Synthetic transfer tests check size and length mismatch, cancellation, invalid types, duplicate indexing and offline file bytes. A temporary HTTPS fixture rejects missing login, refuses redirect following, serves an authenticated JSON feed and a TXT book, and tests conditional operations on a separate backup object. Only the test client trusts the temporary certificate.
- The backup tests inspect decoded default contents for private markers and credentials. Windows tests cover DPAPI, encrypted opt-in, wrong passphrases and disabled re-sealed login restoration. Further tests cover corruption, versions 0 and 2, retention, invalid remote replacement, selective merge and replace, preference handoff and a late collision that rolls back the transaction. Cache tests preserve an original with a temporary-looking filename, a manual cover and a completed download.
- Browser tests use a mocked Tauri bridge. They check inert catalog markup, download progress, cancellation and retry, confirmation and privacy defaults, cache controls and project links. The existing font test used a local system font. No font or external catalog data was added.
- Installed an intermediate x86_64 debug build over stage 7 in the dedicated emulator. A synthetic library produced a verified 22-record backup. Theme-only replacement reported one applied and zero skipped, with a recovery point visible. The Android document picker exported and reopened a separate 22-record file. All seven synthetic books remained listed. A generated login was saved for an unreachable loopback catalog. The UI reported an offline error, and the test catalog was removed. Changed the cover limit to 33 MiB and back to 32. The emulator test preceded final wording, cancellation, lookup and preview cleanup changes.
- The final Windows binary opened in German. UI Automation verified the catalog entry control, backup action, storage data, project link, existing library, activity, synchronization and reader controls, build diagnostics and database health. Android package inspection found only arm64-v8a, version code 8, minimum SDK 30 and target 37. The manifest includes Internet, network state, the Tauri debug library's local network permission and the app-specific receiver permission. No broad storage permission was added.

## Debug artifacts

Both builds embed `c1525855216f`. Documentation is committed separately. Generated binaries and private test data remain outside version control.

| Artifact | SHA-256 |
| --- | --- |
| `src-tauri/target/debug/strigis-reader.exe` | `66829B6D2987DE537693E7B8238760795EA3E446CFE7AA189843C091CF883244` |
| `src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk` | `B54BF547343CB42C61638D7B38FF0041E622282891D6021C694746F9983F5763` |

## Remaining limits

- Support covers a practical subset of OPDS 1.x and 2.0. Only same-origin HTTPS direct acquisitions work. Redirects, external image and distribution hosts, OAuth, loans, DRM workflows, uncommon search templates and resumable background downloads are unsupported. Cancelling a blocked request can take time. Offline access covers downloaded books. Remote catalogs require connectivity.
- Backups omit book files, paths, art, catalog logins, imported fonts and cache policy. Re-add identical book files before restoring related records. File export and WebDAV are manual. Device retention includes unencrypted, credential-free recovery points. An encrypted WebDAV copy and a plain copy have separate slots. Read [limits and recovery](../BACKUP_FORMAT.md).
- Reader cache size measures text, excluding canvas and decoder allocations. The cache normally empties before opening settings. Removed thumbnails can fall back to typography. Database page reuse can delay visible disk savings. Cache cleanup intentionally leaves app-managed books and complete downloads on disk, including unreferenced copies.
- Commercial services, independent OPDS servers, real Nextcloud/WebDAV installations, physical ARM64 hardware, Windows backup file dialogs, OS browser handoff and release packaging still need validation. Optional AI services, extra cloud providers, biometric unlock and runtime plugins remain inactive.
- Non-fatal build messages include the SAX browser stream shim, PDF chunk size, MSVC linker output, Android Gradle deprecations and JDK native access during signature verification. See [testing](../TESTING.md) for reproduction and additional qualification steps.

Stopped after stage 8.
