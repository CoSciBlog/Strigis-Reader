# Strigis Reader 0.1.0-beta.9 · build 17

**Private testing prerelease.** This update includes all changes since beta.7, including the local beta.8 build. The catalog stays at schema 10. Back up profiles from before beta.6 before upgrading.

## New in beta.9

- Open a book’s details to see the last saved reading position as a progress bar and percentage. After you move back, the furthest position is shown separately. The bar is hidden for unread books and after a confirmed reset.
- The Strigis logo stays visible above the expand button in the collapsed sidebar. Select it to return Home.
- The signed Android ARM64 APK uses the same certificate as beta.7 and version code 17.

## Collections from beta.8

- Open Collections for the full list and expand the sidebar to jump to a collection. Create, rename or delete collections from the overview. A library starts without any collections.
- Right-click a library book, press Shift+F10 or open the book's details to add it to a collection. In a collection, choose **Add books** to search and select several titles at once.
- Collections show only their members. They have no folder tree or folder filter. Removing a book from a collection leaves its library entry and reading history intact.
- Existing collections retain their library, memberships and sync scope. Schema 10 is unchanged from beta.7.

## Previously in beta.7

- Select Libraries to see every library and its book count. Open a shelf by name. Create, rename, configure or remove libraries in the overview. Removal requires confirmation and leaves original files in place.
- Add files, local folders and network sources directly to the intended library in the overview. Inside a library, use the back link to return to the overview. Search, filters, folders, reading and refresh remain available.
- Beta.7 was the first distributed build since beta.4. It includes the folder navigation and on-demand downloads from the two local builds below. Beta.6 profiles use the same schema. Back up older profiles before starting the app.

## Folder navigation from beta.6

- Browse local and network sources by folder. Use the path to jump to a parent and switch book layouts with the icons. Folder navigation uses the offline catalog and leaves network books on demand.
- Existing book paths are available immediately. Refresh with subfolders enabled to include empty directories. Back up your profile before upgrading. Beta.5 cannot open the updated catalog.

## Previously in beta.5

- Network folders list supported files without downloading their contents. The filename is shown until first open, when Strigis validates the download, saves the book for offline use and reads its metadata and cover.
- Library settings can remove a book's cached copies when you mark it Finished. This is off by default. Opening it again needs access to the source. Reading positions and notes stay in the catalog.
- Existing managed imports, local files and OPDS downloads are preserved. Remote originals remain read-only. Source names and credentials stay on this device.
- The Android package uses the same release certificate as beta.4.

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

Beta.6 through beta.9 use schema 10 and backup format v1. Beta.5 and earlier cannot reopen a migrated database. Network connections are device-local. Reconnect them after a restore and retain separate copies of the original files. Android upgrades require the same package and signing identity and an increasing version code. Debug and release keys generally differ. Uninstalling for a key change can erase app-private data and grants.

## Limitations and security

- No DRM, PDF reflow, OCR, CBR, DJVU, fixed-layout EPUB or publisher scripts. Kindle support excludes HUFF/CDIC. Large documents can hit memory and archive limits. Speech needs a compatible installed offline voice.
- Physical ARM64 phones, tablets, foldables, assistive technology and independent OPDS, DAV and Nextcloud servers still need acceptance testing. Device policy can defer Android background jobs. Windows ARM64 is unqualified.
- Sync is optional and excludes original book files. Use strong passphrases for encrypted profiles and backups. Standard exports and support ZIPs are plaintext. Review every diagnostic preview. No automatic crash uploads.
- Public distribution requires final artwork and notice review, Windows signing and device acceptance. Protect platform credentials and keep them outside the project.

## Credits

Strigis Reader contributors, the supplied owl and book wordmark, Lucide, Tauri, Vue, SQLite, PDF.js, parse5, Lingo Reader and the libraries credited in About and the portable ZIP. Original application code uses MIT. Third-party terms apply separately. Development included assistance from OpenAI Codex and other AI tools.
