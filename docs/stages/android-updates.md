# Android update installation

This change applies to the direct distribution of signed ARM64 APKs. Install a build containing this feature manually once. Only published releases newer than the running version can appear in the updater. Drafts are excluded.

## Installation flow

1. In Settings, open General or About and licenses and select **Check for updates**.
2. Select **Download update**. Rust rechecks the offer and verifies the size and SHA-256 while downloading. Cancelling leaves the previous complete file intact. **Save APK separately** uses the document picker instead.
3. Select **Install update**. Rust verifies the staged file against the in-memory offer again. Android checks the package ID, expected version name, increasing version code and exact set of current signing certificates.
4. When Android requires permission to install from Strigis Reader, the app opens its source settings. Return to the app. The callback checks the actual permission again and repeats the package checks. Denying permission leaves the install button available for retry.
5. Confirm the system installer prompt. Opening the installer does not establish that the update succeeded. Reopen About to check the installed version.

## Scope and limitations

The WebView supplies no file path or intent. Only the verified update in the private cache is eligible. The installer gets temporary read access to a single content URI. No shared storage permission is needed. A new prepared download replaces the previous APK. Cache eviction or a process restart requires another download. Android policy can block sideloading. Certificate rotation is unsupported.

The direct APK declares `REQUEST_INSTALL_PACKAGES`. Review distribution policy and use a separate update flow before any store release. Debug APKs and Windows packages retain manual installation.

## Verification

Rust tests cover missing, mismatched and altered staged files. Kotlin tests cover identity, version and signing certificates. Desktop and phone browser tests simulate permission denial, retry, an evicted file and saving separately. Follow the [device checklist](../ACCEPTANCE.md) to verify Android's actual permission and installation dialogs.

Local verification passed for 110 Rust tests including the HTTPS fixture, 4 Kotlin tests, 72 frontend unit tests, 5 scheduler tests, 8 update browser tests and 12 release tooling tests. The unsigned ARM64 APK and AAB passed package and permission checks. Lint, formatting, Clippy, type checking and the production frontend build passed.

An API 36 emulator ran two isolated debug test packages using the same Kotlin installer and FileProvider configuration. After denying access, retrying and granting access, Android opened the update prompt. Cancelling and retrying opened the prompt again. Confirming it upgraded the test package from version 1.1 to 1.2. This was a separate test activity. A complete GitHub-to-install upgrade of the signed reader on physical ARM64 hardware remains untested.
