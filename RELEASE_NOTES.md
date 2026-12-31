# Strigis Reader 0.1.0-beta.49 · build 57

**Prerelease for testing only. Close the app and back up your entire profile before upgrading.** Build 57 keeps the schema 17 database introduced in beta.40. Beta.39 and earlier cannot open a migrated profile. Keep the original backup if you need to roll back. The selective backup format remains v1.

**Update all devices before syncing.** Pause automatic sync on all devices before upgrading. Versions through beta.43 cannot read a snapshot once it contains the new file index. Beta.49 can read older snapshots. After upgrading, sync the device with existing reading data first.

## What's new since beta.48

- **Tap the top-right corner of the page** to bookmark your current position. This works with the menus hidden and on fixed pages such as PDF and CBZ. A red ribbon indicates a saved position. Tap it to open **Bookmarks and notes**.
- **Select text** by holding a word on touchscreens or double-clicking or dragging with a mouse. Extend the selection to cover a passage, then choose gold, mint, sky blue or rose. Select the same text again to change the color. Use the bookmark icon in the palette to save the start of the selection without highlighting it.
- Revisit, edit or remove entries in **Reading tools → Bookmarks and notes**. Text selections work in reflowable books within a single section, up to 4,096 UTF-16 units. Inline highlights require a WebView with CSS Custom Highlight support.
- Android users on beta.48 can use the in-app installer. If upgrading from an earlier release, install the signed APK manually. Windows updates remain manual.

## What you can try

- Manage independent libraries, import or reference files, group editions, edit local metadata and organize favorites and collections.
- Read DRM-free EPUB, PDF, CBZ, UTF-8 FB2 and TXT plus a limited MOBI and AZW3 subset. Customize reading profiles, touch and keyboard controls, offline system speech and speed reading where supported.
- Save positions, bookmarks, highlights, notes, sessions and daily goals. Export reading data locally.
- Browse supported HTTPS OPDS catalogs, opt into WebDAV or Nextcloud sync and create selective backups. Use the local diagnostic dashboard to investigate problems.
- FTP requires MLSD and explicit consent. Its credentials and book bytes travel in cleartext. Use trusted servers only. Android 17 can require local network permission for a LAN server.

## Requirements and installation

Verify downloads against SHA256SUMS.txt. The Windows builds are unsigned. The Android signer SHA-256 is `f4a78b53b70a03028663fb3032d7b93f746f50c772ca6a3b2b2ffcf208e2eaa0`.

| File suffix | Intended use |
| --- | --- |
| windows-x64-setup.exe | Close Strigis Reader and run the per-user installer on Windows 11 x64. Setup can download WebView2 Evergreen if missing. |
| windows-x64-portable.zip | Extract into a trusted writable directory on Windows 11 x64. Start Strigis-Reader.exe with WebView2 already installed. Keep the adjacent Data folder private. |
| android-arm64-signed.apk | Direct installation on Android 11 or later with ARM64 and an updated Android System WebView. |

## Upgrades and data

Close the app and back up your reading data and originals separately. Installed Windows builds reuse the existing user profile. Extract portable updates to a new directory and move the closed portable Data folder with the app. A change of Windows account, machine, file path or drive can require reauthentication or relinking. Keep the original until you verify the new copy. Removing the portable directory also removes the data inside it.

When upgrading from beta.12 or earlier, edit and enable a sync account to confirm sharing across all libraries. Restore the original profile backup to roll back. Network connections are device-local. Reconnect them after a restore and retain separate copies of the original files. Android upgrades require the same package and signing identity and an increasing version code. Debug and release keys generally differ. Uninstalling for a key change can erase app-private data and grants.

## Limitations and security

- No DRM, PDF reflow, OCR, CBR, DJVU, fixed-layout EPUB or publisher scripts. MOBI and AZW3 support excludes HUFF/CDIC. Large documents can hit memory and archive limits. Speech needs a compatible installed offline voice.
- Physical ARM64 phones, tablets, foldables, assistive technology and independent OPDS, DAV and Nextcloud servers still need acceptance testing. Device policy can defer Android background jobs. Windows ARM64 is unqualified.
- Sync is optional and excludes original book files. Use strong passphrases for encrypted profiles and backups. Standard exports and support ZIPs are plaintext. Review every diagnostic preview. No automatic crash uploads.
- Public distribution requires final artwork and notice review, Windows signing and device acceptance. Protect platform credentials and keep them outside the project.

## Credits

Strigis Reader contributors, the supplied owl and book wordmark, Lucide, Tauri, Vue, SQLite, PDF.js, parse5, Lingo Reader and the libraries credited in About and the portable ZIP. Original application code uses MIT. Third-party terms apply separately. Development included assistance from OpenAI Codex and other AI tools.
