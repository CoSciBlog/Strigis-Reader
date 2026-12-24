# Strigis Reader 0.1.0-beta.37 · private prerelease

2026-12-24 · build 45 · branch `codex/local-release-builds`

This maintenance build updates [local validation and packaging](../RELEASING.md). Reader behavior, database schema 16 and selective backup format v1 are unchanged from beta.36. Back up the closed profile before upgrading. Windows packages are unsigned. The supplied artwork has no separate license on file. Keep this release in the private testing channel.

## Local build comparison

One run per version on the same Windows x64 machine used a fresh release target and existing dependency caches. The Cargo figures sum the reported optimized compilation times. They exclude validation, frontend compilation, Gradle packaging and signing.

| Work during packaging | Beta.36 | Beta.37 |
| --- | ---: | ---: |
| Type-checked frontend builds | 3 | 1 |
| Windows release compilations | 2 | 2 |
| Android ARM64 release compilations | 3 | 1 |
| Combined Cargo release time | 638 s | 418 s |

Combined Cargo release time dropped by about 34% in this comparison. The full beta.37 command took 974 seconds including validation, native test compilation, packaging, signing and verification. Subsequent builds can reuse the local distribution target. Machine load, toolchains and previous cache contents affect timings.

## Verification

The packages identify source revision `185cc11e0dec`. Local checks passed ten release tests, five scheduler tests, 62 frontend unit tests and 100 Rust tests including scale profiles and loopback HTTPS. Edge passed 235 cases. The desktop-only case was skipped in the phone layout. Lint, type checking, Vite, rustfmt, Clippy, documentation and version checks passed. The repository has no active GitHub Actions workflow.

All three packaging hooks and the final check matched the same frontend fingerprint. The saved frontend matched the final build byte for byte and all asset names were present in the APK. Separate offline Gradle checks accepted identical ARM64 bytes and rejected a different file. The local inventory matched 681 component identities. No new external advisory scan was performed.

The isolated Windows portable profile test passed startup, WebView readiness, schema 16, data integrity, retained settings, log expiry and shutdown. The installer revision matched the source build. Both ZIPs contained the expected license, credits and notices. The signed APK passed the release checks with the beta.36 signing certificate and Android version code 45. The validated Android App Bundle stays local. Physical Android upgrades and Windows installer upgrades remain untested.

| Package | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.37-android-arm64-signed.apk | `a45a2284b2c42d36842ce5fae65e7adaec2e8fe26adc1fedefb18d756acd05c5` |
| Strigis-Reader-0.1.0-beta.37-windows-x64-portable.zip | `e08a17878895655070ed4d53ac8e53fdb8250d419663043171974a7586a807f0` |
| Strigis-Reader-0.1.0-beta.37-windows-x64-setup.exe | `7e50dd55001ffc6b00b4c3f9fae7e4a96261c2fd278d782f32214807594e9894` |
