# Preparing a Strigis Reader distribution

Use a clean Windows 11 x64 checkout, [the build environment](BUILD.md), Python 3.11+ and a trusted PowerShell 7 shell. Read the [release notes](../RELEASE_NOTES.md) and [stage 10 record](stages/10-release-report.md) for the actual status. The scripts build local files. Publishing and production signing are separate actions.

## Version and source

[release.json](../release.json) is the source of the [Semantic Version](https://semver.org/) and Android version code. Use a SemVer core with an optional prerelease identifier. Build metadata lives in build.json, outside filenames. The script limits the numeric core to Windows resource bounds. It rejects duplicate or decreasing versions and codes, leading zeros in numeric identifiers and invalid filenames. It checks all projections before writing. Run the following in the project root.

```powershell
python scripts/version.py
python scripts/test_release.py
# For a future approved version only, substitute the actual new version.
# python scripts/version.py --set 0.1.0-beta.3
```

The default increase is one. Supply --code only to reserve a larger unused integer. Compare it to every build already delivered through any channel before assigning a version. Review the release notes body, changelog and manifest diff. Commit the changes before packaging. The script synchronizes both Cargo files, package.json, Tauri configuration, Android fallbacks and the release heading. Tauri supplies the per-user NSIS installer and executable version strings. About and diagnostics read the same package version and build code. The Windows numeric resource core does not distinguish prereleases. Use the full ProductVersion and DisplayVersion strings and the recorded revision.

## Rebuild and validate

The default output is artifacts/{version}. To keep local test packages separate, set `$env:STRIGIS_RELEASE_ROOT = 'artifacts/releases'` in the same shell for packaging and verification. Each version directory must contain exactly the expected release files.

Use a neutral checkout path outside a personal profile. Rust may embed source paths in compiled diagnostics and debug symbols. Put CARGO_HOME in a dedicated non-personal location before fetching dependencies. Do not copy user configuration or credentials into the workspace. Use a new empty target directory per clean run and remove other generated ABIs from the Android staging area by moving them to a private build directory. Use one packaging process at a time. The portable and installed Windows builds use the same Cargo binary path. The script captures each before building the next. The Android Gradle clean between variants removes intermediate outputs after the debug APK has been copied.

```powershell
$env:CARGO_HOME = "$PWD/.tools/package-cargo"
./scripts/setup-dev.ps1
. ./scripts/environment.ps1
python scripts/version.py
python scripts/check-docs.py
pnpm audit
# Generate the local Tauri Gradle includes before invoking Gradle directly.
pnpm android
./src-tauri/gen/android/gradlew.bat -p src-tauri/gen/android :app:dependencies --configuration universalReleaseRuntimeClasspath --console=plain *> .tools/gradle-deps.log
python scripts/inventory.py
git diff --exit-code -- docs/dependencies.csv
python scripts/notices.py
# Run the complete regression suite in TESTING.md before accepting artifacts.
$env:CARGO_TARGET_DIR = "$PWD/src-tauri/target/release-$([guid]::NewGuid().ToString('N').Substring(0,8))"
./scripts/release.ps1
./scripts/release.ps1 -Part verify
```

Stop on any error or advisory. The inventory job sends public component names and versions to OSV. Check registry metadata changes before accepting an updated inventory. The release script collects local notices and locked MPL Rust source archives. See [third-party obligations](../THIRD_PARTY_NOTICES.md). Missing dedicated text files in the local package caches are listed in .tools/license-review.txt. Reconcile this list with the actual shipping targets. Include the notices archive with every authorized distribution.

Check compiled archives for both slash conventions and escaped local profile paths. Debug information can contain the absolute NDK header path. A neutral SDK location avoids this. For the local test APK on Windows, the following process-only settings remapped those paths while retaining debug symbols. Run in a fresh shell with the same CARGO_HOME and CARGO_TARGET_DIR used above. Use an NDK path without spaces and preserve any existing compiler options.

```powershell
. ./scripts/environment.ps1
$ndk = $env:NDK_HOME.Replace('\','/')
$env:CFLAGS_aarch64_linux_android = "$env:CFLAGS_aarch64_linux_android -fdebug-prefix-map=$ndk=/android-ndk".Trim()
$env:CXXFLAGS_aarch64_linux_android = "$env:CXXFLAGS_aarch64_linux_android -fdebug-prefix-map=$ndk=/android-ndk".Trim()
./scripts/release.ps1 -Part debug
./scripts/release.ps1 -Part finish
./scripts/release.ps1 -Part verify
```

Partial stages are windows, debug, android and finish. Only reuse outputs of one clean build at the same commit and version. The final directory is artifacts followed by the version. The versioned Windows installer, portable ZIP, ARM64 debug APK, unsigned release APK and unsigned AAB are accompanied by notices, a [CycloneDX 1.6](https://cyclonedx.org/docs/1.6/json/) JSON inventory, build metadata, release notes and SHA256SUMS.txt. The inventory includes tools, constraints and target alternatives. It is not a minimal binary dependency graph. Verification checks the file set, exact notes and inventory, checksums, installer version strings, archive integrity, matching native revisions, ARM64 ELF headers and segment alignment, Android SDK and permissions, debug signature and unsigned release state. Google [bundletool](https://developer.android.com/tools/bundletool) 1.18.3 is fetched with a pinned digest.

The ZIP copies of the credit and notice documents spell out source paths for repository-only files. Every included notice is compared with the prepared content during verification. Keep the matching checkout and generated NOTICES.txt when rerunning the verifier.

The local checksums identify one build. Git revisions, build clocks, debug keys and archive metadata can differ across machines. SOURCE_DATE_EPOCH can set the embedded timestamp in Unix seconds. Keep the checksum list from the actual distributed files. Never treat a separately rebuilt file as identical without comparing hashes.

## Windows

[The Tauri NSIS installer](https://v2.tauri.app/distribute/windows-installer/) targets the current Windows user. It can obtain WebView2 when missing. Close Strigis before upgrading. The installed profile uses the normal roaming and local application folders associated with io.github.cosciblog.strigisreader. Uninstall through Installed apps and leave the data removal option unselected to preserve the profile.

The separately compiled ZIP uses the Tauri appDirectoriesOverride root Data relative to the executable. It contains SQLite, managed copies, generated caches and the WebView2 profile. Extract all files into a writable, trusted private directory with WebView2 already installed. Use local storage with normal file locking. Do not share the profile, use a shared writable folder or start two copies on the same Data directory. Move it only after the app closes. External references may require relinking. DPAPI credentials are tied to the Windows account and environment. The OS may keep temporary data. No guarantee of trace-free execution or cross-account credential portability is made.

The Windows artifacts have no Authenticode signature. Use an approved trusted signing service before wider distribution. If signing is required, sign the app executable before generating its installer, sign the resulting installer, verify signatures and timestamps and regenerate hashes. Never place signing secrets in a repository or build log.

## Android review and manual signing

Minimum API 30, target and compile SDK 37, ARM64 only. Google currently lists API 36 or newer for ordinary new apps and updates in its [target policy](https://developer.android.com/google/play/requirements/target-sdk). Check the policy and Play Console again at submission. The target alone does not establish store compliance. Test a [16 KiB page-size](https://developer.android.com/guide/practices/page-sizes) system. Confirm application ID ownership and compatible keys for upgrades.

Use a separate controlled signing host. Read [Android app signing](https://developer.android.com/studio/publish/app-signing), [apksigner](https://developer.android.com/tools/apksigner) and the [command line guide](https://developer.android.com/build/building-cmdline). Use a protected keystore outside the checkout. Back it up securely. An upload key and the app signing key may differ. Never use a debug or unrelated project key. The commands below require explicitly supplied paths and aliases and prompt interactively for passwords. Choose a private empty destination outside the checkout. Do not enable shell tracing.

```powershell
. ./scripts/environment.ps1
$v = (Get-Content release.json -Raw | ConvertFrom-Json).version
$base = "artifacts/$v/Strigis-Reader-$v-android-arm64"
$tools = "$env:ANDROID_HOME/build-tools/37.0.0"
$keys = Read-Host 'Absolute path to approved app signing keystore'
$aliasName = Read-Host 'App signing alias'
$dest = Read-Host 'Absolute path to empty protected output folder'
$apk = "$dest/Strigis-Reader-$v-android-arm64.apk"
$aab = "$dest/Strigis-Reader-$v-android-arm64.aab"
& "$tools/zipalign.exe" -c -P 16 4 "$base-unsigned.apk"
if ($LASTEXITCODE) { throw 'APK alignment failed' }
& "$tools/apksigner.bat" sign --ks $keys --ks-key-alias $aliasName --out $apk "$base-unsigned.apk"
if ($LASTEXITCODE) { throw 'APK signing failed' }
& "$tools/apksigner.bat" verify --verbose --print-certs $apk
if ($LASTEXITCODE) { throw 'APK signature failed' }
$upload = Read-Host 'Absolute path to approved upload keystore'
$uploadAlias = Read-Host 'Upload alias'
jarsigner -keystore $upload -signedjar $aab "$base-unsigned.aab" $uploadAlias
if ($LASTEXITCODE) { throw 'Bundle signing failed' }
jarsigner -verify -verbose -certs $aab
if ($LASTEXITCODE) { throw 'Bundle signature failed' }
java -jar .tools/bundletool-all-1.18.3.jar validate "--bundle=$aab"
if ($LASTEXITCODE) { throw 'Bundle validation failed' }
Get-FileHash -Algorithm SHA256 $apk,$aab
```

Compare certificate fingerprints with the approved identities, check the signers on every bundle entry, and test fresh install, upgrade, process death, storage permissions, notifications and scheduled work on disposable devices. Generate device APK sets from the signed bundle using bundletool and the appropriate test signing setup. A debug install usually cannot be upgraded by a different signing identity. Export and verify data first. Never uninstall a real profile for a test.

## CI, tags and publication

The [workflow](../.github/workflows/validate.yml) runs verification and local packaging for branches, pull requests, manual runs and v-prefixed tags. It has read-only repository access, pinned action commits, no stored checkout credentials, no signing secrets and no publishing step. The tag path checks an annotated tag, the release.json projection and the exact checked-out commit. Earlier reachable version tags must have lower versions and codes. Restrict creation of v-prefixed tags to maintainers using repository rules. This checks tag identity. It does not authenticate the maintainer. Apply independently verified maintainer signatures if required by repository policy.

Only after validation, create the approved annotated version tag locally on the intended source revision. Verify its target and metadata. A future authorized tag push would retain CI artifacts for seven days. Treat CI artifacts as visible to anyone allowed to read that run. Production signing needs a separately reviewed protected environment and approved key custody. Confirm the [acceptance checklist](ACCEPTANCE.md), licensing, screenshots, package identity, release notes and final hashes before requesting separate publication approval. Do not upload debug, unsigned, private or unreviewed materials to a public release or Play.
