# Building on Windows 11 x64

Use PowerShell 7 from the repository root. Initial setup, dependency resolution and the first Gradle build require internet access. Packaged startup works locally.

## Prerequisites

- Install [Git](https://git-scm.com/download/win), [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) with Desktop development with C++, x64 MSVC and Windows 11 SDK, and [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) if missing. Use [rustup](https://rustup.rs/) with stable x86_64-pc-windows-msvc, rustfmt and Clippy. The tested Rust version is 1.97.1. See [Tauri's setup guide](https://v2.tauri.app/start/prerequisites/). Edge is needed for Windows browser tests. GitHub CLI is optional.
- The setup script selects Node 26.15.1 or downloads the verified x64 ZIP from nodejs.org into .tools. It uses pnpm 11.25.0 or installs that version under .tools/pnpm using npm. It restores locked packages without lifecycle scripts. No machine PATH changes are made.
- For Android, install [JDK 25](https://adoptium.net/temurin/releases/) and [Android Studio or command-line tools](https://developer.android.com/studio). Set JAVA_HOME to the JDK root and ANDROID_HOME to the SDK root for this shell. Accept SDK licenses interactively if necessary. Install these packages in SDK Manager or run the following command.

```powershell
& "$env:ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager.bat" 'platform-tools' 'platforms;android-37.0' 'build-tools;37.0.0' 'ndk;29.0.14206865'
```

The environment script discovers the standard Windows SDK location under the user profile, selects the pinned NDK there unless NDK_HOME is set, and checks for a compatible JDK. Setup adds missing Android targets via rustup. The checked-in Gradle wrapper downloads its verified distribution on first use.

## Commands

```powershell
./scripts/setup-dev.ps1
. ./scripts/environment.ps1
./scripts/check-environment.ps1
pnpm tauri dev
```

Use `-DesktopOnly` on both setup and validation to skip Android. Dot-source environment.ps1 in each new shell. Stop the dev server before packaging.

| Command | Result |
| --- | --- |
| `pnpm dev` | Vite UI preview on localhost port 1420 without the native host |
| `pnpm build` | Type-checked production assets in dist/ |
| `./scripts/release.ps1 -Validate` | [Local release checks and packaging](RELEASING.md) with one frontend build and a reusable Cargo target |
| `pnpm windows` | src-tauri/target/debug/strigis-reader.exe with embedded assets |
| `pnpm android` | Signed ARM64 APK in artifacts/{version} on the signing host. Requires the [local signing identity](RELEASING.md) |
| `pnpm tauri android dev` | Interactive development on an authorized device or emulator |

The APK task passes `--target aarch64`. For unsigned compilation without the signing identity, use `pnpm tauri android build --apk --target aarch64`. The output under Gradle's universal/release folder cannot be installed directly. When switching architectures check for stale generated libraries under app/src/main/jniLibs and verify the actual ABI with aapt2. A Windows symlink warning is harmless when Tauri confirms a successful copy. Leave system security settings intact. VersionName comes from Tauri. The Android versionCode also identifies the local milestone build on Windows. Beta.48 uses code 56. Run [the distribution procedure](RELEASING.md) to create the x64 installer, portable ZIP and Android release artifacts. Publication is separate.

Beta.25 through beta.29 use schema 15 for OPDS library links. Beta.30 through beta.39 use schema 16 for offline folders, transfer policy, cache usage and OPDS search. Beta.40 through beta.48 use schema 17 for per-library folder view preferences. Back up the closed profile before upgrading. Use a separate portable directory for tests because beta.39 cannot reopen a migrated profile.

Beta.24 migrates to schema 14 for expanded cache limits. Test in an isolated profile and back up the profile before upgrading. Earlier builds cannot open a newer schema. Beta.13 through beta.23 upgrade the database to schema 13 for application-wide synchronization. Beta.10 through beta.12 upgrade the database to schema 12 for shared Cloud connections and per-library startup refresh. Back up the entire closed profile before testing. Beta.6 through beta.9 use schema 10. Starting any of these versions upgrades older catalogs. Beta.5 uses schema 9. Beta.3 and beta.4 use schema 8. Beta.1 and beta.2 use schema 7. A binary expecting a lower schema will refuse to open the database. Use disposable profiles for rollback testing.

Installed offline voices are optional at runtime. Builds require no speech packs, network API keys or extra fonts. The Windows target enables speech, streams, display and power APIs on the existing windows crate. The Android manifest queries installed TTS services. Speech requires no additional device permission. On Android 17 and later the user can request LAN access for [network folders](NETWORK_FOLDERS.md).

The Rust build script embeds the current Git commit when available. The build timestamp is read from SOURCE_DATE_EPOCH in seconds when provided, otherwise from the build script clock. Diagnostics shows the revision at compilation time. A later documentation commit will have a different hash.

To regenerate icons, run `pnpm tauri icon assets/design/icon.json -o .tools/stage2-icons`. Copy the generated icon.ico, icon.png, 32x32.png and 128x128.png to src-tauri/icons, and the contents of the generated android folder into src-tauri/gen/android/app/src/main/res. Keep the existing source artwork intact.

Stage 7 uses the installed Android NDK and MSVC to build ring. No account, private key or server configuration is needed at build time. For the optional HTTPS test, install Python 3 and OpenSSL with support for `req -addext`. Android adds ACCESS_NETWORK_STATE for opt-in sync network policy and a JobService protected by BIND_JOB_SERVICE.

Stage 8 reuses the platform pickers and network stack. The Windows build enables shell APIs for the fixed project links. No catalog, credentials or new permissions are required to build. Stage 9 enables profiling and system APIs on existing crates. No additional device permissions are needed. For a fresh build, point CARGO_TARGET_DIR at a new directory for this shell and run the Gradle :app:clean task before building. Locate the Windows executable under that target directory. See [testing](TESTING.md) and [the beta report](stages/09-beta.md).

## Distribution environment

Use Python 3.11 or newer and a network connection for the first NSIS and bundletool downloads. Tauri validates its installer source downloads. The distribution verifier checks the bundletool JAR digest. Python scripts use the standard library. The [release guide](RELEASING.md) describes the clean rebuild and includes Android signing instructions. A standalone development build will include checked-in licenses. The distribution build also generates the additional package collection locally.
