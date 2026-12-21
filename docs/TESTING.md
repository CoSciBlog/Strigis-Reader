# Testing

Complete [setup](BUILD.md) and use the repository root. Run the following in sequence to avoid competing for Cargo's build lock.

```powershell
. ./scripts/environment.ps1
pnpm lint
pnpm typecheck
pnpm test
pnpm build
pnpm e2e
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
pnpm windows
pnpm android
```

- Biome checks formatting and lint. Use `pnpm format` and `cargo fmt --manifest-path src-tauri/Cargo.toml` for local edits.
- Vitest covers preferences, legacy migration and future versions, version parity, locale formatting, route validation and accent contrast. Cargo tests cover repeat migrations, rollback, newer schemas and path redaction in diagnostics.
- Playwright starts Vite preview on 127.0.0.1 port 4173. It runs eight scenarios each on desktop and phone, including every destination and settings section, German device language, manual selection, system and manual themes, text scaling, reset and damaged or newer documents. The main flow blocks non-preview requests and fails on page errors or console warnings. Set STRIGIS_SCREENSHOTS to an external directory to capture evidence. The preview labels native fields as unavailable. Library UI tests use a test-only IPC fixture with synthetic titles, exercise all five layouts, change preferred format, edit metadata, filter folders and apply batch favorites.
- Check layout at 320, 360, 768, 820, 1180 and 1440 CSS pixels. Verify localized labels and focus at 150% font scale. A simulated resize tests reflow only. Verify hinge behavior on dual-segment hardware separately.
- Launch the Windows executable with the dev server stopped. Check the title, storage.ready event and schema version in the application data directory. On Android verify the APK with apksigner and inspect API, ABI and version with aapt2. On a dedicated test device verify offline startup, rotation, persistence, back navigation and screen reader access. Repeat on a tablet and foldable before making device compatibility claims.
- CI runs the checks on Windows without release secrets. Review platform logs for warnings. Never commit device logs or diagnostic data.

Run `pnpm audit` and follow the [inventory procedure](../THIRD_PARTY_NOTICES.md) when dependencies change. Review results even when the command exits successfully.

## Library checks

Windows Rust tests generate all examples in temporary storage. They exercise schema 1 and 2 upgrades, migration failure, seven format detectors, malformed data, metadata and covers, duplicate and moved files, explicit relinking, private copies, nested Unicode paths and removal. A simulated provider supplies 1,000 content URIs with unknown stamps. Tests interrupt the scan, resume it, deny access and check that summaries omit private locators.

For an Android device pass, use synthetic documents and a disposable folder. Pick multiple files and a tree, restart the app, refresh, then revoke access and verify that the permission warning preserves the index. Grant access again. Move a file, relink it and try a deliberately different file. Repeat with a provider that streams content. Confirm that a managed copy survives removal of the source and that library removal retains the originals. Check the installed package for broad storage permissions. A successful APK build and simulated provider test leave the device pass outstanding.
