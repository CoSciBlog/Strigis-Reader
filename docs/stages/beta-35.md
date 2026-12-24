# Strigis Reader 0.1.0-beta.35 · private prerelease

2026-12-24 · build 43 · branch `codex/reader-controls-widgets`

This build includes [stationary reader pages and Android volume controls](reader-controls.md) and [independent overlay widgets](widget-zones.md). Database schema 16 and selective backup format v1 are unchanged from beta.34. Back up the closed profile before upgrading. Windows packages are unsigned. The supplied artwork has no separate license on file. Keep this release in the private testing channel.

## Verification

The packages identify source revision `bce0a73fd243`. The final documentation commit records the results. Local verification passed 61 frontend unit tests, eight release tests and 100 native tests including the scale and loopback cases. Edge passed 231 cases. One desktop-only test was skipped in the phone layout.

Lint, type checking, Vite, rustfmt, Clippy, actionlint, version and document checks passed. Gradle resolved the Android dependencies. The inventory stayed at 681 packages. pnpm audit and OSV reported no advisories. [GitHub Actions](https://github.com/CoSciBlog/Strigis-Reader/actions/runs/51490928710) could not start the job due to an account payment or spending limit.

The Windows portable app started and closed successfully with an isolated profile. Checks confirmed schema 16, database integrity, retained cache preferences and log expiry. The installer revision matched the source build. Both ZIPs included the expected license, credits and notices.

The Android ARM64 APK passed identity, alignment and signing checks. The signer matched beta.34 and the version code increased from 42 to 43. The tested frontend matched the final build byte for byte and all asset names were present in the APK. The verified Android App Bundle stays local. Physical Android upgrades, hardware button handling, live network connections and Windows installer upgrades remain untested.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.35-android-arm64-signed.apk | `4467939e2422ac7581d4ed4cc5455673662e86c7169bac407fd1056962846f63` |
| Strigis-Reader-0.1.0-beta.35-windows-x64-portable.zip | `2dd813e1d1b6c0f5c5bdb5bdcd4b980d45663637ffc5f25ad02f5f0b1edb2e6e` |
| Strigis-Reader-0.1.0-beta.35-windows-x64-setup.exe | `baaf74fc372cf95293bac7597453a5a77a93ec6dc5c5185848f1cd7887ed5838` |
