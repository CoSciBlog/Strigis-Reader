# Security

This pre-release is for development. The active branch receives fixes. No release has a long-term support commitment.

Use the repository's **Security → Report a vulnerability** option when available. If unavailable, request a private contact channel from the maintainer without disclosing details publicly. Include affected versions, operating system, impact, and minimal reproduction steps with synthetic data. Exclude credentials, books, private paths, signing material and raw logs.

Review dependency changes against advisories, licenses and minimum supported platforms. Keep WebView capabilities narrow. Production builds load packaged assets. Keep dev servers on trusted networks. Never use a debug APK as a release. Treat books, catalogs, sync payloads and plugins as untrusted. Do not send user data to diagnostic services.


## Developer diagnostics in the beta

Monitoring is disabled by default and stays on the device. Advanced settings can enable it for reproduction. The local journal retains approved codes, severity, times and sequence numbers. No automatic crash submission, analytics, raw stack collection or developer network endpoint is enabled. System logs, operating system crash handling, clipboard history and user-chosen file providers have their own policies.

Use synthetic data whenever possible. Review the exact JSON preview before saving. ZIP and JSON exports are **unencrypted** and can disclose activity times, software versions, feature availability, approximate library size and record counts. A document picker can offer remote storage. Choose a trusted local folder. Share only necessary entries privately. Keep backups separate. Never attach an entire database, a raw console log or a user profile to an issue.

Disable developer mode after reproduction. Disabling stops collection and keeps the existing entries. To remove them, use **Event log → Delete diagnostic logs** and confirm while monitoring is enabled. This clears diagnostic history, leaving sync history, reading data and any copies already exported untouched. Rotation and SQLite deletion do not guarantee forensic erasure. Secure the device and delete external copies separately.

See [the beta security review](docs/security_best_practices_report.md), [diagnostic design](docs/decisions/0008-diagnostics.md) and [manual acceptance checklist](docs/ACCEPTANCE.md).


## Distribution

The local Windows beta is unsigned. The ARM64 debug APK uses a development identity. The release APK and AAB require secure production signing. Verify hashes against a trusted copy of the manifest. Hashes alone cannot authenticate a publisher. Before any authorized release, check the signing identities, final certificates, install and update behavior, package permissions and [release gates](docs/stages/10-release-report.md).

Keep deployment secrets and keys outside the repository. CI has read-only source access and uses no signing secrets. Restrict tag creation and artifact access. A portable Data folder contains personal reading data, WebView state and protected credential blobs. Keep it on trusted storage. Never include a populated profile when distributing an executable.
