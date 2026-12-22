# Strigis Reader 0.1.0-beta.14 · private prerelease

2026-12-23 · build 22 · application revision `1df13090b530` · branch `codex/release-0.1.0-beta.14`

## Scope

The revised home screen links directly to the current book and shelf destinations. Quick jump provides local keyboard and touch navigation to pages, settings, libraries and collections. Library results expose reading progress, finished status and individual active filters. Reader controls, settings, dashboards, dialogs, mobile navigation and service panels share the revised visual system. Custom theme colors, reading page settings and the original owl and lake artwork are retained. The app still uses schema 13 and backup format v1.

## Visual checks

The [German home screen](../screenshots/beta14-home.png), [phone library](../screenshots/beta14-library.png) and [tablet in dark mode](../screenshots/beta14-tablet.png) show the production frontend using synthetic local data. On a 360 × 740 viewport the first book row starts about 80 CSS pixels higher than in beta.13. The sort icon opens the native choice list. Touch screens keep book selection visible. Desktop covers reveal selection on hover or keyboard focus.

## Verification

- All 76 Rust tests passed including ignored tests and validation of shelf status after a saved checkpoint and a manual change to unread. All 36 frontend unit tests and seven release checks passed.
- All 132 browser scenarios passed in Edge with desktop and phone layouts. The keyboard checks cover reopening Quick jump immediately after dismissal, selecting a result and searching without diacritics. Shelf checks include removable filters, progress, direct reading and menu actions.
- The initial axe-core check identified a heading level skip in About. The revised headings and the other sampled pages passed the automated follow-up. This covers browser previews of Home, General, Appearance, About, Libraries, Synchronization and Quick jump at two widths. Native screens and assistive technologies need separate checks.
- Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version checks, Gradle runtime dependency resolution and local documentation references passed. The pnpm audit and OSV inventory check reported no advisories.
- Two portable launches upgraded a synthetic schema 12 database, indexed both libraries, respected the startup opt-out on relaunch and passed SQLite integrity checks.

## Limitations

Windows x64 builds are unsigned. The signed ARM64 APK is intended for direct installation. The Android App Bundle stays local. Physical Android tablet testing, Windows installer upgrades, assistive technology and live cloud testing remain pending. The 681-entry inventory includes 527 packages with extracted license texts. Review the remaining 154 before wider distribution. Vite chunk-size, linker and Gradle warnings remain. See the [acceptance checklist](../ACCEPTANCE.md).

## Release package checks

The Windows executables match the application revision. The non-debuggable APK passed signer, manifest, ABI and alignment checks and uses the beta.13 certificate. The local Android bundle passed validation. The final frontend matched the tested copy byte for byte and the APK native library contained every expected frontend asset name. Package checks found no user home path or signing key files.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.14-android-arm64-signed.apk | `ca6111e9740223a6315cec2c7c0838b663bc9f1d14356307dc46525af4818e0a` |
| Strigis-Reader-0.1.0-beta.14-windows-x64-portable.zip | `4ba091212f31827501050fca050c2e87e3a77b868d50179b404d6fc16ad85f4d` |
| Strigis-Reader-0.1.0-beta.14-windows-x64-setup.exe | `f04c24e3f65d5d4f55ee50bacd9411337cf8e98078377726edf682c8b31dc0e0` |
