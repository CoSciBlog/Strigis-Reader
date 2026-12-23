# Strigis Reader 0.1.0-beta.34 · private prerelease

2026-12-23 · build 42 · branch `codex/library-reader-updates`

This release includes the [notification center](notification-center.md), [reader input fixes](reader-navigation.md), [single-folder navigation](single-folder-root.md) and [library pagination](library-pagination.md). Database schema 16 and selective backup format v1 are unchanged from beta.33. Back up the closed profile before upgrading. Windows packages are unsigned. The supplied artwork has no separate license on file. Keep this release in the private testing channel.

## Verification · 2026-12-24

The application packages identify revision `a93fccc018d0`. The final documentation commit records these checks and hashes. The local runs passed 59 frontend unit tests, eight release tests and 100 native tests, including the three separate scale and loopback checks. Edge passed 227 cases across desktop and phone layouts. The desktop-only panel sizing test was skipped in the phone project.

Lint, type checking, Vite, rustfmt, Clippy, actionlint, version and document checks passed. Gradle resolved the Android dependencies. The inventory stayed at 681 packages. pnpm audit and the OSV check reported no advisories. [GitHub Actions](https://github.com/CoSciBlog/Strigis-Reader/actions/runs/51458287008) could not start a job due to an account payment or spending limit.

The portable Windows build started its WebView and shut down normally in an isolated profile. Checks confirmed schema 16, database integrity, retained cache preferences and log expiry. The installer revision matched the source build. Both ZIPs included the expected license, credits and notices.

The Android ARM64 APK passed identity, alignment and signing checks. Its certificate matches beta.33. The version code increased from 41 to 42. The tested frontend matched the final build byte for byte and all asset names were present in the APK. The verified Android App Bundle stays local. Physical Android upgrades, live network connections and Windows installer upgrades remain untested.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.34-android-arm64-signed.apk | `5a49ce749e581c4f49da540311204cdf218b9a9e90061d331e7989efd39fd51b` |
| Strigis-Reader-0.1.0-beta.34-windows-x64-portable.zip | `898afe86da0ead04bf0ff958bf445eab302a9c74b1e5dfdcd96d5e6065380a99` |
| Strigis-Reader-0.1.0-beta.34-windows-x64-setup.exe | `9bda4264b82e73fcffcae6d8ada44df64783890c3a38d38b46f2e3d98c3258b0` |
