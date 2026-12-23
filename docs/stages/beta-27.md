# Strigis Reader 0.1.0-beta.27 · private prerelease

2026-12-23 · build 35 · application revision `b371d08f5946` · branch `codex/reader-hidden-bars`

## Scope

This build combines [optional hidden bars](reader-bars.md), [six widget zones](widget-zones.md) and [the desktop reading sidebar](reading-tabs.md). Database schema 15 and the selective backup format v1 are unchanged from beta.26. Back up the entire closed profile before upgrading. Older readers cannot display all six placements of a repeated widget.

## Verification

- The local checks passed for all 89 native tests, 48 frontend unit tests and eight release tests. The browser suite passed 195 cases. The desktop sidebar resize test ran on desktop and was skipped in the phone project.
- Actionlint, Biome, vue-tsc, Vite, rustfmt, locked Clippy, version and documentation checks passed. Gradle dependency resolution, pnpm audit and the OSV inventory check passed with the same 681 inventory entries.
- The [GitHub Actions validation job](https://github.com/CoSciBlog/Strigis-Reader/actions/runs/51320235262) could not start because of an account payment or spending limit. Verification was performed locally.
- The portable Windows archive started and closed successfully with an isolated schema 15 profile. The WebView mounted. SQLite integrity, cache settings and log expiry checks passed.

## Distribution

The Windows x64 portable archive and installer contain unsigned Windows binaries. The signed Android ARM64 APK passed signature, alignment and identity checks. Its certificate matches beta.26 and the version code increases from 34 to 35. The validated Android App Bundle stays local. The tested frontend matched the final build byte for byte. All frontend asset names were present in the APK. Both ZIP files contain the expected license, credits and third-party notice texts.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.27-android-arm64-signed.apk | `bdc32e6a6edd9ab619c6a1b261cb6d637bba72fc3e472d9cc3aa8e6e3ce7fe70` |
| Strigis-Reader-0.1.0-beta.27-windows-x64-portable.zip | `a2e07da03c4042a1b011c9cbbc89f01a69ab8deae09c85642eeb1788c8e3873f` |
| Strigis-Reader-0.1.0-beta.27-windows-x64-setup.exe | `d45fe4757ded5d5baa0f08d4d4733b613daca278bad7542a1339d4775cdaa054` |

## Remaining checks

Physical Android upgrades, Windows installer upgrades, accessibility and foldable devices remain unverified. The supplied artwork has no separate license on file. Keep this release in the private testing channel.
