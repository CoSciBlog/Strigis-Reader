# Strigis-Reader

<img src="assets/design/logo-01.png" alt="Strigis Reader" width="220">

Strigis Reader is an offline-first e-book and comic reader in development for Windows 11 and Android 11+. **0.1.0-alpha.3** adds local libraries, collections, favorites, cover art and metadata editing to the English and German interface. Choose **Personalize** to adjust the theme, accent and density. Use **Settings → Accessibility** for larger text, high contrast and reduced motion.

Open **Libraries → New library** in the installed app. Choose **Add files** or **Add folder** to index EPUB, PDF, CBZ, MOBI, AZW3, FB2 and TXT. The default keeps files in place. To keep copies, change **Library settings** before adding sources. Select a book for file details, format selection and metadata. Reading, OPDS and synchronization are planned. No account or network connection is required to use this build.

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
- [Architecture](docs/ARCHITECTURE.md), [testing](docs/TESTING.md) and [stage 3 report](docs/stages/03-libraries.md)
- [Contributing](CONTRIBUTING.md), [security](SECURITY.md), [conduct](CODE_OF_CONDUCT.md) and [changelog](CHANGELOG.md)

Original code uses the [MIT license](LICENSE). See [credits](CREDITS.md) and [third-party notices](THIRD_PARTY_NOTICES.md) for artwork and dependencies.

Strigis Reader is developed with the assistance of generative AI and AI-powered coding tools, including OpenAI Codex.
