# Reader menu and Android volume controls

Open Reading tools → Customize menu or Reading settings → Controls → Customize menu. Use the arrows to change the order within each group. The panel button moves a command to the end of the other group. Reset menu restores the original order with speed reading in the top bar. The choices apply across books and survive restarts. Back and Reading tools remain available so that settings can always be recovered. Fixed pages hide speech and speed reading. Search requires a searchable format.

On Android, enable the [volume buttons](reader-controls.md) in Controls and close the settings panel. The page-turn preset uses volume down to advance and volume up to go back. Android retains volume control when the reader is inactive, a panel is open, an image is enlarged, read-aloud is running or touch exploration is active. The app only handles events Android sends to the foreground activity.

The previous Android guard disabled both keys whenever any accessibility service was enabled. The reader now checks touch exploration, pairs each press with its release and ignores key repeats. Resuming the activity asks the active reader to reapply its settings even if the WebView never became hidden.

## Verification

The local Android x86_64 debug build installed on a read-only API 36 emulator. In the synthetic Island 2 EPUB, the toolbar showed the speed reading shortcut. With the page preset enabled through the Android UI, Android volume down advanced from page 1 to 2 and volume up returned to page 1. After going Home and resuming the activity, volume down advanced to page 2 again. Opening the shortcut and sending volume up and down changed the displayed rate from 300 to 310 and back to 300 words per minute. These were Android input events sent through adb.

Two Kotlin tests passed for key ownership, repeats, disabled controls, touch exploration and unrelated keys. Lint, frontend type checking, Vite, 63 frontend unit tests and five scheduler tests passed. The full browser run passed 237 cases with one desktop-only scenario skipped in the phone layout. Tests covered moving settings into the sidebar, restoring the toolbar, reload, speed reading and reapplying volume controls.

Physical phone buttons, manufacturer-specific key handling and TalkBack on a device remain unverified. The emulator results do not establish which condition caused the original report.
