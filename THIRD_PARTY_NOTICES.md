# Third-party notices

See [Credits](CREDITS.md) for the contributors and artwork provenance. The [MIT license](LICENSE) covers original Strigis Reader code. The tables and license texts below document third-party works separately. Open **Settings → About and licenses** to review notices offline. The release notices ZIP includes the dependency inventory, license texts and covered source archives.

Update checks use the existing semver 1.0.28 crate by David Tolnay directly under the MIT option. The inventory and generated license collection already cover this version.

[The component inventory](docs/dependencies.csv) records version, source, upstream author or project, SPDX expression and redistribution notes for all 160 npm lock entries, 441 external Cargo packages and 80 resolved Maven runtime modules or constraints. This includes platform variants and build-only dependencies. Where metadata omits individual authors, project contributors are credited collectively. Upstream files govern copyright and licensing.

Network library sources add [suppaftp](docs/licenses/suppaftp-13.1.0.txt) 13.1.0 under the MIT option. The FTP build includes lazy-regex and its proc macros (Canop, MIT) and Jiff. The lockfile also covers portable-atomic and portable-atomic-util. The generated texts include the Canop license and the additional dependency notices. DAV reuses the HTTPS stack and percent-encoding. SMB access uses OS services. No cloud provider SDKs or trademarks are bundled.

For stage 10 the Windows and Android distribution builds include the inventory, this document, the reviewed offline texts and additional package licenses generated from local build caches. The notices ZIP also contains the exact five MPL-covered Rust crate archives under source/. See the [MPL distribution guidance](https://www.mozilla.org/en-US/MPL/2.0/FAQ/). Retain these files with any authorized copy. NSIS 3.13 and Tauri's NSIS plugin are installer tooling. The beta remains subject to final review of the target-specific payload, applicable notices and artwork permissions.

Stage 9 keeps the same 673 inventory entries. It enables SQLite profile tracing in rusqlite and additional system APIs in the Microsoft windows package. ZIP generation reuses zip. The workload fixtures generate original text, PDF commands and pixels at test time. The [beta review](docs/security_best_practices_report.md) records audit scope and remaining redistribution checks.

Stage 8 introduces no new dependency versions. The catalog parsers use the existing roxmltree and serde_json packages. Network and backup operations reuse ureq, rustls, ring, sha2 and base64. Image processing and temporary storage reuse image and tempfile. The existing windows package enables additional shell APIs for three project links. Android uses system intents and the document picker. OPDS fixtures are original synthetic data. No catalog content or third-party artwork is distributed with the app.

Stage 7 adds [ureq](docs/licenses/ureq-3.6.0.txt) 3.6.0 and [rustls](docs/licenses/rustls-0.23.49.txt) 0.23.49 under MIT, and [ring](docs/licenses/ring-0.17.14.txt) 0.17.14 under Apache-2.0 and ISC. Retain the BoringSSL and once_cell notices. The [webpki-roots data](docs/licenses/webpki-roots-1.0.12.txt) uses CDLA-Permissive-2.0. Include those terms with the data. The [offline notices](docs/licenses/) also cover ureq-proto, utf8-zero, getrandom, rustls-pki-types, rustls-webpki, subtle and untrusted. Additional Windows target packages use the Microsoft MIT option. The inventory includes existing url and jni packages used directly in this stage. No third-party service credentials are bundled.

Stage 5 uses the existing [Microsoft windows bindings](docs/licenses/windows.txt) 0.62.2 directly under MIT for local speech, screen management and battery status. Preserve Microsoft's copyright and permission notice. Android speech and display functions come from the operating system. System voices and fonts remain external. No imported font files or voice packages are distributed with Strigis.

Stage 4 uses [Mozilla PDF.js](docs/licenses/pdfjs-dist.txt) 6.5.438 with its local worker under Apache-2.0, [parse5](docs/licenses/parse5.txt) 8.1.1 and [Lingo Reader mobi-parser](docs/licenses/lingo-reader+mobi-parser.txt) 0.4.7 under MIT. Keep the Apache license, copyright and applicable notices with the PDF.js code and identify any changes to upstream files. The adapters are separate project code.

The reader dependency notices include [Lingo shared](docs/licenses/lingo-reader+shared.txt), [fflate](docs/licenses/fflate.txt), [events](docs/licenses/events.txt) and [path-browserify](docs/licenses/path-browserify.txt) under MIT, [entities](docs/licenses/entities.txt) under BSD-2-Clause and [sax](docs/licenses/sax.txt) under BlueOak-1.0.0. Include the Blue Oak license text or its published URL with copies. [Kindling](https://github.com/open-greek/kindling) 0.46.4 (MIT) is an optional tool for regenerating test inputs. Its executable is excluded from the app.

Stage 3 adds serde, uuid, sha2, zip, roxmltree, image, base64, tempfile and Windows-only rfd as direct Cargo dependencies. The inventory includes their exact versions and license terms. The test corpus is generated locally by the project from original strings and pixel data.

The interface uses [Lucide Vue](docs/licenses/lucide.txt) 1.94.0 under ISC, with additional MIT terms for icons derived from Feather, and [Tauri API](docs/licenses/tauri-api.txt) 2.13.0 under MIT. Preserve both icon notices. The in-app licenses section includes these texts offline.

Selected upstream texts are in [docs/licenses](docs/licenses/), including the Tauri template license and Gradle distribution license and NOTICE. No public binary distribution has been made.

## Additional components and assets

| Component and source | Version | Credit | SPDX | Obligations |
| --- | --- | --- | --- | --- |
| [Project artwork](assets/design/logo-01.png) and generated icon sizes | logo-01 | Supplied by project, artist unspecified | NOASSERTION | Preserve the asset. Confirm redistribution rights before publication |
| [Owl variation](assets/design/owl.png) and [lake illustration](assets/design/lake.png) | Stage 2 | Generated with OpenAI image tools for this project | NOASSERTION | The owl derives from the project logo. Review artwork rights before publication |
| [SQLite](https://www.sqlite.org/copyright.html) amalgamation bundled by libsqlite3-sys | 3.55.0 | SQLite authors | LicenseRef-SQLite-Public-Domain | Upstream public domain dedication, keep provenance |
| [Gradle wrapper and scripts](https://github.com/gradle/gradle/tree/v9.9.2/gradle/wrapper) | 9.9.2 distribution and JAR | Gradle authors | Apache-2.0 | Include license and notices. Tauri template scripts retained, JAR aligned and distribution checksum added |
| [Android Gradle Plugin](https://developer.android.com/build/releases/gradle-plugin) | 9.5.2 | Android Open Source Project | Apache-2.0 | Build tool, retain terms and notices if redistributed |
| [Kotlin Gradle Plugin](https://github.com/JetBrains/kotlin) | 2.2.10 | JetBrains and contributors | Apache-2.0 | Build tool, retain terms and notices if redistributed |
| [JUnit](https://github.com/junit-team/junit4) | 4.13.2 | JUnit contributors | EPL-1.0 | Test declaration only. Provide license and applicable sources if distributed |
| [AndroidX Test](https://github.com/android/android-test) | ext:junit 1.1.4, espresso-core 3.5.0 | Android Open Source Project | Apache-2.0 | Test declarations only, retain license and notices |
| [pnpm](https://github.com/pnpm/pnpm) | 11.25.0 | pnpm contributors | MIT | Tool, preserve copyright and permission notice |
| [Node.js](https://nodejs.org/dist/v26.15.1/) | 26.15.1 | Node.js contributors | MIT | Development runtime only. Preserve bundled third-party terms if distributing |
| [GitHub Actions](https://github.com/actions) | checkout 7.0.1, setup-node 7.2.0, setup-java 6.3.0 | GitHub and contributors | MIT | Hosted CI tools, retain notices if vendored |

WebView2, Android WebView, JDK, SDK, NDK, MSVC and Windows SDK are external platform or development prerequisites governed by their vendors. No SDK, browser engine or JDK is included in source control. The Android scaffold comes from the Tauri CLI. Local changes include application identity, resources, manifest settings, version fallback, Gradle integrity checks and Jackson alignment.

## Redistribution review

- For MIT, ISC and BSD retain the respective copyright, permission, conditions and disclaimer texts. Observe BSD non-endorsement clauses. Where an OR expression permits MIT, use that option. For AND expressions meet both sets of terms.
- For [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0), preserve attribution, license and applicable NOTICE files, identify changes and observe patent terms. Retain the LLVM exception where applicable.
- For [MPL-2.0](https://www.mozilla.org/en-US/MPL/2.0/), retain notices, make the exact covered source files and modifications available and tell recipients how to obtain them. The CSV links to versioned packages. Rust packages include cssparser, cssparser-macros, dtoa-short, selectors and option-ext. Lightning CSS is frontend tooling. Do not extend the MIT grant to MPL files.
- For Unicode-3.0 include the Unicode copyright and permission notice. For Zlib keep the notice, acknowledge origin and mark altered sources. Do not misrepresent authorship.
- Before a public release, reconcile the packaged libraries against the inventory, collect full upstream notices and covered source for each shipped target, check artwork rights and review any new terms. A metadata audit alone cannot certify release compliance.

## Refreshing the inventory

After building Android, use PowerShell 7 and Python 3.11+ in the project root. The script reads Gradle resolution output, Cargo metadata and registry manifests and sends public package names and versions to OSV. It prints advisory IDs for review. It does not send application data.

```powershell
. ./scripts/environment.ps1
New-Item -ItemType Directory -Force .tools | Out-Null
./src-tauri/gen/android/gradlew.bat -p src-tauri/gen/android :app:dependencies --configuration universalReleaseRuntimeClasspath --offline --console=plain *> .tools/gradle-deps.log
python scripts/inventory.py
```
