# Strigis-Reader

<img src="assets/design/logo-01.png" alt="Strigis Reader" width="220">

Strigis Reader is an offline-first e-book and comic reader in development for Windows 11 and Android 11+. **0.1.0-alpha.4** adds a reader with automatic position saving to the English and German interface. Choose **Personalize** to adjust the theme, accent and density. Use **Settings → Accessibility** for larger text, high contrast and reduced motion.

Open **Libraries → New library** in the installed app. Choose **Add files** or **Add folder**. The default keeps files in place. To keep copies, change **Library settings** before adding sources. Select a book, choose the preferred format and press **Read**. Home offers a shortcut to resume a recent unfinished book.

Read reflowable EPUB 2 and 3, UTF-8 TXT, FB2 text and a [limited DRM-free MOBI and AZW3 subset](docs/stages/04-reader.md). PDF and CBZ support single pages, spreads, vertical scrolling, zoom and manga direction. Use the arrow keys or tap the page edges to turn pages. Shift plus an arrow changes sections. Reading settings apply to the current session. OPDS and synchronization are planned. No account or network connection is required.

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
- [Architecture](docs/ARCHITECTURE.md), [testing](docs/TESTING.md) and [stage 4 report](docs/stages/04-reader.md)
- [Contributing](CONTRIBUTING.md), [security](SECURITY.md), [conduct](CODE_OF_CONDUCT.md) and [changelog](CHANGELOG.md)

Original code uses the [MIT license](LICENSE). See [credits](CREDITS.md) and [third-party notices](THIRD_PARTY_NOTICES.md) for artwork and dependencies.

Strigis Reader is developed with the assistance of generative AI and AI-powered coding tools, including OpenAI Codex.
