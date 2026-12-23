# Reading statistics as JPEG images

2026-12-23 · maintenance report

## Using the feature

- Open Statistics and choose **Share statistics as an image** to preview a JPG for all libraries, a selected library or one book. Pick all time, the displayed year or a month selected in the chart.
- In book information, expand **Book statistics** for a card with the available cover, title, author, format, current progress and reading activity. A missing cover uses the Strigis initial.
- Choose **Save JPG** or **Share**. The system chooser receives only the image. Select 720 × 900, 1080 × 1350 (default) or 2160 × 2700 pixels in Settings → General.

A reading session with measured time is required. With no month selected, the preview opens on all time. Choose the year in the preview to use the year shown in the chart. The seven bars compare reading time grouped by local weekday from Monday through Sunday. The card shows words per minute when available, otherwise fixed-layout pages per hour or average daily reading time. Status and progress are current, even on historical cards.

## Implementation and privacy

The WebView composes a 4:5 image locally. The preview, save and share actions use the same JPEG bytes. The local resolution preference resets to 1080 pixels wide and stays outside synchronized settings. Global summaries exclude book details. A filtered library includes its display name. Check the preview before sharing because book and library titles can contain private information. Book artwork can use the existing network preview provider. No original file, notes, session data or file locations are attached.

The native command checks JPEG framing, dimensions and a size limit. Saving uses the existing Windows file picker or Android document picker. Windows supplies a read-only storage item to the system Share UI. Android grants temporary read access to a single FileProvider URI. Staged images have random filenames in an app cache subdirectory. Subsequent shares attempt to remove copies older than 24 hours. Successful handoff means that the chooser received the image. The recipient and delivery remain under the user's control.

## Verification and limitations

Tests cover local weekday grouping, supported image sizes, invalid data, global and per-title previews, cover pixels in the decoded JPEG, missing cover fallback, cancelling and retrying saves, and sharing the exact preview. Browser tests simulate native calls. Receiving apps, physical Android devices and the live Windows share sheet still need manual acceptance. Long book metadata may be abbreviated to fit.
