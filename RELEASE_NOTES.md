# Strigis Reader 0.1.0-beta.2 · build 10

**Prerelease for testing.** These files have been prepared locally. No public release or store submission has been made. Keep an independent backup of important data.

## What you can try

- Manage independent libraries, import or reference files, group editions, edit local metadata and organize favorites and collections.
- Read DRM-free EPUB, PDF, CBZ, UTF-8 FB2 and TXT plus a limited MOBI and AZW3 subset. Customize reading profiles, touch and keyboard controls, offline system speech and speed reading where supported.
- Save positions, bookmarks, highlights, notes, sessions and daily goals. Export reading data locally.
- Browse supported HTTPS OPDS catalogs, opt into WebDAV or Nextcloud sync and create selective backups. Use the local diagnostic dashboard to investigate problems.
- This build introduces a Windows installer, a separately configured portable edition, Android production-mode outputs, a dependency inventory and repeatable packaging checks.

## Requirements and installation

Verify the SHA-256 of every downloaded file against a trusted copy of SHA256SUMS.txt. The Windows binaries are unsigned. No Android production signing credentials were used.

| File suffix | Intended use |
| --- | --- |
| windows-x64-setup.exe | Windows 11 x64 with WebView2 Evergreen. Close Strigis and run the per-user NSIS installer. Setup may download WebView2 if missing. |
| windows-x64-portable.zip | Extract into a trusted writable directory on Windows 11 x64. Start Strigis-Reader.exe with WebView2 already installed. Keep the adjacent Data folder private. |
| android-arm64-debug.apk | Test devices only, Android 11 or later, ARM64 and an updated Android System WebView. Allow installation from a trusted source only for this test. The developer build is debuggable. |
| android-arm64-unsigned.apk | Unsigned production APK for the maintainer. Sign and verify before installation. |
| android-arm64-unsigned.aab | Unsigned Android App Bundle for controlled validation and future upload signing. A bundle cannot be installed directly. |
| notices.zip and sbom.cdx.json | Third-party texts, covered Rust sources and CycloneDX build inventory including alternative platforms and tools. Keep these with the application. |

## Upgrades and data

Close the app and back up your reading data and originals separately. Installed Windows builds reuse the existing user profile. Extract portable updates to a new directory and move the closed portable Data folder with the app. A change of Windows account, machine, file path or drive can require reauthentication or relinking. Keep the original until you verify the new copy. Removing the portable directory also removes the data inside it.

Beta.1 and beta.2 use schema 7 and backup format v1. Older catalogs upgrade forward on launch. Binaries expecting a lower schema cannot reopen them. No schema change from beta.1. Android upgrades require the same package and signing identity and an increasing version code. Debug and release keys generally differ. Uninstalling for a key change can erase app-private data and grants.

## Limitations and security

- No DRM, PDF reflow, OCR, CBR, DJVU, fixed-layout EPUB or publisher scripts. Kindle support excludes HUFF/CDIC. Large documents can hit memory and archive limits. Speech needs a compatible installed offline voice.
- Physical ARM64 phones, tablets, foldables, assistive technology and independent OPDS, DAV and Nextcloud servers still need acceptance testing. Device policy can defer Android background jobs. Windows ARM64 is unqualified.
- Sync is optional and excludes original book files. Use strong passphrases for encrypted profiles and backups. Standard exports and support ZIPs are plaintext. Review every diagnostic preview. No automatic crash uploads.
- Publication requires final artwork and notice review, production signing, device acceptance and authorized distribution. Protect platform credentials and keep them outside the project.

## Credits

Strigis Reader contributors, the supplied owl and book wordmark, Lucide, Tauri, Vue, SQLite, PDF.js, parse5, Lingo Reader and the libraries credited in About and the notices archive. Original application code uses MIT. Third-party terms apply separately. Development included assistance from OpenAI Codex and other AI tools.
