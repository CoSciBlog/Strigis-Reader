# Reader bars and Android volume keys

With hidden bars enabled, the reader uses the full available height. Tapping the center draws the bars over the page. They can temporarily cover the edges. Settings panels no longer shift the text column sideways. With permanent bars, hiding them for focus keeps their space so that the page stays still.

In Reading settings → Controls → Input device → Android volume buttons, enable the buttons and select a mapping. The selector reflects the two stored assignments. Existing custom mappings still work and each button remains editable.

| Mapping | Volume up | Volume down |
| --- | --- | --- |
| Turn pages (default) | Previous page | Next page |
| Font size or zoom | Increase | Decrease |
| Scroll | Up | Down |

Size changes apply to the current book in five percentage point increments for text or 0.25 zoom steps for fixed pages. Scroll actions move one fifth of the viewport when vertical movement is possible and otherwise use page navigation.

In speed reading, enabled buttons change the current book's rate by 10 words per minute within the existing 60–1,000 range. Read-aloud, open reader panels, image previews and Android touch exploration leave the keys with the system. The native handler accepts one event per press. See the [menu and volume key update](reader-menu.md) for the current behavior.

## Verification

The web build, type check, lint and 60 unit tests passed. The Edge reader suite passed 97 tests with one desktop-only test skipped on the phone layout. Tests simulate the Android bridge and key events. Physical key delivery and accessibility service behavior still need verification on Android.

The two cover tests passed three consecutive runs on each layout. They wait for the viewer to unmount before reopening it and measure the same canvas before and after the controls appear.

The local ARM64 debug APK uses the existing beta.34 version code 42. Android Build Tools verified the APK signature and confirmed the single arm64-v8a ABI. Use a separate test device or emulator without the release app installed. The debug certificate cannot update a release installation.
