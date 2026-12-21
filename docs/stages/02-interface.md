# Stage 2 completion report

**0.1.0-alpha.2 · Build 2 · 2026-12-21 · feature/adaptive-interface**

Started from the clean stage 1 commit eb2bc60 after reading the instructions, architecture, context, roadmap, development log and prior report. The explicit stage 2 brief superseded the proposed library-first sequence. Implementation commit **5ba478f63f58** is embedded in the debug builds. Documentation follows in a separate commit. No push or publication.

## Delivered

- Original logo preserved at assets/design/logo-01.png with SHA-256 `26705A549298025246A993FD11E6ED3EE66C63705B7C35A3C5B3E6DF6C458A8C`. New transparent owl variation, native icon sizes, splash resources and offline twilight illustration.
- Ten main destinations plus developer diagnostics under Settings. Home has empty reading sections. Seven future destinations and six future settings categories explicitly describe planned behavior.
- Fourteen settings sections, accessible appearance and text controls, reset confirmation, automatic or manual German and English, start page selection and versioned settings migration. See [architecture](../ARCHITECTURE.md) and [ADR 0002](../decisions/0002-interface.md).
- Read-only diagnostics with masked paths and actual native schema. English project license and upstream notices are available offline.

## Verification

Used the [stage 1 Windows toolchain](01-bootstrap.md) with Node 26.15.1, pnpm 11.25.0, Rust 1.97.1, Tauri CLI 2.13.1, OpenJDK 25, Android SDK 37 and NDK 29.0.14206865. Added @lucide/vue 1.94.0 and @tauri-apps/api 2.13.0 with exact pins and disabled install scripts.

| Command or flow | Result |
| --- | --- |
| pnpm format and pnpm lint | Passed, 27 files checked |
| pnpm build including vue-tsc --noEmit | Passed, production JS 70.08 kB gzip |
| pnpm test | 8 passed |
| pnpm e2e | 14 passed in Playwright with installed Edge |
| cargo fmt --check and cargo clippy --locked --all-targets -- -D warnings in src-tauri | Passed |
| cargo test --locked in src-tauri | 4 passed, including diagnostics redaction |
| pnpm audit and python scripts/inventory.py | No known matches in the checked set. Inventory contains 140 npm, 385 Cargo and 80 Maven entries |
| pnpm windows | Built a debug executable with local assets |
| Windows launch and scoped UI Automation | Responsive window, storage.ready event. Opened Über die App → Diagnose and found the actual version, commit, x86_64, Tauri 2, database filename and info level |
| pnpm android | Built the ARM64 debug APK. Checked for the implementation hash inside the packaged Rust library |
| aapt2 dump badging and apksigner verify --verbose | Application ID io.github.cosciblog.strigisreader, versionName 0.1.0-alpha.2, versionCode 2, min SDK 30, target 37, arm64-v8a, launchable activity and verified v2 signature |

The Browser plugin was unavailable. Playwright used the production preview at http://127.0.0.1:4173. Tested desktop 1440×960 and phone 360×740, plus 320×680, 820×390, 768×1024 and 1180×800. Verified title, meaningful content, keyboard and touch-sized controls, all navigation destinations, planned labels, language switching, manual and system theme changes, custom accent, density, 150% font scale, reduced motion, high contrast and persistence across reloads. Tested invalid and newer documents, legacy migration and a confirmed reset. The main flow blocked non-preview requests and reported no app console errors or warnings. Screenshot review caught crowded German phone navigation. Moving Favorites to More and using icons at very large scales resolved the wrapping issue.

## Local artifacts

| Ignored file | SHA-256 |
| --- | --- |
| src-tauri/target/debug/strigis-reader.exe | 6C14B03C58A40ED9B90914C8F4830120B563417A9BF55B20D07BD3018A4ECC6F |
| src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk | 557669ECE2480661CF5AE9B29068CCF00F88D756533B6E79B4D39B166DF1B02A |

## Limits and next step

ADB reported no connected device. The native Android splash, back behavior, rotation, device color picker and foldable hinge handling remain unverified. A desktop accessibility-tree smoke test does not replace a screen reader audit. WebView support for modern CSS can vary. The Android template still emits Gradle and Java deprecations, Tauri uses its copy fallback for denied Windows symlinks, and MSVC emits informational linker output. No OS security changes were made. Remote CI has not run. Review artwork rights and release notices before distribution.

The application has no working book ingestion, reader, catalog, backup or sync service. The proposed next stage is local libraries and file access, subject to a new brief. Work stops at stage 2.
