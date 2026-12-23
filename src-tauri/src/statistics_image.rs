use base64::prelude::*;
use std::{fs, path::Path, time::Duration};
use tauri::Manager;

type Result<T> = std::result::Result<T, &'static str>;

// Only generated portrait cards may enter the native file and share dialogs.
fn decode(content: &str) -> Result<Vec<u8>> {
    if content.len() > 12 * 1024 * 1024 {
        return Err("limit");
    }
    let bytes = BASE64_STANDARD.decode(content).map_err(|_| "format")?;
    if !bytes.starts_with(&[0xff, 0xd8]) || !bytes.ends_with(&[0xff, 0xd9]) {
        return Err("format");
    }
    let size =
        image::ImageReader::with_format(std::io::Cursor::new(&bytes), image::ImageFormat::Jpeg)
            .into_dimensions()
            .map_err(|_| "format")?;
    match size {
        (720, 900) | (1080, 1350) | (2160, 2700) => Ok(bytes),
        _ => Err("format"),
    }
}

#[tauri::command]
pub async fn export_statistics_image(
    window: tauri::WebviewWindow,
    content: String,
    share: bool,
) -> Result<bool> {
    let result = tauri::async_runtime::spawn_blocking(move || {
        let bytes = decode(&content)?;
        if !share {
            return crate::storage::save_data(window.app_handle(), "jpg", &bytes);
        }
        #[cfg(target_os = "android")]
        let cache = {
            let path: String = window
                .state::<crate::storage::Native>()
                .invoke("shareCache", serde_json::json!({}))
                .map_err(|_| "access")?;
            std::path::PathBuf::from(path)
        };
        #[cfg(windows)]
        let cache = window.path().app_cache_dir().map_err(|_| "access")?;
        let directory = cache.join("statistics-cards");
        fs::create_dir_all(&directory).map_err(|_| "access")?;
        // Receivers may open their copy asynchronously, even after the chooser closes.
        prune(&directory);
        let name = format!("strigis-{}.jpg", crate::catalog::id());
        let path = directory.join(&name);
        fs::write(&path, bytes).map_err(|_| "access")?;
        #[cfg(target_os = "android")]
        let opened = window
            .state::<crate::storage::Native>()
            .invoke::<bool>("shareStatistics", serde_json::json!({"name": name}))
            .map_err(|_| "share");
        #[cfg(windows)]
        let opened = windows_share::open(window, &path);
        if opened.is_err() {
            let _ = fs::remove_file(path);
        }
        opened
    })
    .await
    .unwrap_or(Err("access"));
    if result.is_err() {
        crate::log("error", "statistics.image_failed");
    }
    result
}

fn prune(directory: &Path) {
    let Ok(files) = fs::read_dir(directory) else {
        return;
    };
    for file in files.flatten() {
        let name = file.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("strigis-")
            && name.ends_with(".jpg")
            && file
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|time| time.elapsed().ok())
                .is_some_and(|age| age >= Duration::from_secs(86400))
        {
            let _ = fs::remove_file(file.path());
        }
    }
}

#[cfg(windows)]
mod windows_share {
    use super::*;
    use windows::{
        ApplicationModel::DataTransfer::{DataRequestedEventArgs, DataTransferManager},
        Foundation::TypedEventHandler,
        Storage::{IStorageItem, StorageFile},
        Win32::UI::Shell::IDataTransferManagerInterop,
        core::{HSTRING, Interface, factory},
    };

    // The manager and its subscription belong to the window's UI thread.
    thread_local! {
        static REQUEST: std::cell::RefCell<Option<(DataTransferManager, i64)>> = const { std::cell::RefCell::new(None) };
    }
    fn clear() {
        if let Some((manager, token)) = REQUEST.take() {
            let _ = manager.RemoveDataRequested(token);
        }
    }

    pub(super) fn open(window: tauri::WebviewWindow, path: &Path) -> Result<bool> {
        use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};
        struct Apartment;
        impl Drop for Apartment {
            fn drop(&mut self) {
                // SAFETY: balances the successful call on this blocking worker.
                unsafe { RoUninitialize() };
            }
        }
        // SAFETY: this operation runs off the UI thread and never moves across workers.
        unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.map_err(|_| "share")?;
        let _apartment = Apartment;
        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path.as_os_str()))
            .and_then(|operation| operation.join())
            .map_err(|_| "share")?;
        let file = windows::core::AgileReference::new(&file).map_err(|_| "share")?;
        let (sender, receiver) = std::sync::mpsc::channel();
        let view = window.clone();
        window
            .run_on_main_thread(move || {
                clear();
                let show = || -> windows::core::Result<()> {
                    let hwnd = view
                        .hwnd()
                        .map_err(|_| windows::core::Error::from_thread())?;
                    let interop = factory::<DataTransferManager, IDataTransferManagerInterop>()?;
                    // SAFETY: the live application window owns this HWND on the current thread.
                    let manager: DataTransferManager = unsafe { interop.GetForWindow(hwnd)? };
                    let done = sender.clone();
                    let token = manager.DataRequested(&TypedEventHandler::<
                        DataTransferManager,
                        DataRequestedEventArgs,
                    >::new(
                        move |_, args| {
                            let populate = || -> windows::core::Result<()> {
                                let data = args.ok()?.Request()?.Data()?;
                                data.Properties()?
                                    .SetTitle(&HSTRING::from("Strigis Reader"))?;
                                let items =
                                    windows_collections::IIterable::<IStorageItem>::from(vec![
                                        Some(file.resolve()?.cast()?),
                                    ]);
                                data.SetStorageItemsReadOnly(&items)
                            };
                            let result = populate();
                            let _ = done.send(result.as_ref().map(|_| true).map_err(|_| "share"));
                            result
                        },
                    ))?;
                    REQUEST.set(Some((manager, token)));
                    // SAFETY: same window and apartment as GetForWindow above.
                    unsafe { interop.ShowShareUIForWindow(hwnd) }
                };
                if show().is_err() {
                    let _ = sender.send(Err("share"));
                }
            })
            .map_err(|_| "share")?;
        let result = receiver
            .recv_timeout(Duration::from_secs(30))
            .unwrap_or(Err("share"));
        window.run_on_main_thread(clear).map_err(|_| "share")?;
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_supported_jpeg_cards_are_accepted() {
        assert!(decode("invalid!").is_err());
        assert!(decode(&BASE64_STANDARD.encode(b"not an image")).is_err());
        for (width, height, valid) in [
            (12, 15, false),
            (720, 900, true),
            (1080, 1350, true),
            (2160, 2700, true),
        ] {
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
                .encode(
                    &vec![0; (width * height) as usize],
                    width,
                    height,
                    image::ExtendedColorType::L8,
                )
                .unwrap();
            assert_eq!(decode(&BASE64_STANDARD.encode(jpeg)).is_ok(), valid);
        }
    }
}
