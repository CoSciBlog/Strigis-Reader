# Extension contracts

Extensions in this build are reviewed, compiled application code. There is no dynamic plugin loader, script execution, general network bridge or API for delivering a database handle to external code. New integrations require a licensing review, explicit capabilities, bounded input and output, cancellation, local error codes, translated controls and tests on Windows and Android. A configured provider must be removable without losing local reading access.

## Existing integration points

| Area | Entry point | Contract |
| --- | --- | --- |
| Reader | `src/reader/types.ts` Adapter, Source and `src-tauri/src/reader` | Native preparation issues a single-session publication token and stable section keys. An adapter declares layouts, search and selection, implements text blocks or a canvas page with AbortSignal, and releases resources on close. Add format validation, limits, restoration and resize fixtures before advertising support. |
| Library folder | `src-tauri/src/network/mod.rs` Folder | Register a provider kind and native constructor, validate its input and expose localized setup. Return a root locator, list immediate children with a display name, size and revision, and stream selected file bytes through Transfer. Keep credentials and locators native. See [ADR 0009](decisions/0009-network-folders.md). |
| Sync transport | `src-tauri/src/sync/dav.rs` Provider | Implement probe, fetch, replace and optional status. Fetch returns bytes and a strong revision or an absent object. Replace must be conditional and verified. Keep record identity, conflict policy, encryption, retry state and reconciliation in the shared sync engine. See [protocol](SYNC_PROTOCOL.md). |
| Metadata | `src-tauri/src/formats.rs` MetadataProvider | Inspect an already opened file and display name, return a bounded Publication or fixed error. Keep source metadata separate from user edits. A remote lookup would require a separate explicit request and user review before applying results. |
| OPDS | `src-tauri/src/sync/opds/feed.rs` Parser and `opds/mod.rs` Session | Normalize a bounded response and base URL into Page, Item and Format. Register links with a purpose and return only opaque tokens. Extend the parser for a new dialect. Keep origin checks, auth, timeouts, image decoding and download validation in the native client. |
| Data export | `src/activity/export.ts` and `src-tauri/src/storage.rs` | Encode the explicitly selected local projection. Register a fixed extension, MIME type and native picker mapping. Quote hostile content according to the format, test Unicode and formula injection, and preserve originals. Backup schema changes need a separately versioned decoder. |

## Reserved interfaces

These describe future work. No provider below is enabled, installed or contacted.

- **Dictionary**. Accept a selected word and source language. Return bounded plain definitions with source attribution and licensing. Default to an installed offline dictionary. An online lookup needs disclosure of the exact term and destination.
- **Translation**. Accept a user-selected passage plus source and target languages and an abort signal. Return plain text with provider and language information. Offer manual copy or save. Never rewrite a source book.
- **AI**. A future adapter would receive a single approved task, selected text, destination and model. Keep Ollama as an explicitly configured local endpoint. OpenAI and other hosted services each need separate credentials and destination policies. Require future opt-in and explicit preview of the material for each transfer, including for a local inference server. Never attach library context, annotations or book files automatically. Treat model responses as untrusted text with no command, network or tool authority. Stop streaming on cancellation and omit prompt and output from logs.
- **Cloud storage**. [OneDrive, Google Drive and Dropbox](stages/cloud-drives.md) implement read-only library access. A separate sync transport would require write access, conditional creation, revision checks, concurrent writes, quotas and read-back consistency tests.
- **Optional app lock**. Introduce a native access check before opening private views, reading records or releasing a vault secret. Define locked, unlocking and unlocked states, inactivity and background relock, interruption handling and the fate of scheduled jobs. Consider Windows Hello and Android BiometricPrompt with OS-backed keys. A separate PIN requires rate limits, recovery design and key protection. A screen overlay alone provides no storage encryption. No PIN, biometric prompt or new permission is active in stage 8.

Any future runtime plugin system would first need an isolated execution environment, declared and revocable permissions, trust and update policy, resource quotas and independent security review.
