# Strigis Reader 0.1.0-beta.13 · build 21

**Private testing prerelease.** Back up your profile before upgrading. Schema 13 cannot be opened with beta.12. Existing sync accounts are paused so you can review sharing across all libraries.

## Synchronization

- Choose an existing folder on Nextcloud or HTTPS WebDAV with **Browse folders** or enter the sync path directly. Use the same destination and encryption mode on both devices. Edit, enable and save one account to resume synchronization.
- Pick the categories you want in a compact checklist. Reading progress, bookmarks and highlights are preselected for new accounts. Original book files and covers stay local.
- Sync runs on startup, resume, opening and closing books, every minute of visible reading, and when bookmarks or highlights change. Windows waits up to six seconds at exit. Android attempts a final sync when the app goes into the background. Use **Sync now** before switching devices if connectivity is unreliable.
- Books need matching content hashes. Open a network book to establish its identity. Duplicate copies across libraries are skipped to protect independent reading positions. Empty collections stay local. Existing accounts keep their remote filenames. For a legacy custom profile name, set up a new destination on both devices to pair with a fresh installation.

## Library and reader

- Open books directly. The three-dot menu offers book information, read and unread status, collections and favorites. File sizes are shown in MB.
- A single source opens at its contents. All four layouts apply to folders. Use the folder menu to add the books in a whole subtree to a collection.
- Refresh from the library overview menu. Select books individually for batch actions.
- The ARM64 APK uses version code 21 and the existing release certificate.

## What you can try

- Manage independent libraries, import or reference files, group editions, edit local metadata and organize favorites and collections.
- Read DRM-free EPUB, PDF, CBZ, UTF-8 FB2 and TXT plus a limited MOBI and AZW3 subset. Customize reading profiles, touch and keyboard controls, offline system speech and speed reading where supported.
- Save positions, bookmarks, highlights, notes, sessions and daily goals. Export reading data locally.
- Browse supported HTTPS OPDS catalogs, opt into WebDAV or Nextcloud sync and create selective backups. Use the local diagnostic dashboard to investigate problems.
- FTP requires MLSD and explicit consent. Its credentials and book bytes travel in cleartext. Use trusted servers only. Android 17 can require local network permission for a LAN server.

## Requirements and installation

Verify downloads against SHA256SUMS.txt. The Windows builds are unsigned. The Android signer SHA-256 is listed in build.json.

| File suffix | Intended use |
| --- | --- |
| windows-x64-setup.exe | Close Strigis Reader and run the per-user installer on Windows 11 x64. Setup can download WebView2 Evergreen if missing. |
| windows-x64-portable.zip | Extract into a trusted writable directory on Windows 11 x64. Start Strigis-Reader.exe with WebView2 already installed. Keep the adjacent Data folder private. |
| android-arm64-signed.apk | Direct installation on Android 11 or later with ARM64 and an updated Android System WebView. |

## Upgrades and data

Close the app and back up your reading data and originals separately. Installed Windows builds reuse the existing user profile. Extract portable updates to a new directory and move the closed portable Data folder with the app. A change of Windows account, machine, file path or drive can require reauthentication or relinking. Keep the original until you verify the new copy. Removing the portable directory also removes the data inside it.

Beta.13 upgrades schema 12 to 13 and retains backup format v1. Restore the original profile backup to roll back. Network connections are device-local. Reconnect them after a restore and retain separate copies of the original files. Android upgrades require the same package and signing identity and an increasing version code. Debug and release keys generally differ. Uninstalling for a key change can erase app-private data and grants.

## Limitations and security

- No DRM, PDF reflow, OCR, CBR, DJVU, fixed-layout EPUB or publisher scripts. Kindle support excludes HUFF/CDIC. Large documents can hit memory and archive limits. Speech needs a compatible installed offline voice.
- Physical ARM64 phones, tablets, foldables, assistive technology and independent OPDS, DAV and Nextcloud servers still need acceptance testing. Device policy can defer Android background jobs. Windows ARM64 is unqualified.
- Sync is optional and excludes original book files. Use strong passphrases for encrypted profiles and backups. Standard exports and support ZIPs are plaintext. Review every diagnostic preview. No automatic crash uploads.
- Public distribution requires final artwork and notice review, Windows signing and device acceptance. Protect platform credentials and keep them outside the project.

## Credits

Strigis Reader contributors, the supplied owl and book wordmark, Lucide, Tauri, Vue, SQLite, PDF.js, parse5, Lingo Reader and the libraries credited in About and the portable ZIP. Original application code uses MIT. Third-party terms apply separately. Development included assistance from OpenAI Codex and other AI tools.
