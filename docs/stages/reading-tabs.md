# Reading settings tabs

The book reader and general reading settings use a shared tab list. Reflowable books expose Layout, Typography, Colors, Screen, Widgets, Controls, Voice, Speed reading and My profiles. Fixed pages expose Layout, Screen, Widgets, Controls and My profiles. The separate controls and speech preference pages remain direct destinations.

## Scrolling through settings

In app settings and the reader, tap a checkbox directly to toggle it. Drag the thumb horizontally to adjust a slider. The track is available for vertical scrolling. Labels keep their accessible names and help text. Keyboard users can focus a control with Tab and use Space on a checkbox or the arrow keys on a slider.

## Desktop sidebar

The in-book reading settings use a wider right sidebar. At a 16 px base font size it grows from 512 to 736 px on desktop. The reflowable text column shifts into the left margin where space permits, keeping its width and page breaks. Narrow windows and fixed pages may still be partially covered until the panel closes. Search and contents retain their compact panels.

At window sizes of at least 60 rem wide and 38 rem high, the in-book tabs wrap into two rows. The controls for text size and other numeric values share one line with their labels. Phones retain the bottom sheet.

The tab strip supports touch scrolling and overflow arrows in compact layouts. Left and Right cycle between tabs. Home and End select the first and last tab. Tab moves into the active settings. Changing the editing scope preserves the active tab if supported and falls back to Layout otherwise. The My profiles tab holds saved styles and the action to reset settings for the selected scope. Widgets and controls retain their own reset controls.

## Desktop verification

The German desktop test checks the panel at 1024, 1366 and 1920 px, keyboard dismissal, the compact tab strip at 540 px height and the separate search panel. The page width stays unchanged. Biome, type checking, the web build, 48 unit tests and 75 reader tests passed. The desktop-only resize test was skipped in the phone project. The portable Windows debug build started and closed successfully with an isolated profile.

## Original tab verification

Lint, type checking, 39 frontend unit tests, 66 desktop and phone reader tests and two German layout checks passed. The initial accessibility check found a scrollable preview without keyboard access. The preview now joins the tab order when it overflows. Automated checks of four tabs at two viewport sizes then reported no violations. The Windows portable preview passed archive and embedded asset checks. Physical Android and screen reader tests remain pending.
