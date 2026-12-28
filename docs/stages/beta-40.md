# Strigis Reader 0.1.0-beta.40 · build 48

This private testing prerelease includes the [library settings](library-editor.md), [scan queue](large-scans.md), [control hints](settings-and-logs.md) and [EPUB layout changes](reader-images.md). See the [release notes](../../RELEASE_NOTES.md) before upgrading. Back up the closed profile because schema 17 cannot be opened with beta.39 or earlier.

The Windows builds are unsigned. Physical Android testing, assistive technology checks and in-place installer upgrades remain open. The signed release uses the [five-file GitHub distribution](../RELEASING.md#github-attachments).

## Verification on 2026-12-28

The local release pipeline built source revision `2ec442ef5d30`. Version and documentation checks, lint, formatting, Clippy, type checking and the web build passed. All 12 release tests, 5 scheduler tests, 66 frontend unit tests, 102 Rust tests and 2 Android volume key tests passed. Browser tests passed 255 cases and skipped the desktop window resize case in the phone viewport.

The isolated Windows portable upgrade test started with a synthetic schema 16 profile. The WebView mounted, SQLite reported schema 17 and a successful integrity check, the existing library retained its flat default, cache settings survived, expired logs were removed and the process exited normally. The installer executable matched the source revision.

The local inventory check matched 681 package identities. Both ZIPs contained the expected license, notices and credits. The tested frontend matched the final build and its asset names were present in the APK. The signed ARM64 APK uses code 48 and the same certificate as beta.39. The verified Android App Bundle stays local. This check did not include a new external advisory scan.

| Download | SHA-256 |
| --- | --- |
| Android ARM64 signed APK | `fd2f2c41f4be770de34e7e1bcbc155ff97ec2dc366b51e808f2f8e4384fc3d02` |
| Windows x64 setup | `f74080b739cb90727366d44656d2bb0f2a7f6051c4be909fa6032e4b0bbe7fe5` |
| Windows x64 portable | `0a22acaf2fb62bbc7f00c9e72ebc67f7172c212fca0f39b2afda899a7bd041f5` |
| Third-party notices | `479b1ae72357e1c7c1a88eb7287849988dc6a76e1854399f128d8d9df01602cf` |
