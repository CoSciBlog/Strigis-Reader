# Strigis Reader credits

## Project

[CoSciBlog and the Strigis Reader contributors](https://github.com/CoSciBlog/Strigis-Reader) develop and maintain the reader, its English and German interface, documentation and tests. Git history records individual contributions. The original code uses the [MIT license](LICENSE).

Strigis Reader is developed with the assistance of generative AI and AI-powered coding tools, including OpenAI Codex.

## Artwork and icons

- The project supplied the owl and book wordmark in [logo-01.png](assets/design/logo-01.png). It appears unchanged in About and licenses. No artist name or separate artwork license was supplied.
- The [transparent owl](assets/design/owl.png) and [twilight lake illustration](assets/design/lake.png) were created with OpenAI image tools. The owl derives from the supplied wordmark. Tauri's icon command generated the native icon sizes.
- The interface uses icons from Lucide contributors, including designs derived from Feather. The [icon notices](docs/licenses/lucide.txt) preserve both sets of terms.

## Software

| Area | Projects and contributors |
| --- | --- |
| App and interface | Tauri, Rust, Vue, Vue I18n, Pinia and TypeScript |
| Books and documents | Mozilla PDF.js, hhk-png's Lingo Reader MOBI parser, Ivan Nikulin's parse5, zip, roxmltree and image |
| Local data | SQLite, rusqlite and Serde |
| Network access | ureq, rustls, ring, url and suppaftp |
| Platform integration | Kotlin, Android platform services, JNI, windows-rs and Microsoft Edge WebView2 |
| Build and verification | Vite, Biome, Vitest, Playwright, Gradle and NSIS |

The project created the synthetic test stories, page artwork and documents. Kindling helped generate the Kindle fixtures. The Kindling executable is excluded from the app.

## License records

See the [third-party notices](THIRD_PARTY_NOTICES.md) and [dependency inventory](docs/dependencies.csv) for component versions, authors and licenses. The inventory includes build tools and platform variants. The release notices archive includes additional license texts and the corresponding source archives for the MPL-covered Rust crates. Third-party works retain their own terms. Artwork provenance is recorded above.
