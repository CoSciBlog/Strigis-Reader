# Strigis Reader 0.1.0-beta.30 · build 38

**Private testing prerelease.** Close the app and back up your entire profile before upgrading to build 38. This release migrates the database to schema 16. Beta.29 and earlier cannot reopen it. The selective backup format remains v1.

## Network downloads and offline reading

- Open **Settings → Storage and cache → Download manager**. Queue network books and folders, pause jobs, view speed and estimated time remaining, and choose up to four files in parallel. Select retry and Wi-Fi rules. The queue lasts for the session. Resume keeps completed files and restarts interrupted files.
- Choose **Keep offline** for network folders. New books join the queue after a scan. Schedule checks while the app is active and optionally preload the next two or three numbered series volumes.
- Set cache limits per library, protect free disk space and expire unused copies. Pinned folders are protected from automatic cleanup.
- Under **OPDS catalogs → Offline search**, update the local metadata index while online. Search it later without a connection. Direct catalog purchases are unsupported and direct book downloads stay separate from the network-folder queue.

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

When upgrading from beta.12 or earlier, edit and enable a sync account to confirm sharing across all libraries. Restore the original profile backup to roll back. Network connections are device-local. Reconnect them after a restore and retain separate copies of the original files. Android upgrades require the same package and signing identity and an increasing version code. Debug and release keys generally differ. Uninstalling for a key change can erase app-private data and grants.

## Limitations and security

- No DRM, PDF reflow, OCR, CBR, DJVU, fixed-layout EPUB or publisher scripts. MOBI and AZW3 support excludes HUFF/CDIC. Large documents can hit memory and archive limits. Speech needs a compatible installed offline voice.
- Physical ARM64 phones, tablets, foldables, assistive technology and independent OPDS, DAV and Nextcloud servers still need acceptance testing. Device policy can defer Android background jobs. Windows ARM64 is unqualified.
- Sync is optional and excludes original book files. Use strong passphrases for encrypted profiles and backups. Standard exports and support ZIPs are plaintext. Review every diagnostic preview. No automatic crash uploads.
- Public distribution requires final artwork and notice review, Windows signing and device acceptance. Protect platform credentials and keep them outside the project.

## Credits

Strigis Reader contributors, the supplied owl and book wordmark, Lucide, Tauri, Vue, SQLite, PDF.js, parse5, Lingo Reader and the libraries credited in About and the portable ZIP. Original application code uses MIT. Third-party terms apply separately. Development included assistance from OpenAI Codex and other AI tools.
