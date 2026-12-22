# Strigis Reader 0.1.0-beta.10 · private prerelease

2026-12-22 · build 18 · application revision `0941ff0d92d7` · branch `codex/release-0.1.0-beta.10`

## Scope and upgrade

The [library editor](library-editor.md) and [shared Cloud connections](cloud-connections.md) ship together with startup refresh. Back up the entire closed profile before upgrading. Schema 12 retains existing library sources, including legacy direct connections, and enables refresh by default. Previous builds cannot open this database. Selective backups remain at v1.

Strigis starts one sequential queue per app launch. **Libraries → ⋮ → Edit library** controls automatic refresh for that library. **Refresh library** still works when automatic refresh is off. Cancellation stops the queue after the current provider operation returns. A source failure leaves the remaining libraries in the queue. Opening an uncached book can proceed while the server is listing folders. Other catalog changes may have to wait for completion. Network checks may use metered connections. The app does not download the entire remote library.

## Automated verification

- All 110 Edge browser cases passed with the production frontend and synthetic IPC at desktop and phone sizes. These cover the manual menu, saved preference, navigation during startup, cancellation, disabled and empty libraries, and continued work after an offline source.
- All 70 Rust tests passed, including normally ignored integration and performance checks. The simulated SMB test opened a remote title while the startup listing was stalled, cancelled the listing and verified the cached book. The migration and local tests covered the default, opt-out and manual override.
- All 30 Vitest and seven release tests passed. Biome, vue-tsc, Vite, rustfmt, locked Clippy, actionlint, version parity and local documentation references passed. Gradle runtime dependencies resolved. The pnpm audit and OSV inventory check reported no advisories.
- The portable Windows executable migrated an isolated schema 10 profile containing two synthetic folder sources. Both started with one title. After adding a second text file to each folder and disabling automatic refresh for one library in the closed fixture, a second launch indexed two titles in the enabled library and one in the disabled library. SQLite integrity checks passed.

## Distribution boundaries

The Windows x64 installer and portable executable lack Authenticode signatures. The Android App Bundle stays local. A physical ARM64 tablet upgrade, live third-party servers, assistive technology and installed Windows upgrade testing remain pending. A blocked provider call can delay cancellation. Follow the [acceptance checklist](../ACCEPTANCE.md).

The inventory remains at 681 entries. Dedicated license texts cover 527 entries. The remaining 154 require review before broader redistribution. Original books, local diagnostics and signing credentials are excluded from release assets.

## Package verification

Built in an empty release target. The extracted Windows installer payload and portable executable match the application revision. The APK passed the pinned signer, non-debuggable manifest, version, ARM64 and alignment checks. Its certificate matches beta.9. The final frontend build matched the tested copy byte for byte and the native APK library contained all the expected frontend asset names. The local bundle passed validation. The notices ZIP includes five covered source archives. Package checks found no user home path or signing key files. Vite chunk-size and browser compatibility warnings, Windows linker output and Gradle and Java deprecation warnings remain.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.10-android-arm64-signed.apk | `d6d8d0d406b69f209ff66340d8cc954f40882a045ff7d6c50cfbe48a4a6672bd` |
| Strigis-Reader-0.1.0-beta.10-windows-x64-portable.zip | `5469d43b0c856cfe178afc29ec7ae44580b311c113f8c50fb285956c2b809c2e` |
| Strigis-Reader-0.1.0-beta.10-windows-x64-setup.exe | `efbb8aca37fc9c772158ee2898eb881507238936e8b96c60edad40eb2e61d14e` |
