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
- Vitest covers defaults, saved and invalid preferences and version parity. Cargo tests cover repeat migrations with preserved data, rollback and refusal of newer schemas.
- Playwright starts Vite preview on 127.0.0.1 port 4173. It tests English startup, German labels, dark mode and reload, keyboard input, overflow and damaged preferences in desktop and phone layouts. The main flow blocks non-preview requests and fails on page errors or console warnings. Set STRIGIS_SCREENSHOTS to an external directory to capture evidence.
- Launch the Windows executable with the dev server stopped. Check the title, storage.ready event and schema version in the application data directory. On Android verify the APK with apksigner and inspect API, ABI and version with aapt2. On a dedicated test device verify offline startup, rotation, persistence, back navigation and screen reader access. Repeat on a tablet and foldable before making device compatibility claims.
- CI runs the checks on Windows without release secrets. Review platform logs for warnings. Never commit device logs or diagnostic data.

Run `pnpm audit` and follow the [inventory procedure](../THIRD_PARTY_NOTICES.md) when dependencies change. Review results even when the command exits successfully.
