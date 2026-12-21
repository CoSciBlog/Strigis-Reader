# Stage 10 · Distribution and release assessment

2026-12-21 · 0.1.0-beta.2 · Android code 10 · codex/release-0.1.0-beta.2

**Prerelease only.** Prepared locally. No stable release, GitHub publication, remote push or store submission. The review began from stage 9 at c65b8b5. Reviewed the repository, all prior stage reports, permanent instructions, architecture, development history, feature matrix, acceptance criteria, risk reports and redistribution inventory. Release tooling is in 6690df4 and the PowerShell argument correction in 3ef1debbc06c. The Windows verifier correction in e14f22bc7c9d is the final build revision.

## Readiness by stage

| Stage | Implemented and reviewed | Outstanding evidence or scope |
| --- | --- | --- |
| [1](01-bootstrap.md) | Offline Tauri shell, locked builds, migrations and CI | No hosted CI results for this branch. Confirm ID and artwork rights before publication. |
| [2](02-interface.md) | English and German, adaptive navigation, theming, density and accessibility settings | TalkBack, Narrator and physical tablet and hinge review pending. |
| [3](03-libraries.md) | Local libraries, scanning, grouping, references, copies, metadata edits and cover cache | More SAF providers and removable storage need physical checks. No online metadata client. |
| [4](04-reader.md) | One active adapter, navigation, restoration, search and safe rendering in supported subsets | Limited Kindle compression, EPUB styling and FB2 features. No DRM, PDF reflow, OCR, CBR or DJVU. |
| [5](05-reading-profiles.md) | Profiles, gestures, controls, widgets, local speech and speed reading | Android voice output, controllers and platform-specific display behavior need wider testing. |
| [6](06-reading-data.md) | Sessions, progress, notes, highlights, statistics, goals and private exports | Ranges require unchanged reflowable text and supported WebView APIs. |
| [7](07-synchronization.md) | Optional WebDAV and Nextcloud profiles, offline queue, conflict review and encryption | Independent production servers, credential rotation and OEM job limits pending. No original-file uploads. |
| [8](08-catalogs-recovery.md) | OPDS, local and WebDAV backup, previews, selective restore and storage controls | Same-origin direct acquisitions. External providers, commercial catalogs and damaged-device recovery require wider acceptance. |
| [9](09-beta.md) | Optional diagnostics, redacted support ZIP, profile workloads and regression checks | Error capture is best effort. Long physical low-memory runs remain open. |
| 10 | Version synchronization, Windows and Android packaging, validation scripts, workflow, notices and release notes | Signing, final rights clearance, physical hardware and authorized publication remain open. |

See the [feature matrix](../FEATURE_MATRIX.md), [manual device checks](../ACCEPTANCE.md), [beta security review](../security_best_practices_report.md), [release notes](../../RELEASE_NOTES.md) and [distribution instructions](../RELEASING.md).

## Verification on Windows 11 x64

The clean run used the [documented environment](../BUILD.md), frozen dependency locks and a fresh Cargo target for the distributions. Gradle cleaned the application between Android variants. Local tool and dependency caches were reused. Node 26.15.1, pnpm 11.25.0, Rust 1.97.1 MSVC, JDK 25, Gradle 9.9.2, Android Build Tools 37.0.0 and NDK 29 were used. The application reports Tauri 2.13.1 and SQLite 3.55.0.

| Check | Result |
| --- | --- |
| Setup and build | setup-dev.ps1 passed including WebView2, MSVC and Android prerequisites. Biome format and lint covered 91 files. vue-tsc, Vite, rustfmt and locked Clippy across all targets with warnings denied passed. |
| Frontend | 27 Vitest tests passed in six files. All 72 Playwright cases passed in Edge using Vite preview on 127.0.0.1 port 4173 at 1440 × 960 and 360 × 740 with touch. The browser tests simulate native IPC. |
| Native | 50 Rust tests passed, zero ignored, including scale workloads, local HTTPS endpoints, reading data, recovery, diagnostics, DPAPI and platform integration. Included normally ignored tests, serialized to isolate shared resources. |
| Distribution | Six Python tests passed for version handling, package identity, notice links and verification. A separate version update in a temporary copy confirmed automatic and explicit code increases and rejection of stale metadata, repeated codes and downgrades. actionlint 1.7.12 passed. Reviewed pinned actions, read-only permissions, tag validation and artifact retention. Hosted Actions and production signing were not run. |
| Dependencies | pnpm audit returned zero findings. The release dependency resolution and OSV lookup recorded 673 entries with no advisory IDs returned. Component inventory unchanged. Results are limited to the queried versions and sources. |

Commands and reproduction steps are in [TESTING.md](../TESTING.md) and [RELEASING.md](../RELEASING.md). The single-argument invocation error found during packaging was corrected before the clean build. A first packaging run exposed a false stale-revision warning. The optimized x64 compiler materializes the twelve characters in two adjacent instructions. The verifier now checks the full instruction sequence or the contiguous identifier and rejects altered fragments. The final clean build used a neutral Cargo directory with 433 verified crate archives to avoid embedding a personal cache path.

### Windows results

- The per-user x64 NSIS installer upgraded a test installation packaged from the existing beta.1 debug executable. Checked beta.1 first, then upgraded and checked beta.2. Also ran a separate fresh install of beta.2. Both installations launched, displayed the product name and icon and exposed About and Diagnostics with version 0.1.0-beta.2, the matching build revision, x86_64 and schema 7. The initial run needed a retry while WebView2 populated the accessibility tree. Both installer paths passed on the final rebuild.
- Verified uninstall registration and removal for each run. The closed catalog SHA-256 stayed unchanged through upgrade, launch, uninstall, reinstall and second uninstall. The data deletion option stayed off. WebView2 was already installed. No offline test of the missing-runtime bootstrapper.
- Extracted the separate portable ZIP to a writable test directory and launched without setup. Verified adjacent Data storage, isolated WebView profile, both SQLite databases, language persistence across restart, About, notices, the synthetic library and reading view. The three Windows screenshots in the [README](../../README.md) match captures from the final executable byte for byte. DPAPI protection depends on the Windows account and environment. Portable profiles may require new credentials after a move.
- No Authenticode signature. NSIS covers the installer requirement. MSI and Windows ARM64 were not qualified.

### Android results

- Application ID io.github.cosciblog.strigisreader. Android 11 minimum (API 30), compile and target 37. The [release guide](../RELEASING.md) records the current Play target policy and the required submission-time review. Reviewed adaptive icons, launch resources, Android 12 splash configuration, document grants, lifecycle hooks and the non-exported sync job. JobScheduler can delay background work. User-selected file and tree grants avoid broad storage permissions.
- On a separate API 36 x86_64 emulator, upgraded the earlier debug install in place with a test-only build of 3ef1debbc06c. The only subsequent code edits were to the packaging verifier and its tests. The device reported code 10 and beta.2. About showed the expected revision. Seven synthetic titles, five prior sessions and English preferences survived. Opened an EPUB in the Android System WebView, checked reader diagnostics with zero rendering failures, backgrounded the app, force-stopped it and relaunched. The catalog was still available, the session count was six and the read-only database check passed with seven of seven migrations.
- The [Android screenshot](../screenshots/android.png) comes from that emulator. All four captures use original fixtures and were visually reviewed for private information. The x86_64 build is excluded from distribution. No physical ARM64 launch, signed bundle delivery or minimum-API device run was possible here.

### Performance and user experience

The debug workload took 162 ms for 3,000 thumbnails and 256 ms for five refreshes of 3,003 pending records with zero writes. Reading 800 parts of the synthetic 30 MB EPUB took 488 ms. Twenty reads of a 63 MB CBZ took 13.24 s. Large comic decode costs merit more profiling. These single-machine figures include concurrent build load. They do not predict mobile performance.

The shell and reader worked on the two browser sizes and native test surfaces. Assistive technology, device keyboards and physical hinge layouts remain open. Vite reported browser externalization and large chunks including PDF support. Gradle reported deprecated configuration and Java 8 source compatibility. Review these before the next toolchain upgrade. The debug APK includes debug symbols and is substantially larger than production.

## Security and licensing

The [beta review](../security_best_practices_report.md) still applies. Reading is local. Network features require user setup. Production catalog and sync requests require HTTPS. Preserve Windows DPAPI and Android Keystore protection and keep exported ZIPs, plaintext backups and portable profiles private. No signing material was supplied for production. The workflow consumes no signing secrets and publishes no release. Debug APKs allow inspection and must stay on trusted test devices.

Original code uses [MIT](../../LICENSE). The [notices](../../THIRD_PARTY_NOTICES.md) and [component list](../dependencies.csv) cover 160 npm, 433 Cargo and 80 Maven entries, including tool and platform alternatives. The generated notice text contains 302 distinct texts for 521 entries. The remaining 60 npm, 35 Cargo and 57 Maven entries had no dedicated text extracted by this pass. Some are build-only, other targets or covered by shared terms. All 57 Maven entries list Apache-2.0. Comparing normal Cargo dependency trees narrows the Rust review to alloc-stdlib and selectors on both targets, webview2-com and webview2-com-sys on Windows, and ndk, ndk-context and ndk-sys on Android. Review .tools/license-review.txt against the actual binaries and bundled JavaScript before redistribution. The notices archive includes five original MPL-covered Cargo sources matched to the lockfile. Retain all applicable upstream notices, licenses and covered sources. The inventory check does not establish full license compatibility. Final legal and artwork clearance is outstanding.

## Build outputs and checksums

The local build directory is `artifacts/0.1.0-beta.2/` in the workspace. Its contents are ignored by Git. The packages use commit `e14f22bc7c9d98d748cc648e094587b89e1e0fa5`. The local annotated tag `v0.1.0-beta.2` covers the subsequent packaging checks, documentation and checksum record. No application source or binary build configuration changed after compilation. The ZIP packaging step converts links to source-only artwork and the repository security report into plain repository references. The repackaged portable executable was checked byte for byte against the tested copy. The original, reviewed binaries and their build.json retain the actual build revision. A CI rebuild from the tag will embed a different revision.

| Output | Local verification |
| --- | --- |
| Windows x64 setup | Per-user NSIS release. Product name, file and product versions, executable icon and live diagnostics checked. 7-Zip passed the NSIS integrity test. The extracted payload matched the installed binary SHA-256. |
| Windows x64 portable | Optimized, separate portable configuration. Verified ZIP integrity, revision and launch with WebView2. Opened NOTICES.txt in About and confirmed the extra texts loaded. |
| ARM64 debug APK | Test key only. Android signature scheme v2 verified, debuggable, local network access and cleartext enabled for development. OS backups disabled. Rebuilt with 26 NDK path references mapped to a neutral directory and retained DWARF symbols. |
| ARM64 production APK | Unsigned by design. Application ID, version, API range, ABI, permissions, backup and cleartext flags, non-debug state, ZIP integrity, native plugins and alignment checked. |
| ARM64 production AAB | Unsigned by design. bundletool 1.18.3 validation, base manifest and native payload passed. Bundle configuration reported PAGE_ALIGNMENT_16K. |
| Supporting files | Verified release notes and build metadata. Checked the notices ZIP, covered source archives, CycloneDX 1.6 inventory and checksums. The JSON inventory also passed a separate schema check against CycloneDX 1.6. |

All mobile outputs contain the ARM64 library and the expected revision. Both APKs passed zipalign with 16 KiB native alignment. The ELF load segments passed the 16 KiB check in both APKs and the AAB. Production declares INTERNET, ACCESS_NETWORK_STATE and the package-scoped dynamic receiver permission. No broad storage permission, OS backup, cleartext traffic or debug access is enabled in production. These inspections do not establish device performance or Play acceptance.

Checked the intended Git changes and archive members for credentials, user books, databases and local profile paths. Checked 21 local references in each ZIP. Reviewed the four screenshots. The final change set contains only source, build configuration, tests, licenses, release information and documentation. Generated binaries and private test state are excluded. Checked links across 40 Markdown documents, including 270 local references and 61 distinct HTTPS URLs.

### SHA-256

The first nine lines match SHA256SUMS.txt. The last line records the digest of that file separately. Hashes identify the local files and provide no publisher authentication.

```text
e213ebcb371f7c85c28f1927244636eb22e83b598b7b74687de132407b7528e0  build.json
cbe355e916f14dae27b694b5e371f190380fe673700039855f0b400c4d4a1dda  RELEASE_NOTES.md
497d2e395c4cf54fd5987f0509be21f7e652bd128744d393f2a70b93b74694b8  Strigis-Reader-0.1.0-beta.2-android-arm64-debug.apk
ed5b81f03ed9ec0eb205e21ba11e5a72bce3e4878f2bb97d53b1738f8b98858d  Strigis-Reader-0.1.0-beta.2-android-arm64-unsigned.aab
e9a23eab994923311fedd2ce04b446b07edf5914a12e62f6f367a9ff3f74c10f  Strigis-Reader-0.1.0-beta.2-android-arm64-unsigned.apk
6c5406a556cd1284ece856644028bc49ff583422232afb8223265f5892d94ca8  Strigis-Reader-0.1.0-beta.2-notices.zip
dab898d8731c3d425b9006cf1d32dc2e2a0815606ecaedb1866ff10a10ccffce  Strigis-Reader-0.1.0-beta.2-sbom.cdx.json
57b6129d7e3162c4459f9acd723607563b0f87210d7ca023ae53a438736994de  Strigis-Reader-0.1.0-beta.2-windows-x64-portable.zip
9678d1ea3db2428a96c477dab5926996f54cbfcfe3720bcd4bdb8495f596aa17  Strigis-Reader-0.1.0-beta.2-windows-x64-setup.exe
ee36d7576a515c0a76779961d43193d93506a1f04bc51c970b51271c159c137b  SHA256SUMS.txt
```

## Steps remaining before public distribution

1. Confirm ownership of the repository, application ID, source logo and other artwork. Review the [security findings](../security_best_practices_report.md), notices, outstanding package list and license obligations against both native targets and the production web bundle. Obtain any missing texts and permissions. Distribute applicable source archives and notices with the binaries.
2. Run the [device checklist](../ACCEPTANCE.md) with disposable test data. Cover ARM64 Android 11 and a current target device, 16 KiB pages, tablet, foldable, rotation, SAF grant loss, process death, background job restrictions, offline voices, TalkBack and Windows Narrator. Verify WebView2 bootstrap on a clean Windows image, credential protection, upgrade, recovery, low memory and sustained reading. Exercise independent OPDS, WebDAV and Nextcloud servers, including expired credentials and conflicting offline edits. Record results and fix regressions before considering stable.
3. Review [the release workflow](../../.github/workflows/validate.yml) in the intended repository. Restrict tag creation, verify the maintainer and enable hosted CI only with approval. Run the complete workflow on the approved source. Review warnings and check the artifacts again. No tag push, remote workflow, GitHub Release or Play upload occurred here.
4. Choose an approved new version and unused higher Android code for any subsequent release. Use the [version and packaging procedure](../RELEASING.md) to commit the synchronized metadata, perform clean builds and repeat the tests. Never repoint an existing tag. Any rebuild, including from the documentation commit, needs its own revision record and fresh checksums.
5. On a controlled signing host, use reviewed keys provided through secure mechanisms. Sign and timestamp the Windows executables and installer. Follow the [APK and AAB commands](../RELEASING.md) with the correct app and upload identities. Verify signer fingerprints, bundle validation, device-generated APK sets, clean installs and upgrades. Review current Play requirements and declarations before any submission.
6. Recalculate hashes for the actual signed files. Confirm the SBOM, notices, release notes, screenshots and upgrade warnings still match. Obtain explicit authorization before pushing any branch or tag, sharing artifacts, publishing a GitHub Release or submitting to a store. Do not publish these unsigned binaries or the debug APK.

Stage 10 ends with local prerelease preparation.
