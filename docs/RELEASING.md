# Preparing a Strigis Reader distribution

Use a clean Windows 11 x64 checkout, [the build environment](BUILD.md), Python 3.11+ and a trusted PowerShell 7 shell. Read the [release notes](../RELEASE_NOTES.md) and [stage 10 record](stages/10-release-report.md) for the actual status. The scripts build local files. Local release packaging signs Android builds. Publication is a separate action.

## Version and source

[release.json](../release.json) is the source of the [Semantic Version](https://semver.org/) and Android version code. Use a SemVer core with an optional prerelease identifier. Build metadata lives in build.json, outside filenames. The script limits the numeric core to Windows resource bounds. It rejects duplicate or decreasing versions and codes, leading zeros in numeric identifiers and invalid filenames. It checks all projections before writing. Run the following in the project root.

```powershell
python scripts/version.py
python scripts/test_release.py
# For a future approved version only, substitute the actual new version.
# python scripts/version.py --set 0.1.0-beta.5
```

The default increase is one. Supply --code only to reserve a larger unused integer. Compare it to every build already delivered through any channel before assigning a version. Review the release notes body, changelog and manifest diff. Commit the changes before packaging. The script synchronizes both Cargo files, package.json, Tauri configuration, Android fallbacks and the release heading. Tauri supplies the per-user NSIS installer and executable version strings. About and diagnostics read the same package version and build code. The Windows numeric resource core does not distinguish prereleases. Use the full ProductVersion and DisplayVersion strings and the recorded revision.

## Rebuild and validate

The default output is artifacts/{version}. To keep local test packages separate, set `$env:STRIGIS_RELEASE_ROOT = 'artifacts/releases'` in the same shell for packaging and verification. Each version directory must contain exactly the expected release files.

Use a neutral checkout path outside a personal profile. Rust may embed source paths in compiled diagnostics and debug symbols. Put CARGO_HOME in a dedicated non-personal location before fetching dependencies. Do not copy user configuration or credentials into the workspace. Use a new empty target directory per clean run and remove other generated ABIs from the Android staging area by moving them to a private build directory. Use one packaging process at a time. The portable and installed Windows builds use the same Cargo binary path. The script captures each before building the next. Gradle cleans the Android build before generating release inputs.

```powershell
$env:CARGO_HOME = "$PWD/.tools/package-cargo"
./scripts/setup-dev.ps1
. ./scripts/environment.ps1
python scripts/version.py
python scripts/check-docs.py
pnpm audit
# Generate the local Tauri Gradle includes before invoking Gradle directly.
pnpm tauri android build --apk --target aarch64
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

Check compiled archives for both slash conventions and escaped local profile paths.

Partial stages are windows, android, finish and verify. Use a single version, revision and target directory throughout. The final set contains one signed ARM64 APK, the Windows installer and portable ZIP, notices, SBOM, build metadata, release notes and SHA256SUMS.txt. The Gradle output keeps the unsigned AAB for a separate, future Play workflow. The verifier checks package identity, native revision, ABI, alignment, permissions, the signing certificate, checksums and the complete distribution file list. The unsigned bundle is validated during the Android step with a digest-pinned [bundletool](https://developer.android.com/tools/bundletool).

The ZIP copies of the credit and notice documents spell out source paths for repository-only files. Every included notice is compared with the prepared content during verification. Keep the matching checkout and generated NOTICES.txt when rerunning the verifier.

The local checksums identify one build. Git revisions, build clocks and archive metadata can differ across machines. SOURCE_DATE_EPOCH can set the embedded timestamp in Unix seconds. Keep the checksum list from the actual distributed files. Never treat a separately rebuilt file as identical without comparing hashes.

## Windows

[The Tauri NSIS installer](https://v2.tauri.app/distribute/windows-installer/) targets the current Windows user. It can obtain WebView2 when missing. Close Strigis before upgrading. The installed profile uses the normal roaming and local application folders associated with io.github.cosciblog.strigisreader. Uninstall through Installed apps and leave the data removal option unselected to preserve the profile.

The separately compiled ZIP uses the Tauri appDirectoriesOverride root Data relative to the executable. It contains SQLite, managed copies, generated caches and the WebView2 profile. Extract all files into a writable, trusted private directory with WebView2 already installed. Use local storage with normal file locking. Do not share the profile, use a shared writable folder or start two copies on the same Data directory. Move it only after the app closes. External references may require relinking. DPAPI credentials are tied to the Windows account and environment. The OS may keep temporary data. No guarantee of trace-free execution or cross-account credential portability is made.

The Windows artifacts have no Authenticode signature. Use an approved trusted signing service before wider distribution. If signing is required, sign the app executable before generating its installer, sign the resulting installer, verify signatures and timestamps and regenerate hashes. Never place signing secrets in a repository or build log.

## Android signing and recovery

Beta.4 is the first direct-install release with a persistent signing identity. The package ID is io.github.cosciblog.strigisreader. Minimum API 30, target 37, ARM64 only. Users with an installed debug build must export and verify their data and keep copies of their original files before removing that build. Removing it deletes private data and grants. An unsigned APK that failed to install needs no removal.

Use the trusted Windows signing account on a reviewed checkout. Run `pnpm android` for Android only or `./scripts/release.ps1` for the whole release. Keep the same signing identity and increase the version code. The scripts validate the unsigned inputs, sign the APK with [apksigner](https://developer.android.com/tools/apksigner), then verify the signature against [android-cert.sha256](../scripts/android-cert.sha256) before calculating package hashes. Never change this pin to get around a verification failure. Never sign a build from an untrusted pull request.

The private PKCS#12 store lives in `%USERPROFILE%\.strigis-reader-signing\release.p12`. Its alias is `strigis-reader`. The random password in `password.dpapi` is protected by [Windows DPAPI](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.security/convertfrom-securestring) for this Windows account. The project keeps only the public certificate fingerprint. The initialization switch is for first setup only and refuses to replace an existing identity. Do not initialize a new key after a machine change.

**Recovery is essential.** The two files alone may be unusable after losing the Windows profile. While the original account works, keep a separate encrypted offline backup of the keystore with its password protected independently in a trusted password manager. Use the original trusted signing account with shell tracing, clipboard history and screen sharing disabled. Never put passwords in arguments, source files, tickets or CI logs. Test recovery on an isolated host, check the certificate SHA-256 against a known good APK, and keep the original store intact. Restore the original alias and password, re-protect the password under the destination Windows account with ConvertFrom-SecureString and restrict folder access to that account. See [Android signing guidance](https://developer.android.com/studio/publish/app-signing).

For device qualification, test fresh installation, same-signer upgrade, process death, storage permissions and scheduled work on disposable devices. Include a [16 KiB page-size](https://developer.android.com/guide/practices/page-sizes) system. Play submission requires separate review and an upload key. No AAB is published by this process.

## CI, tags and publication

The [workflow](../.github/workflows/validate.yml) runs verification and local packaging for branches, pull requests, manual runs and v-prefixed tags. It has read-only repository access, pinned action commits, no stored checkout credentials, no signing secrets and no publishing step. The tag path checks an annotated tag, the release.json projection and the exact checked-out commit. Earlier reachable version tags must have lower versions and codes. Restrict creation of v-prefixed tags to maintainers using repository rules. This checks tag identity. It does not authenticate the maintainer. Apply independently verified maintainer signatures if required by repository policy.

Only after validation, create the approved annotated version tag locally on the intended source revision. Verify its target and metadata. A future authorized tag push would retain CI artifacts for seven days. Treat CI artifacts as visible to anyone allowed to read that run. CI uses -UnsignedCI in artifacts/ci and excludes the unsigned APK from retained downloads. Publish only the separately verified local release set. Confirm the [acceptance checklist](ACCEPTANCE.md), licensing, screenshots, package identity, release notes and final hashes before requesting separate publication approval. Do not upload debug, unsigned, private or unreviewed materials to a public release or Play.
