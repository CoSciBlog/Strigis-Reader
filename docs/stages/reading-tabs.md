# Reading settings tabs

The book reader and general reading settings use a shared tab list. Reflowable books expose Layout, Typography, Colors, Screen, Widgets, Controls, Voice, Speed reading and My profiles. Fixed pages expose Layout, Screen, Widgets, Controls and My profiles. The separate controls and speech preference pages remain direct destinations.

The tab strip supports touch scrolling and overflow arrows. Left and Right cycle between tabs. Home and End select the first and last tab. Tab moves into the active settings. Changing the editing scope preserves the active tab if supported and falls back to Layout otherwise. The My profiles tab holds saved styles and the action to reset settings for the selected scope. Widgets and controls retain their own reset controls.

Lint, type checking, 39 frontend unit tests, 66 desktop and phone reader tests and two German layout checks passed. The initial accessibility check found a scrollable preview without keyboard access. The preview now joins the tab order when it overflows. Automated checks of four tabs at two viewport sizes then reported no violations. The Windows portable preview passed archive and embedded asset checks. Physical Android and screen reader tests remain pending.
