# Network folders

A library can combine local files, directories and several read-only network folders. Each network folder belongs to one library on this device. Connecting or refreshing imports supported books into private storage. Reading an imported book works offline. There is no upload, background polling or remote delete. [Reading data synchronization](SYNC_PROTOCOL.md) has its own settings.

## Connect a folder

1. Open **Libraries**, create or select a library and check the subfolder option in **Library settings**. Network imports always use local copies, even if local sources are set to reference originals.
2. Select **Network folders**. If a folder is already connected, choose **Add another source**. Select the provider and follow the instructions below. Use only a server or share you trust.
3. Optionally enter a subfolder such as `Books/Travel` with plain names separated by slashes. Choose **Browse folders**. Select a child folder to enter it. **Up one level** returns towards the starting server address. The count covers recognized filename extensions in the displayed directory before validation.
4. Check the destination library and whether subfolders are included. Give the source a recognizable display name. Choose **Add folder** to save the connection and start importing. Android SMB uses the system picker instead.
5. Use **Refresh** in the library to check all sources again. Cancellation keeps completed files. A blocked OS or network call must return before cancellation can finish. Refresh after an interruption.

| Provider | Address and access |
| --- | --- |
| Nextcloud | Enter the HTTPS installation root such as `https://cloud.example.org/nextcloud`, your user ID and an app password. Strigis adds the [Nextcloud Files DAV endpoint](https://docs.nextcloud.com/server/latest/developer_manual/client_apis/WebDAV/basic.html). For an existing DAV URL, select WebDAV. |
| WebDAV | Enter a direct, final HTTPS folder URL. Use Basic credentials or leave both fields blank for anonymous access. The server must support Depth 1 PROPFIND and GET. Redirects, embedded credentials, query strings and untrusted TLS certificates are rejected. |
| FTP | Enter a host and optional port such as `ftp://nas.example.org:21`. Put the directory in **Subfolder**. Leave the user blank for anonymous access. Passive data ports above 1023 and [MLSD](https://www.rfc-editor.org/rfc/rfc3659.html) with UTF-8 names are required. **FTP transmits credentials and files in cleartext.** Only proceed on a trusted network after explicit consent. SFTP and FTPS are unsupported. |
| SMB on Windows | Connect to the share in File Explorer with your Windows account first. Enter `smb://nas/Books` or `\\nas\Books`. Use the host and share name, then browse the folder tree. Windows handles authentication. Only enter trusted names because Windows can authenticate automatically. |
| SMB on Android | Set up the share in a compatible Android document provider that exposes a persistent folder tree. Select **Choose SMB folder** and grant access to that tree in the system picker. The provider handles authentication and browsing. Without such a provider the picker cannot browse an SMB server. |

On Android 17 and later, use **Allow local network access** for a server on your LAN if needed. The [local network permission](https://developer.android.com/about/versions/17/behavior-changes-17) is requested on that action. A separate document provider can have its own permission requirements.

## Copies, privacy and limits

Strigis protects the connection details with the device vault. Display names, relative book folders, filenames and metadata remain in the private catalog. Keep the profile confidential. Network source configuration and credentials are excluded from backups and reading sync. The original book files need their own backup.

**Network folders → Disconnect** requires confirmation. It removes the saved Strigis connection, keeps imported books and reading positions and stops further refreshes for that source. To change credentials, disconnect and reconnect. Manage Windows logins, Android provider accounts and system permissions separately. Removing a book on the server keeps its offline copy. A changed file can add another version to a book.

A scan accepts up to 256 MiB per file and transfers at most 2 GiB across network folders. A listing can contain 5,000 entries, with up to 50,000 entries and 32 nested levels per source. DAV and FTP listings are limited to 4 MiB each. Use narrower folders for larger collections. Unchanged files with a known size and revision are skipped when the local copy exists. Missing revision information can cause repeated downloads. A server that changes bytes without changing size or revision may require disconnecting and reconnecting.

An authorization error calls for checking account access. For a folder error, check the exact address and whether the account can list that directory. If the network is unavailable, previously imported copies remain readable. For the implementation and test scope see [ADR 0009](decisions/0009-network-folders.md) and the [verification report](stages/network-folders.md).
