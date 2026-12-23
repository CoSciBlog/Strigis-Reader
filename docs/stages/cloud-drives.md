# Cloud drives as library sources

2026-12-23 · Windows x64 and Android ARM64

## Connect a folder

Open **Settings → Cloud → Add connection** for a reusable base folder or use **Libraries → Network folders** for a single source. Choose **OneDrive**, **Google Drive** or **Dropbox**. A folder selected from the desktop or Android document picker uses the account already signed in to that provider. Select the intended provider and account in the picker. Strigis cannot verify the branding or owner of a system folder.

Windows 11 requires a provider folder visible in File Explorer. Cloud Files placeholders are allowed for these explicitly selected trees. Junctions and symbolic links are skipped. The provider may hydrate a file before Strigis caches it. Android requires an installed [document provider with tree access](https://developer.android.com/training/data-storage/shared/documents). File-only providers cannot grant an entire folder. A system client may use its own disk cache and network policy independently of Strigis.

Choose a subfolder, check the listing and save. Use the existing [download manager](offline-manager.md) for offline copies. Disconnect the folder in the library before removing a shared connection. Revoke account access separately in the provider's account settings.

## Direct API connections

Expand **Connect directly** to use an OAuth app you control. No app credentials are shipped with Strigis. Authorize in the system browser. The service may require an administrator, test-user enrollment or additional verification. The read grant can cover the entire account even when the library indexes just one folder.

- **OneDrive** on Windows and Android. In Microsoft Entra, register an app for the intended organization and personal account types. Enable public client flows and delegated Microsoft Graph Files.Read. Enter the application (client) ID. Open Microsoft sign-in and enter only the [device code](https://learn.microsoft.com/en-us/entra/identity-platform/v2-oauth2-device-code) displayed by Strigis. The client requests offline access and lists the signed-in user's drive. Remote shortcuts and separate SharePoint sites are excluded.
- **Google Drive** on Windows. In Google Cloud, enable the Drive API and configure the OAuth consent screen. Authorize the test account and create a Desktop app client. Supply its ID and desktop client secret. The [desktop authorization flow](https://developers.google.com/identity/protocols/oauth2/native-app) uses PKCE and a state-checked loopback callback. The [drive.readonly scope](https://developers.google.com/workspace/drive/api/guides/api-specific-auth) reads existing files. Google-native documents, shortcuts and shared drives are outside this connector. Android uses the system picker because [mobile OAuth clients cannot use the desktop loopback flow](https://developers.google.com/identity/protocols/oauth2/resources/loopback-migration).
- **Dropbox** on Windows and Android. Create a scoped Dropbox app with files.metadata.read and files.content.read. Choose Full Dropbox for existing books or App Folder for a restricted collection. Enter the app key and paste the short-lived authorization code returned by Dropbox. The [PKCE flow](https://dropbox.tech/developers/pkce--what-and-why-) requests offline access without a registered redirect URI.

## Scope and verification

The native adapters use Microsoft Graph v1.0, Google Drive v3 and Dropbox v2. They list bounded pages, support read-only full and partial downloads and use the same file validation as other network libraries. Graph continuations must stay on the Graph host. A [pre-authorized OneDrive download](https://learn.microsoft.com/en-us/graph/api/driveitem-get-content?view=graph-rest-1.0) is requested separately without a bearer token. Direct API base folders are anchored by provider ID when saved. Relative children still resolve by name. Duplicate Google names receive a short ID-derived suffix. Ambiguous or oversized results can require a smaller or renamed folder. Large accounts, provider throttling and expired permissions may require a retry or a new connection.

The device vault protects folder grants and refresh credentials. Access tokens are reused in memory. Catalog labels, relative paths and filenames remain in the local database. No original documents are uploaded. These sources are excluded from reading sync and remote backup destinations. Database schema 16 and selective backup format v1 are unchanged.

Automated tests cover synthetic provider pages and redirects, local folder reads and range requests, protected grants, saved folder IDs, the loopback callback and simulated desktop and phone sign-in. Real provider consent, refresh token lifetimes, account policies, Windows hydration and physical Android tree availability remain acceptance items.
