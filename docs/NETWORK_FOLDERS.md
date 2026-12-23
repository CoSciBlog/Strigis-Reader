# Network folders

A library can combine local files, directories and several read-only network folders. Each network folder belongs to one library on this device. Connecting or refreshing lists supported filenames, sizes and available revision information. Strigis downloads the complete book when you open it or request an offline copy. Optional foreground scans can refresh listings. Strigis never uploads or deletes remote books. [Reading data synchronization](SYNC_PROTOCOL.md) has its own settings.

## OneDrive, Google Drive and Dropbox

See [cloud drive setup](stages/cloud-drives.md) for the system picker, direct OAuth registration, granted permissions and platform differences. These providers are read-only library sources.

## Enter a Nextcloud or WebDAV address

You can enter a host such as `cloud.example.org` or `cloud.example.org:8443/nextcloud`. Strigis adds `https://` when you leave the server field or submit it. Enter the library folder separately, for example `/40Bücher`. Completing the text sends no requests. **Browse folders** and **Check and save** verify access by listing the selected directory. Failed checks leave the form open. Use a valid HTTPS endpoint. There is no fallback to plain HTTP.

New synchronization accounts also accept bare hosts. Use **Test connection** in Synchronization to check the account separately.

## Save a connection for multiple libraries

1. Open **Settings → Cloud**. Select **Add connection** and enter a unique display name. Choose a provider and follow the instructions in the table below. Use a display name that reveals no private details.
2. Optionally select a base folder. **Check and save** verifies that the folder can be listed before saving the connection on this device. Android SMB uses the system picker.
3. When adding a network folder in any library, choose a **Cloud connection**. Leave **Subfolder** empty for the saved root or browse to a folder beneath it. Each library keeps its own index and reading data. Existing independent sources remain unchanged.
4. Use **Check** to test access or the pencil to rename a connection. To remove it, disconnect the linked folders in their libraries first. To replace credentials or an address, create a new connection and reconnect the affected folders.

An authenticated Nextcloud or WebDAV connection can initialize a new account in **Settings → Synchronization**. Its destination is relative to the saved base folder. This explicitly copies the login to an independent sync account. Changes to one do not change the other. The sync account follows the usual [backup rules](BACKUP_FORMAT.md). Adding a Cloud connection alone never enables synchronization.

## Connect a folder

1. Open **Libraries**. For a new library, select **New library**, enter its name and choose **Add network folder**. New libraries include subfolders by default.
2. For an existing library, open its three-dot menu. **Edit library** contains the subfolder option. Choose **Network folders** from the menu, then **Add another source** if already connected. Choose a saved connection or select a provider and enter the details manually. Use only a server or share you trust.
3. Optionally enter a subfolder such as `Books/Travel` with plain names separated by slashes. Choose **Browse folders**. Select a child folder to enter it. **Up one level** returns towards the starting server address. The count covers recognized filename extensions in the displayed directory before validation.
4. Check the destination library and whether subfolders are included. Give the source a recognizable display name. For a new library, choose **Use selection**, then **Create library**. For an existing library, choose **Add folder**. A new manual Android SMB source opens the system picker when you confirm.
5. By default Strigis checks saved sources once on launch, including on metered networks. For manual checks only, open **Libraries → ⋮ → Edit library** and clear **Refresh automatically on startup**. Select **⋮ → Rescan** to check all saved sources in that library again. Cancellation keeps indexed entries. A blocked OS or network call must return before cancellation can finish. Refresh after an interruption.

To split a network folder into libraries, start from **New library** and leave the name blank. Browse to the parent and enable **Create a library for each subfolder** before **Use selection**. Review the [proposed library names](stages/subfolder-libraries.md) and confirm. Saved connections retain one relative path per library. With a manual Android SMB connection, the system picker opens for the preview.

| Provider | Address and access |
| --- | --- |
| OneDrive | Use a system folder or a registered public client and Microsoft device code. |
| Google Drive | Select a system folder. On Windows you can also use a Google Desktop OAuth client. |
| Dropbox | Use a system folder or a scoped app key with browser authorization. |
| Nextcloud | Enter the HTTPS installation root such as `https://cloud.example.org/nextcloud`, your user ID and an app password. Strigis adds the [Nextcloud Files DAV endpoint](https://docs.nextcloud.com/server/latest/developer_manual/client_apis/WebDAV/basic.html). For an existing DAV URL, select WebDAV. |
| WebDAV | Enter a direct, final HTTPS folder URL. Use Basic credentials or leave both fields blank for anonymous access. The server must support Depth 1 PROPFIND and GET. Redirects, embedded credentials, query strings and untrusted TLS certificates are rejected. |
| FTP | Enter a host and optional port such as `ftp://nas.example.org:21`. Put the directory in **Subfolder**. Leave the user blank for anonymous access. Passive data ports above 1023 and [MLSD](https://www.rfc-editor.org/rfc/rfc3659.html) with UTF-8 names are required. **FTP transmits credentials and files in cleartext.** Only proceed on a trusted network after explicit consent. SFTP and FTPS are unsupported. |
| SMB on Windows | Connect to the share in File Explorer with your Windows account first. Enter `smb://nas/Books` or `\\nas\Books`. Use the host and share name, then browse the folder tree. Windows handles authentication. Only enter trusted names because Windows can authenticate automatically. |
| SMB on Android | Set up the share in a compatible Android document provider that exposes a persistent folder tree. Select **Choose SMB folder** and grant access to that tree in the system picker. The provider handles authentication and browsing. Without such a provider the picker cannot browse an SMB server. |

On Android 17 and later, use **Allow local network access** for a server on your LAN if needed. The [local network permission](https://developer.android.com/about/versions/17/behavior-changes-17) is requested on that action. A separate document provider can have its own permission requirements.

## Navigate the indexed folders

In **Libraries**, select the library name, then the **Folders** icon next to sorting. When a library has one connected folder, its immediate subfolders and books appear automatically. Select the library name in the path to see the source and individually added files. With multiple folders, choose a source first. Cloud icons identify network sources. Open a child folder or choose an earlier segment in the path. The four layouts apply to folders and books together. Switching layouts keeps the current folder and page. Each visible folder uses the first matching book in the current sort order, looking in subfolders if needed. If that book is online, Strigis can request its thumbnail even when a later book has cached artwork. A folder or cloud icon remains if the first cover is unavailable. Cover previews alone never download complete books.

Folder navigation reads the local catalog. Refresh with subfolders enabled for an up-to-date listing that includes empty folders. Older catalogs can display the paths of indexed books immediately. A cancelled scan may show only some books. A previously indexed path may remain visible for missing books or saved copies. See the [verification report](stages/library-folders.md).

## Covers before opening a book

The shelf and book details can show a cover while the book still says **Network folder**. Strigis requests missing previews as books enter the visible area, including on metered networks and when startup refresh is disabled. Your server can see those requests. Strigis keeps a small JPEG in the local cover cache. **Available offline** still means the book itself is accessible locally.

- In any network folder, place an image such as `Shore.epub.jpg` or `Shore.jpg` beside `Shore.epub`. A single-book directory can also use `cover.jpg`. Supported image extensions include JPG, JPEG, PNG, GIF and WebP.
- Nextcloud can supply a [server preview](https://github.com/nextcloud/server/blob/master/core/Controller/PreviewController.php) when available.
- For EPUB and CBZ, Strigis can also read selected parts of the archive for the embedded cover or first comic image. This requires a known file size and support for partial reads. A server or Android document provider may restrict this.

If none of these options works, the title stays visible. Revisit the shelf after reconnecting to retry. Clearing the cover cache removes generated previews. A refresh discards a pending book's generated preview if its size or revision changes. Manually assigned covers take priority.

Use **Libraries → ⋮ → Rescan** after replacing a companion image. For online-only books the manual scan requests fresh copies of already cached previews. If a replacement cannot be decoded and the book is unchanged, the last good preview stays visible. Books without a cached preview still load artwork when they come into view. Rescanning does not download full network books.

## Download without opening

- Choose **⋮ → Download book** on an online title, or **Download book** in book information. This saves the preferred file without changing reading progress.
- In **Folders**, choose **⋮ → Download folder** for a network source, folder or subfolder. Review the file count and known size before confirming. The selection includes all indexed files under that folder, across formats, filters and pages. Files already available locally are skipped.
- If a scan is running, downloads wait in the queue. Cancel the queued download independently of the scan. The selection reflects the index at the time of the request. Repeat the action after scanning to include newly discovered books.
- Keep the app open during the transfer. Cancelling leaves completed files available offline. Retry the same folder to download remaining files. Check the connection and free space if a transfer stops early.

## Reading and freeing space

1. Download or open a listed book while connected. The filename provides the initial title. The app checks the format, file size and content, then saves a private copy and extracts available metadata and cover art. Unsupported or corrupt files can appear in the listing until downloaded or opened.
2. **Available offline** in the library means that a local reference exists. Strigis checks its contents each time. You can reopen a cached book without contacting the server. An absent or damaged cache entry can be downloaded again from an available source.
3. For automatic cleanup, return to **All libraries**. Open the three-dot menu and enable **Edit library → Library settings → Remove cached network copies when marked as Finished**. The setting is off by default and applies to that library on this device. Choose **Mark as read** from a book’s three-dot menu or **Finished** in book details to trigger cleanup. Turning on the setting does not purge previously finished books. Reaching the final page or receiving a status via sync does not trigger deletion.
4. The catalog entry, position, annotations and cover remain. Opening the book again requires a connection if no other local copy exists. The app keeps bytes still used by another cached entry. It preserves disconnected downloads, copies whose source was reported missing, legacy imports through beta.4, local files and OPDS downloads.

## Copies, privacy and limits

Strigis protects the connection details with the device vault. Display names, relative book folders, filenames and metadata remain in the private catalog. Keep the profile confidential. Network source configuration and credentials are excluded from backups and reading sync. The original book files need their own backup.

**Network folders → Disconnect** requires confirmation. It removes this library’s folder link, keeps a shared Cloud connection available, retains downloaded books and reading positions and stops further refreshes for that source. Unopened entries without edits, favorites, collections or progress are removed. To change credentials, disconnect and reconnect. Manage Windows logins, Android provider accounts and system permissions separately. Removing a book on the server keeps its offline copy. A detected change to an opened file creates a separate entry.

Downloads are limited to 256 MiB per file and the applicable reader format limit. A network folder can contain up to 50,000 entries. DAV and FTP listings allow 32 MiB each. The total entry count across folders is unrestricted. Oversized subfolders are skipped and the scan continues with siblings. See [scan safeguards and queue behavior](stages/large-scans.md). Old positions stay bound to the original bytes. A server that changes bytes without changing size or revision may require disconnecting and reconnecting.

An authorization error calls for checking account access. For a folder error, check the exact address and whether the account can list that directory. If the network is unavailable, cached copies remain readable. For the implementation and test scope see [ADR 0009](decisions/0009-network-folders.md) and the [cache verification report](stages/network-cache.md).
