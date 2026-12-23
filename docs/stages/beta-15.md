# Strigis Reader 0.1.0-beta.15 · private prerelease

2026-12-23 · build 23 · application revision `a0898ba5be3f` · branch `codex/release-0.1.0-beta.15`

## Scope

In-text speed reading highlights the current word on the book page and follows it through page turns and scrolling. In the separate word display, illustrations, tables and preformatted passages pause playback by default. Readers can choose to continue automatically after 10, 20 or 30 seconds. The reading settings panel now has keyboard-accessible tabs with a dedicated space for saved profiles. Schema 13 and backup format v1 are unchanged.

## Visual checks

The [reading settings tabs](../screenshots/beta15-tabs.png), [phone view with word highlighting](../screenshots/beta15-intext.png) and [timetable in word display](../screenshots/beta15-table.png) show the German production frontend with synthetic data.

## Verification

- All 76 Rust tests including the normally ignored cases, 39 frontend unit tests and seven release checks passed.
- All 150 Edge browser scenarios passed across desktop and phone layouts. Coverage includes speed reading, media pauses, keyboard navigation and tab selection.
- Six additional German preview checks covered the two speed reading presentations and the tab strip at desktop and phone sizes. The tab tests also exercised 320 × 550 and 720 × 360 viewports. Automated axe-core checks reported no violations in the sampled Layout, Typography, Speed reading and My profiles panels at either primary size.
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks, Gradle runtime dependency resolution and local documentation references passed. The pnpm audit and OSV inventory check reported no advisories.
- Two portable launches upgraded a synthetic schema 12 database, indexed both libraries, respected the startup opt-out on relaunch and passed SQLite integrity checks.

## Limitations

Speed reading requires reflowable text and excludes PDF and CBZ. Word display supports embedded EPUB raster images and simplified tables. External images and SVG are excluded.

Windows x64 builds are unsigned. The signed ARM64 APK is intended for direct installation. The Android App Bundle stays local. Physical Android tablet testing, Windows installer upgrades, assistive technology and live cloud testing remain pending. The 681-entry inventory includes 527 packages with extracted license texts. Review the remaining 154 before wider distribution. Vite chunk-size, linker and Gradle warnings remain. See the [acceptance checklist](../ACCEPTANCE.md).

## Release package checks

The Windows executables match the application revision. The non-debuggable APK passed signer, manifest, ABI and alignment checks. It uses the beta.14 certificate and increases the version code from 22 to 23. The local Android bundle passed validation. The final frontend matched the tested copy byte for byte and the APK native library contained every expected frontend asset name. Package checks found no user home path or signing key files.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.15-android-arm64-signed.apk | `ec18e2530db8c8cd0c6263baad4bc4b5536d4843b054035750089a7f5a28c871` |
| Strigis-Reader-0.1.0-beta.15-windows-x64-portable.zip | `978678ee4c7dd3649e84db4e2369fbcc363a7da9355105d34ff32925135672a4` |
| Strigis-Reader-0.1.0-beta.15-windows-x64-setup.exe | `5b620902a1b854bf11b4a3b12b0d447cf8d7e8b92b47340467b97daa63ee5411` |
