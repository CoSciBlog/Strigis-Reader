# Beta manual acceptance checklist

Use this checklist on each intended target. Empty boxes are pending human validation. [Stage 9 evidence](stages/09-beta.md) distinguishes automated, emulator and packaging results. Record the date, revision, OS, WebView, viewport, input method, locale and pass, fail or blocked for every run. Use a disposable profile with synthetic books, a test WebDAV folder and no personal identifiers.

## Common workflow

- [ ] With two signed ARM64 test builds, check for updates, download and deny the installation source permission. Retry without another download, grant access and return. Cancel the Android installer, reopen it and confirm the update. Check that the version increased, the profile survived and no storage permission was requested. Revoke the source permission after testing.
- [ ] Start offline on a clean profile. Check basic diagnostics. Developer mode starts off. Enable it from Advanced, restart and verify the startup timing. Verify versions against the artifact. Missing values must be clearly identified.
- [ ] Upgrade a separate populated schema 6 fixture. Compare counts, progress, covers, custom art and sync settings. Check schema 7, integrity and foreign keys. Cancel optimization once, then confirm. Results should remain consistent.
- [ ] Import a folder, a duplicate and an invalid file. Confirm scan duration, cancel and retry. Open EPUB, TXT, PDF and CBZ. Switch chapters, zoom where available, change size, rebuild and reload. Confirm the saved passage and annotation survive. Check the last reader summary after closing.
- [ ] Filter diagnostic events by subsystem, severity and code. Change the threshold and retention, exercise rotation across restart and inspect selected clipboard text and exported JSON. Cancel removal before confirming it. Verify the reading history is intact.
- [ ] Select a subset of events. Compare the preview with diagnostics.json inside the saved ZIP. Repeat with recent events and optional settings enabled. Check for fixture paths, URLs, credentials, book text, user names and notes. Cancel the picker and verify no automatic upload.
- [ ] With an offline queue, compare pending counts before and after a connection test. Bring the test server online, retry once, create a conflict on another test device, review and sync. Local queue refresh must preserve disabled categories. Inspect retries, errors and last success.
- [ ] Create and restore a selective backup in a disposable profile. Verify an invalid backup leaves local data intact. Check that the developer switch and event journal do not transfer. Delete the journal and turn monitoring off. Relaunch and verify the basic view.
- [ ] Exercise English and German at normal and 150% size, dark, light and high contrast. Enable reduced motion. Check reading order, visible focus, labels, selected states, errors and confirmation text. No action should require precise pointing, motion or color alone.

## Android smartphone

- [ ] Test ARM64 on Android 11 and a current release. Check portrait, landscape, on-screen keyboard, gesture navigation, system Back, display cutouts and the narrow diagnostics picker. Ensure footer controls and focused fields remain reachable.
- [ ] With TalkBack and larger system text, traverse the log filters, row checkboxes, disclosure, ZIP preview and maintenance confirmation. Verify announcements and return focus. Try an external keyboard and volume keys outside the reader.
- [ ] Use the Android document picker. Cancel once, revoke a test folder grant and reconnect it. Background, sleep and resume during a scan and during reading. Test a real low-memory device, including process recreation and sustained image browsing.

## Android tablet

- [ ] Verify rail and wide layout transitions in both orientations and split screen. Resize with an active document, a filtered log and a support preview. Check scroll position, focus, long translations and no hidden maintenance actions.
- [ ] Use a hardware keyboard, pointer, touch and TalkBack. Test double-page PDF and CBZ, large text, removable storage and multi-window suspend and resume.

## Foldable

- [ ] Move between cover and inner screens during reading, log selection and confirmation. Fold, unfold and rotate. Verify one reader session, restored position, correct focus, no duplicate saves and no unexpected confirmation.
- [ ] Test a physical hinge and tabletop posture. Check touch targets, text and modal placement around the occlusion. Record any overlap. Browser viewport changes alone cannot validate a hinge.

## Windows

- [ ] Verify the x64 executable with the development server stopped. Check build identity, OS and WebView values, memory, frame measurement and diagnostics after closing and reopening.
- [ ] Use Tab, Shift+Tab, Enter, Space and Escape. Check focus across the sidebar, settings, log filters, selection and confirmation with Narrator, keyboard only and mouse. Check system contrast, 100–200% display scaling and a narrow window.
- [ ] Select Unicode paths. Cancel export, try an existing destination, then save to a new file. Verify export contents. Close during navigation and reopen. Check position persistence and that an interrupted network request leaves recoverable local state.

Record failures with synthetic reproduction steps. Share only reviewed evidence using a private channel. Never attach credentials, actual books or an entire profile.
