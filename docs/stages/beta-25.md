# Strigis Reader 0.1.0-beta.25 · private prerelease

2026-12-23 · build 33 · application revision `1df10308b93a` · branch `codex/opds-library-sources`

## Scope

[OPDS library sources](opds-library-sources.md) let readers link multiple catalogs and download into the originating library. The [sidebar cleanup](settings-and-logs.md#sidebar-cleanup) keeps About and licenses in Settings. Schema 15 stores the links locally. Back up the entire closed profile before migration. Beta.24 and earlier cannot open schema 15. Selective backup format v1 and third-party versions are unchanged.

## Verification

- All 89 Rust tests including normally ignored fixtures, 45 Vitest tests, 188 Playwright desktop and phone scenarios and seven release checks passed. Browser tests use a simulated native bridge. Native tests include authenticated OPDS over loopback HTTPS, persistence, rollback and unlinking.
- Actionlint, Biome, vue-tsc, Vite, rustfmt, locked Clippy, version and documentation checks passed. Gradle runtime resolution, pnpm audit and the OSV inventory check passed with no inventory changes or reported advisories.
- The portable Windows ZIP started and closed successfully with an isolated schema 14 profile. Startup migrated to schema 15, created the library catalog table, preserved the existing cache settings and passed SQLite integrity checks. The frontend mounted and daily log expiry was verified.
- The [GitHub Actions branch run](https://github.com/CoSciBlog/Strigis-Reader/actions/runs/51309235551) could not start due to an account payment or spending limit. Verification was performed locally.

## Package checks

The x64 portable ZIP and installer contain unsigned Windows binaries. The Android ARM64 release APK passed identity, alignment and signature checks. Its certificate matches beta.24 and its version code increases from 32 to 33. The validated Android App Bundle stays local. The tested frontend matched the final build byte for byte. All frontend asset names were present in the APK. Inspection found no signing key files or user profile paths in the distribution.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.25-android-arm64-signed.apk | `f3c7aaf4ba5027f4f354a47e1385d453a384396b010c3a94bc9b79da3f3f00dc` |
| Strigis-Reader-0.1.0-beta.25-windows-x64-portable.zip | `a25dda29beb9e88a8d3b0a83e6ac0adcb9efc8becc3d078e9281524215b54621` |
| Strigis-Reader-0.1.0-beta.25-windows-x64-setup.exe | `f16926c328863bc8cd0ff59a0a7fbe4234ab7e54dc1cbab77eaf73814471b746` |

## Remaining checks

Independent live catalog providers, installation over a previous Android release on physical hardware, Windows installer upgrades, accessibility and foldable devices remain unverified. Keep this release in the private testing channel.
