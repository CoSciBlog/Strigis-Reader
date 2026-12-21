# ADR 0001 · Shared offline shell

Accepted for stage 1 on 2026-12-21.

## Decision

Use Tauri 2 with the platform WebView, shared Vue 3, Pinia, Vue I18n and Vite. Keep native lifecycle and SQLite migrations in Rust. Keep Kotlin limited to Android integration. Use system fonts, original icons and Material 3 segmented controls in CSS, plus Android's Material 3 theme. This avoids adding a second UI component framework for two settings.

Use pnpm 11.25.0 already present on the host, a local Tauri CLI, Node 26.15.1 LTS and TypeScript 6.0.3. The TypeScript pin keeps the JavaScript compiler API used by vue-tsc. Validate compatibility with the actual type checker before moving to TypeScript 7. Use the existing Rust MSVC installation locally and pin the tested version in CI. Keep Cargo.lock and pnpm-lock.yaml under version control.

## Evidence and tradeoffs

- Checked official registry versions, peer ranges, published licenses, [Node support](https://nodejs.org/en/about/previous-releases), [Vite support](https://vite.dev/releases), [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) and OSV. Tested the selected set together. The framework and CLI are on the current Tauri 2 series. Older supported pins and transitive versions still require monitoring.
- The system WebView avoids shipping a browser engine. WebView update levels vary, particularly on Android. The production JS measured 49.33 kB gzip. The 866.85 kB original PNG dominates assets. No device performance benchmark has been run.
- Bundled SQLite gives a consistent STRICT-table implementation across both targets. It adds native build work and requires tracking SQLite updates. Initial display preferences stay local to the WebView to avoid exposing a native bridge solely for two values.
- Use API 30 minimum and compile/target 37. The generated Gradle template still relies on deprecated APIs. Use JDK 25 instead of the host default JDK 27. The original wrapper JAR differed from the 9.9.2 checksum. Replaced it with the [official matching wrapper](https://gradle.org/release-checksums/) and pinned the distribution hash.
- Tauri Android pulled Jackson 2.15.3 with OSV matches. Use the [Jackson BOM](https://github.com/FasterXML/jackson-bom) at 2.23.1 to align compatible modules. Recheck advisories and the dependency tree after template updates. Never regenerate Android over local changes without reviewing the diff.
- Keep the MIT grant limited to original project work. Preserve each upstream license, including file-level source obligations. See [third-party notices](../../THIRD_PARTY_NOTICES.md).
