# Strigis-Reader

<img src="assets/design/logo-01.png" alt="Strigis Reader" width="220">

Strigis Reader is an offline-first e-book and comic reader in development for Windows 11 and Android 11+. **0.1.0-alpha.2** introduces a responsive home screen, a German and English interface, local settings and private diagnostics. Choose **Personalize** to adjust the theme, accent and density. Use **Settings → Accessibility** for larger text, high contrast and reduced motion.

The home screen shows empty shelves. Library management, opening books, OPDS and synchronization are planned. No account or network connection is required to use this build.

## Start on Windows

Install the prerequisites in [BUILD.md](docs/BUILD.md), then run these commands in PowerShell from the repository root.

```powershell
./scripts/setup-dev.ps1 -DesktopOnly
. ./scripts/environment.ps1
pnpm tauri dev
```

For Android, run setup without `-DesktopOnly`, load the environment again and run `pnpm android`. The current debug APK targets ARM64. No account is required to use the app.

## Project guides

- [Product context](docs/PROJECT_CONTEXT.md), [roadmap](docs/ROADMAP.md) and [feature matrix](docs/FEATURE_MATRIX.md)
- [Architecture](docs/ARCHITECTURE.md), [testing](docs/TESTING.md) and [stage 2 report](docs/stages/02-interface.md)
- [Contributing](CONTRIBUTING.md), [security](SECURITY.md), [conduct](CODE_OF_CONDUCT.md) and [changelog](CHANGELOG.md)

Original code uses the [MIT license](LICENSE). See [credits](CREDITS.md) and [third-party notices](THIRD_PARTY_NOTICES.md) for artwork and dependencies.

Strigis Reader is developed with the assistance of generative AI and AI-powered coding tools, including OpenAI Codex.
