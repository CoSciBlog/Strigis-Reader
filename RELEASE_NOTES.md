# Strigis Reader 0.1.0-beta.3 · build 11

**Private testing prerelease.** Back up the existing profile before opening it. Schema 8 is a forward-only upgrade from beta.2.

## New in beta.3

- Add network library folders from Nextcloud, HTTPS WebDAV, passive FTP and SMB. Refresh imports new or changed files for offline reading. Disconnecting preserves imported copies. Windows uses the current SMB account. Android needs a compatible document provider for SMB.
- Collapse the sidebar on desktop and tablets or open the navigation drawer on a phone.
- Use the floating book button to resume the last available book in progress at its saved position.
- Check for updates in Settings → General or About. Include pre-releases to see new betas. Private releases require a GitHub token with read-only Contents access. The app verifies the file size and SHA-256 before saving. Installation is manual.

## What you can try

- Manage independent libraries, import or reference files, group editions, edit local metadata and organize favorites and collections.
- Read DRM-free EPUB, PDF, CBZ, UTF-8 FB2 and TXT plus a limited MOBI and AZW3 subset. Customize reading profiles, touch and keyboard controls, offline system speech and speed reading where supported.
- Save positions, bookmarks, highlights, notes, sessions and daily goals. Export reading data locally.
- Browse supported HTTPS OPDS catalogs, opt into WebDAV or Nextcloud sync and create selective backups. Use the local diagnostic dashboard to investigate problems.
- FTP requires MLSD and explicit consent. Its credentials and book bytes travel in cleartext. Use trusted servers only. Android 17 can require local network permission for a LAN server.

## Requirements and installation

Verify downloads against SHA256SUMS.txt. The Windows builds are unsigned. The Android debug APK is intended for trusted test devices. Android production packages require signing.

| File suffix | Intended use |
| --- | --- |
| windows-x64-setup.exe | Close Strigis Reader and run the per-user installer on Windows 11 x64. Setup can download WebView2 Evergreen if missing. |
| windows-x64-portable.zip | Extract into a trusted writable directory on Windows 11 x64. Start Strigis-Reader.exe with WebView2 already installed. Keep the adjacent Data folder private. |
| android-arm64-debug.apk | Test devices only, Android 11 or later, ARM64 and an updated Android System WebView. Allow installation from a trusted source only for this test. The developer build is debuggable. |
| android-arm64-unsigned.apk | Production-mode input for the maintainer. Requires APK signing and verification before installation. |
| android-arm64-unsigned.aab | Unsigned publishing input for the maintainer. Requires a separate upload signature. |

## Upgrades and data

Close the app and back up your reading data and originals separately. Installed Windows builds reuse the existing user profile. Extract portable updates to a new directory and move the closed portable Data folder with the app. A change of Windows account, machine, file path or drive can require reauthentication or relinking. Keep the original until you verify the new copy. Removing the portable directory also removes the data inside it.

Beta.3 uses schema 8 and backup format v1. Beta.2 cannot reopen a migrated database. Network connections are device-local. Reconnect them after a restore and retain separate copies of the original files. Android upgrades require the same package and signing identity and an increasing version code. Debug and release keys generally differ. Uninstalling for a key change can erase app-private data and grants.

## Limitations and security

- No DRM, PDF reflow, OCR, CBR, DJVU, fixed-layout EPUB or publisher scripts. Kindle support excludes HUFF/CDIC. Large documents can hit memory and archive limits. Speech needs a compatible installed offline voice.
- Physical ARM64 phones, tablets, foldables, assistive technology and independent OPDS, DAV and Nextcloud servers still need acceptance testing. Device policy can defer Android background jobs. Windows ARM64 is unqualified.
- Sync is optional and excludes original book files. Use strong passphrases for encrypted profiles and backups. Standard exports and support ZIPs are plaintext. Review every diagnostic preview. No automatic crash uploads.
- Public distribution requires final artwork and notice review, production signing and device acceptance. Protect platform credentials and keep them outside the project.

## Credits

Strigis Reader contributors, the supplied owl and book wordmark, Lucide, Tauri, Vue, SQLite, PDF.js, parse5, Lingo Reader and the libraries credited in About and the portable ZIP. Original application code uses MIT. Third-party terms apply separately. Development included assistance from OpenAI Codex and other AI tools.
