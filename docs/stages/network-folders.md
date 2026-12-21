# Network library folders · beta.3 development report

2026-12-21 · branch `codex/network-library-folders` based on `da554d1` · application revision `1ce8e830926e` · Android code 11

The [setup guide](../NETWORK_FOLDERS.md) describes multiple sources per library, browsing, incremental refresh, cancellation, offline copies and disconnect. [ADR 0009](../decisions/0009-network-folders.md) covers the provider interface and trust boundaries. Schema 8 adds device-only connection records. Backup v1 stays unchanged. Keep a separate profile copy before upgrading. Beta.2 rejects schema 8.

## Checks

- Biome, vue-tsc, Vite, rustfmt and locked Clippy across all host targets passed. Vitest passed 27 tests. The test command now scopes discovery to the active src directory so emulator staging directories cannot inject tests from a different revision.
- Edge passed 76 Playwright cases across desktop and phone layouts. Four network cases passed again after reordering CSS selectors. They cover German and English, browsing up and down, masked authentication failures, FTP confirmation, Android picker routing, disconnect and horizontal fit with simulated IPC.
- All 56 Rust tests passed including ignored tests. The checks include migration from schema 7, deletion cascades, malformed listings, directory containment, limits, cancellation, a loopback HTTPS fixture for both DAV configurations, a passive FTP socket fixture and a mapped SMB share with real Windows vault operations. The SMB fixture uses a temporary filesystem.
- The portable WebView2 app imported a synthetic TXT from an anonymous passive loopback FTP server. A second scan reported one unchanged file. Server logs showed one retrieval. After stopping the server and restarting the app, refresh reported a connection failure and retained the book. Disconnect succeeded and the reader displayed the imported text.
- A separate x86_64 debug APK upgraded beta.2 to beta.3 on a disposable Android API 36 emulator. The seven synthetic books and English preferences survived. Browsing the test FTP folder added an eighth book. Refresh caused no second retrieval. The SMB action launched OPEN_DOCUMENT_TREE. Selecting a local synthetic tree exercised the document provider path, recognized nine existing files and skipped three unrelated files. The imported TXT opened with the FTP server stopped. This checks the system handoff and document access. Actual SMB authentication still needs a provider and server.
- Six packaging tests passed. The version check, portable ZIP integrity, license inclusion and embedded revision passed. The Android package passed the ARM64, version, revision, signature, alignment and permission checks. LAN access is the new optional permission. No broad storage permission was added.
- The updated inventory covers 160 npm, 441 Cargo and 80 Maven entries. The OSV review and pnpm audit returned no known vulnerabilities in the checked set. Review target-specific licenses before distribution, including entries without automatically extracted license files.
- Non-fatal build messages include Vite chunk size, the Windows linker's library creation notice, Android Gradle deprecations and Tauri falling back to copying the Android library.

## Local test builds

| Artifact | SHA-256 |
| --- | --- |
| Strigis-Reader-0.1.0-beta.3-windows-x64-portable.zip | `feab008d4cdc10599785b075fd5c550d044adb1319b4c857f8c3ba412632c5a0` |
| Strigis-Reader-0.1.0-beta.3-android-arm64-debug.apk | `5b9dec925d6b5802b5550cba0b7cb46454201264634fe9698bb8d0e8f65aabfe` |

These are local test artifacts. Windows is unsigned. Android uses a debug signature. No production signing, upload or publication was performed for this change.

## Remaining checks

Exercise independent Nextcloud and WebDAV installations, FTP servers with different MLSD implementations, a live Windows SMB share and a third-party Android SMB document provider. Test LAN permission grant and denial on API 37 and a physical ARM64 device. SFTP, FTPS, a built-in Android SMB client, Dropbox, Google Drive and OneDrive remain outside this build.
