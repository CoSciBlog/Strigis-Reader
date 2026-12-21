# Stage 1 completion report

**0.1.0-alpha.1 · 2026-12-21 · feature/project-bootstrap**

The baseline was main at ff6ce15, origin git@github.com:CoSciBlog/Strigis-Reader.git. The only tracked file was README.md. The original untracked logo is included unchanged with SHA-256 `26705A549298025246A993FD11E6ED3EE66C63705B7C35A3C5B3E6DF6C458A8C`. The stage delivers a local launch screen, preferences, database startup, validation scripts and CI configuration. No push, tag or release.

## Environment

| Area | Versions and decisions |
| --- | --- |
| Windows 11 x64 | Git 2.56.1.windows.2, GitHub CLI 2.101.0, MSVC 14.52.37025, Windows SDK 10.0.26100.0, WebView2 159.0.4402.72 present |
| Frontend | Existing Node 26.5.1 left intact. Selected local Node 26.15.1 LTS, existing pnpm 11.25.0, Vue 3.5.48, Pinia 4.1.1, Vue I18n 11.5.2, TypeScript 6.0.3, Vite 8.4.4 |
| Validation | Biome 2.6.11, vue-tsc 3.4.3, Vitest 5.1.2, Playwright 1.66.1, Python 3.15.3 for inventory |
| Native | rustup 1.29.0, Rust and Cargo 1.97.1 MSVC, Clippy and rustfmt, all four Android targets installed. Project-local Tauri CLI and Rust crate 2.13.1, tauri-build 2.8.1, rusqlite 0.44.0, bundled SQLite 3.55.0 |
| Android | Existing OpenJDK 25 selected for the shell. SDK platform 37.0, Platform Tools 37.0.1, Build Tools 37.0.0, NDK 29.0.14206865. Downloaded Gradle 9.9.2 via wrapper. AGP 9.5.2, Kotlin plugin 2.2.10 |

No administrator installation or restart was needed. [Architecture decisions](../decisions/0001-foundation.md) explain the scope and pins. See [the full inventory](../dependencies.csv).

## Commands and results

| Check | Observed result |
| --- | --- |
| git status, log, remote -v, switch -c feature/project-bootstrap | Inspected initial tree and isolated changes locally |
| pnpm install --ignore-scripts, pnpm tauri android init --ci, pnpm tauri icon assets/design/logo-01.png -o src-tauri/icons | Generated locks, native scaffold and icons |
| ./scripts/setup-dev.ps1 twice, including check-environment.ps1 | Both completed, prerequisites verified |
| pnpm format, pnpm lint, pnpm build including vue-tsc --noEmit | Passed, type-checked production assets in dist/ |
| pnpm test | 3 Vitest tests passed |
| pnpm e2e | 4 Playwright tests passed in Edge at 920×720 and 360×740 |
| cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked in src-tauri | Passed, 3 migration tests |
| pnpm windows | Built x64 debug application. Started with no dev server, saw responsive Strigis Reader window, storage.ready event and SQLite quick_check ok at user_version 1. Closed test process |
| pnpm android | Built ARM64 debug APK. Rebuilt after Jackson update. aapt2 confirmed min 30, target 37, versionName 0.1.0-alpha.1, code 1 and launch activity. apksigner verify passed v2 |
| pnpm audit, cargo metadata --locked, Gradle runtime dependencies, python scripts/inventory.py | No pnpm audit findings. OSV initially flagged Jackson 2.15.3. Final 603 entries returned no matches |
| adb devices | No connected device. Native Android runtime testing pending |

Browser plugin unavailable. Playwright used the installed Edge browser at http://127.0.0.1:4173. Checked title, visible heading and version, layout, German and dark mode selection, persisted reload, keyboard navigation, blocked external traffic, corrupt preferences and visible recovery. No app console errors, warnings or error overlay appeared in the main flow. Compared desktop and phone screenshots and fixed dark logo contrast. Phone emulation does not cover native Android behavior.

## Local development artifacts

| File | SHA-256 |
| --- | --- |
| src-tauri/target/debug/strigis-reader.exe | E69225B27400E2A1BE31BE09B564BF69C6E7C565BEACBD8BF6B2F780215CEF0D |
| src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk | 01202CAF8EBD64EC063B2095FEBCB8D747B71BBF0AACA0EAFFA47D5BF52C7421 |

These are ignored local files. Hashes identify this run. Debug signatures and build inputs may differ on other machines.

## Limitations and handoff

The Android template uses deprecated Gradle variant APIs and Java 8 source settings. Review before Gradle 10. Windows denied symlink creation and Tauri copied the library successfully. MSVC emitted informational linker output. JDK 25 warned about future restricted native access in apksigner. No security settings were changed.

GitHub Actions is prepared and has not run remotely. GitHub CLI lacked a session. No credentials were required for local verification. Tablet, foldable, assistive technology and real Android checks remain open. No installer, AAB, release signing or publication was attempted. Confirm artwork rights, package ID and full redistribution notices before release. File reading, libraries and synchronization are outside this stage.

The proposed next stage is local library storage and file access, subject to a separate request.
