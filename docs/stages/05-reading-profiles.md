# Stage 5 · Reading profiles and playback

2026-12-21 · 0.1.0-alpha.5 · build 5 · codex/reading-profiles

Reviewed stage 4 at 3b56c67. The stage 5 brief moves interaction and playback ahead of the previous roadmap proposal. The [architecture decision](../decisions/0004-reading-controls.md) explains platform choices and privacy boundaries. The [stage 4 format limits](04-reader.md) still apply.

## Using the reader

**Choose defaults.** Go to Settings → Reader. Choose All formats or a specific file format. In a book, Reading settings initially edits This book. Changes apply immediately. Only the settings changed at that level override inherited values. Reset clears the entire selected layer. For reusable settings, open My profiles, enter a name and choose Save profile. Selecting a saved name applies its snapshot. Reusing the same name replaces it. The list retains the latest 40 snapshots.

**Adjust text.** Reflowable books support family, size, weight, line height, letter and word spacing, paragraph spacing, indentation, alignment, four margins, hyphenation, direction and pagination. The preview shows a localized sample. Colors offers light, dark, sepia and e-ink presets plus custom ink, paper and highlight colors. E-ink sets heavier text and instant page changes. Users can choose instant, fade or slide transitions. Reduced motion suppresses transitions.

**Import a font.** Choose Typography → Import font. Use a single TTF or OTF up to 5 MiB that you are allowed to use. The private font slot is shared. Replacing it changes the face used by all profiles that select it. Remove imported font deletes that copy. Unavailable fonts use a fallback. Font weights and automatic hyphenation depend on the face, language and WebView.

**Place widgets.** Reading settings → Widgets lets each widget use the header, footer, top overlay or bottom overlay. Choose start, center or end alignment, value alone or label and value, size, color, opacity and visibility. Book and chapter titles, current and total pages, book and chapter percentages, section position, estimated chapter and book time, local clock, battery, session duration and observed reading speed are available when meaningful. Page numbers in reflow are local to the current section. Continuous reflow has no generated page count. Missing readings stay hidden.

Estimates use whitespace-delimited words. Speed starts after five seconds of sampled forward movement. Long gaps and large jumps are discarded. Time estimates initially use 220 words per minute and then observed pace. Book time assumes subsequent sections are like the current one. Chapter lengths, jumps and text without spaces can make these estimates inaccurate. Duration counts foreground time in the reader, including menus. Session timing and pace remain in memory.

**Map inputs.** Open Settings → Controls and gestures or Reading settings → Controls. Select a device and choose actions for the listed inputs. Reset all controls restores the following defaults. Widgets and controls are common to every profile.

| Input | Default |
| --- | --- |
| Left and right edges, horizontal swipes, left and right arrows | Turn by reading direction. Edge width is adjustable from 10% to 40% on each side |
| Center, double tap | Center is unassigned. Double tap toggles distraction-free reading. The eye button restores controls |
| Shift plus left or right, Home and End | Previous or next section, beginning or end |
| Page Up, Page Down, Space | Previous, next, next |
| F, M, T, R | Distraction-free mode, fullscreen, speech, speed reading |
| Wheel up or down | Previous or next when the page does not scroll. Middle and secondary clicks start unassigned |
| Pinch and drag | Zoom fixed pages between 1× and 4× and pan. Panning takes precedence on wide pages |
| Android volume up and down | Opt-in previous and next. Disabled in panels, during playback, when unfocused and with Android accessibility services enabled |
| Standard gamepad | Opt-in D-pad left and right by direction, A next and B previous. Requires WebView gamepad support |

**Use reading tools.** The three dots open distraction-free mode, fullscreen and supported playback options. Screen settings include reader-local brightness, dimming, simulated warm light and optional screen awake. Warmth adds an amber tint. These controls do not write system brightness settings.

## Playback and capability boundaries

| Area | Behavior |
| --- | --- |
| Reflow adapters | EPUB, TXT, FB2, supported MOBI and AZW3 provide text blocks for narration and RSVP. PDF and CBZ retain fixed layouts and zoom. Both hide playback actions |
| Windows | Microsoft speech synthesis produces waveform audio from installed voices for Web Audio playback. Native window fullscreen and display requests. Desktop orientation follows the window. No volume-key remapping |
| Android | Offline-capable installed system voices only. Optional orientation requests, transient system bars, screen-awake flag, battery and volume keys. Device policy can limit rotation and bars |
| Browser preview | Playwright simulates the native library and device bridge. A browser without Tauri has no native library or system voice bridge |

Select an offline voice by language and name. Adjust rate, pitch, sleep timer and automatic advancement. Play, pause, skip backward or forward, or stop to return to the text. Resume restarts the current sentence or bounded segment. The player shows the segment and highlights it in the document where CSS highlights are supported. Sleep time is in minutes from Play. Zero disables it. Voice engines control pitch fidelity. Playback pauses when the app is hidden. No remote fallback is used.

Speed reading uses rapid serial visual presentation (RSVP) with 60–1,000 words per minute, one to five words per group, a colored recognition character in the first word, optional sentence and paragraph pauses, text size and colors. Each mode shows cue position and estimated book progress. Playback and normal reading share the existing SQLite locator. Stopping returns to the current passage. Rapid playback periodically flushes the exact content offset. A forced termination can lose the last few seconds. Long sections are bounded to 150,000 rapid cues or 50,000 speech segments.

## Verification

- Ran Biome format and lint, Vue TypeScript checking, Vite production build, Cargo format check, strict Clippy and locked Rust tests. All 78 automated tests passed, including 18 Rust, 16 Vitest and 44 Playwright cases across Edge desktop and phone layouts. See [testing](../TESTING.md). The optional valid-font path used an installed Windows font in temporary browser profiles. No font or device data was committed.
- Covered inheritance, named profile reload, widget placement, focus mode, fullscreen bridge requests and reset, key remapping, synthetic pinch, malformed font rejection, local font restoration and removal, speech pause, resume, skip and cancellation with simulated audio, and exact word restoration. Phone reopening initially exposed column spacing drift. Container-relative gaps and preserving the searched offset fixed the regression. Both layouts passed two targeted repeats before the full suite.
- A native Windows test generated RIFF waveform data with an installed voice. An intermediate Android API 36 x86_64 build used the previous stage's synthetic EPUB on the test emulator. Verified the unavailable-voice message, landscape orientation (851 × 393), an observed battery value, the active keep-awake window, volume-down page navigation from 1 to 2, fullscreen toggle and timed RSVP progression. Close restored portrait (393 × 851) and released the keep-awake window. Removed debug forwarding and stopped the emulator.
- The dependency inventory stays at 652 entries. The existing Windows bindings are now direct and their MIT notice is available offline. pnpm audit and the OSV inventory check reported no advisories.

## Local debug builds

Built with `pnpm windows` and `pnpm android` from implementation commit `20d8b2531ae4`. Launched Windows without a dev server. UI Automation verified the German library, reader profile editor, offline voice picker, speech controls, diagnostics, revision and SQLite schema 3. The Android package passed apksigner v2 verification. aapt2 confirmed version code 5, minimum SDK 30, target 37 and ARM64 only. Verified the embedded revision, StoragePlugin and ReadingPlugin. The debug manifest retains its existing network permissions. There are no additional brightness, wake lock or broad storage permissions.

| Ignored file | SHA-256 |
| --- | --- |
| src-tauri/target/debug/strigis-reader.exe | 0EF19CC03934BFB1A0D41F7FA6FDA9D6E0E4BFA9C1B1002E21DECE664EFFB290 |
| src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk | AF75EAFC153C02BA2E750D38ECC3594489C090494B722E4712646314398C74DB |

## Remaining limits

- No physical Android ARM64, foldable, controller, accessibility-service or long-duration battery test. The emulator lacked a local TTS engine. Audible output, voice-specific pitch, multi-chapter narration and real-time sleep timer expiry need hardware testing. The Windows test verified generated audio bytes. Browser playback lifecycle tests used a simulated audio device.
- The x86_64 emulator run preceded final column spacing, preview, focus and battery handling refinements. Browser tests were repeated after the changes. The ARM64 APK was inspected without a connected ARM64 device.
- The profile list and individual overrides are local. Removing a library leaves overrides associated with its old book IDs. Quick estimates can be inaccurate for uneven chapters or rapid jumps. RSVP groups use whitespace and punctuation. Languages without space-separated words need better segmentation.
- Vite still warns about the lazy PDF chunk and the optional sax stream import. MSVC logged library creation. Gradle and Java emitted compatibility warnings. Tauri used a copy fallback for Windows symlinks.
- No remote CI run, release signing, push, tag or publication. Work stops at stage 5.

## Fullscreen

The app setting is off by default. **Settings → Appearance and accessibility → Fullscreen app** changes the current window and persists locally on the device. It stays outside portable preferences and sync. Resetting the app settings turns it off.

**Reading settings → Screen → Fullscreen while reading** supports **Follow app setting**, **On** and **Off**. Existing profiles follow the app. A book override takes precedence over its format and the global reading profile. The reader toolbar action and its default M shortcut are temporary. Closing the reader restores the app choice. Hiding the reader menus remains a separate control.

On Android the activity hides status and navigation bars and allows transient edge swipes. It reapplies the request when the window regains focus. System dialogs, keyboards and device policy can temporarily affect the bars. Window cutout padding and in-app navigation remain available. On Windows, Escape exits fullscreen outside dialogs.

An API 36 x86_64 emulator with three-button navigation reproduced a bottom tab overlap in normal mode. The activity now reserves the visible system and cutout insets and forwards the remaining insets to the WebView. With the corrected debug APK, both bars stayed hidden across app restart and resume. A reader-only setting hid them on opening and reopening a synthetic EPUB and restored them on close. A bottom swipe temporarily exposed both bars. The reading area gained 132 physical pixels in height on this emulator. Physical Android and native Windows fullscreen interaction remain untested for this change.

### Android system bars with reader menus

In **Reading settings → Screen**, turn on **Show status and navigation bars with menus in fullscreen**. With **Hide header and footer when reading** enabled under Controls, tap the center of the page to show or hide both sets of controls. This preference defaults to off and supports global, format and book overrides. It takes effect only in fullscreen. Focus mode, speech and speed reading keep the system bars hidden. Closing the book restores the app setting.

Android handles display cutouts in the activity. In linked fullscreen the WebView keeps its size while the controls use the remaining status and navigation insets. The footer progress bar follows the reader controls and stays above the navigation buttons when visible. System gestures and Android policy can temporarily override visibility.

Verification used a debug APK on an API 36 x86_64 emulator with three-button navigation. Both bars followed center taps, including after reopening the synthetic EPUB and returning from Home. The top controls cleared the 136-pixel status area and the bottom controls cleared the 132-pixel navigation area. Screenshot comparisons across repeated toggles found identical pixels in the unobscured text area. Physical devices, gesture navigation and vendor-specific insets remain unverified.

The web build, type check, formatting, lint and Clippy passed. All 72 frontend unit tests, five scheduler tests and 121 Edge reader tests passed. The phone profile skipped one desktop-only test. Browser coverage includes simulated side navigation, the disabled default, windowed mode, profile inheritance, resume and unchanged page geometry.
