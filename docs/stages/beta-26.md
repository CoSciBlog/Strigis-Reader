# Strigis Reader 0.1.0-beta.26 · private prerelease

2026-12-23 · build 34 · application revision `0f855b88afc6` · branch `codex/docs-credits-license`

## Scope

The [reader guide](../../README.md) now compares library sources, documents statistics image export and describes the current navigation. [Credits](../../CREDITS.md) list contributors, artwork provenance, software and development tools. The app displays the full file offline in Settings → About and licenses. The [MIT license](../../LICENSE) and package metadata identify the existing terms. The copyright notice and permission text are unchanged.

Database schema 15, selective backup format v1 and third-party versions are unchanged from beta.25. Earlier profiles should be backed up in full before upgrading.

## Verification

- All 89 native tests including normally ignored fixtures, 45 Vitest tests, 188 Playwright cases across desktop and phone layouts and eight release tests passed locally. The browser suite opens both the credits and the MIT text. The release suite checks the license identifier and links in packaged notices.
- Actionlint, Biome, vue-tsc, Vite, rustfmt, locked Clippy, version and documentation checks passed. Gradle runtime resolution, pnpm audit and the OSV inventory check passed with no inventory changes or reported advisories.
- The portable Windows ZIP started and closed successfully with an isolated schema 15 profile. The WebView mounted. The schema and existing cache settings were preserved. SQLite integrity and log expiry checks passed.
- The [GitHub Actions branch run](https://github.com/CoSciBlog/Strigis-Reader/actions/runs/51312140192) could not start because of an account payment or spending limit. Verification was performed locally.

## Package checks

The x64 portable ZIP and installer contain unsigned Windows binaries. The Android ARM64 release APK passed identity, alignment and signature checks. Its certificate matches beta.25 and the version code increases from 33 to 34. The validated Android App Bundle stays local. The tested frontend matched the final build byte for byte. All frontend asset names were present in the APK. Both ZIP files contain the expected license, credits and third-party notice texts. Inspection found no signing key files or user profile paths in the distribution.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.26-android-arm64-signed.apk | `c27c3f111dc135627bc4de5cbd387ed48366b3136af3d18783cb9d85f60f6477` |
| Strigis-Reader-0.1.0-beta.26-windows-x64-portable.zip | `5b4e6505f6369097e5d2dcbd601cae8f8fdc863b058c2030e6d51269b390b5b0` |
| Strigis-Reader-0.1.0-beta.26-windows-x64-setup.exe | `33c45fbba709544ba063fd5de10dcb51f0e695fbe8a47e30839e2cff5cdfce55` |

## Remaining checks

Physical Android upgrades, Windows installer upgrades, accessibility and foldable devices remain unverified. The supplied artwork has no separate license on file. Keep this release in the private testing channel.
