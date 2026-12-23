use std::{fs::File, io};
#[derive(Clone, serde::Deserialize, Debug)]
pub struct Entry {
    pub locator: String,
    pub name: String,
    pub directory: bool,
    pub size: i64,
    pub stamp: i64,
}
pub trait Storage: Sync {
    fn network(&self) -> String {
        #[cfg(windows)]
        return crate::sync::platform::connection_kind();
        #[cfg(not(windows))]
        "offline".into()
    }
    fn free_bytes(&self, path: &std::path::Path) -> io::Result<u64> {
        #[cfg(windows)]
        {
            use windows::{Win32::Storage::FileSystem::GetDiskFreeSpaceExW, core::HSTRING};
            let mut free = 0;
            let name = HSTRING::from(path.as_os_str());
            // SAFETY: name is NUL terminated and free is writable for this synchronous call.
            unsafe { GetDiskFreeSpaceExW(&name, Some(&mut free), None, None) }
                .map_err(io::Error::other)?;
            Ok(free)
        }
        #[cfg(not(windows))]
        {
            let _ = path;
            Err(io::ErrorKind::Unsupported.into())
        }
    }
    fn vault(&self, _seal: bool, _data: &str) -> crate::catalog::Result<String> {
        Err(crate::catalog::Failure("vault"))
    }
    fn local_access(&self) -> bool {
        true
    }
    fn label(&self, locator: &str) -> String {
        if locator.starts_with("content:") {
            return String::new();
        }
        std::path::Path::new(locator)
            .file_name()
            .map(|name| format!("{}/", name.to_string_lossy()))
            .unwrap_or_default()
    }
    fn pick(&self, mode: &str) -> io::Result<Vec<String>>;
    fn list(&self, locator: &str, directory: bool) -> io::Result<Vec<Entry>>;
    fn open(&self, locator: &str) -> io::Result<File>;
}

#[cfg(windows)]
pub struct Native;
#[cfg(windows)]
impl Native {
    fn entry(path: &std::path::Path) -> io::Result<Entry> {
        let m = path.symlink_metadata()?;
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        Ok(Entry {
            locator: path.to_string_lossy().into_owned(),
            name: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            directory: m.is_dir(),
            size: m.len() as i64,
            stamp: m.last_write_time() as i64,
        })
    }
}
#[cfg(windows)]
impl Storage for Native {
    fn vault(&self, seal: bool, data: &str) -> crate::catalog::Result<String> {
        crate::sync::platform::protect(seal, data).map_err(crate::catalog::Failure)
    }
    fn pick(&self, mode: &str) -> io::Result<Vec<String>> {
        let dialog = rfd::FileDialog::new();
        let paths = match mode {
            "folder" => dialog.pick_folder().into_iter().collect(),
            "files" => dialog.pick_files().unwrap_or_default(),
            _ => dialog.pick_file().into_iter().collect(),
        };
        Ok(paths
            .into_iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect())
    }
    fn list(&self, path: &str, directory: bool) -> io::Result<Vec<Entry>> {
        let root = Self::entry(path.as_ref())?;
        if root.directory != directory {
            return Err(io::ErrorKind::NotFound.into());
        }
        if !directory {
            return Ok(vec![root]);
        }
        let mut result = Vec::new();
        for child in std::fs::read_dir(path)? {
            match Self::entry(&child?.path()) {
                Ok(e) => result.push(e),
                Err(e) if e.kind() == io::ErrorKind::InvalidInput => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(result)
    }
    fn open(&self, path: &str) -> io::Result<File> {
        File::open(path)
    }
}

#[cfg(target_os = "android")]
pub struct Native(pub tauri::plugin::PluginHandle<tauri::Wry>);
#[cfg(target_os = "android")]
impl Native {
    pub fn invoke<T: serde::de::DeserializeOwned>(
        &self,
        cmd: &str,
        args: serde_json::Value,
    ) -> io::Result<T> {
        self.0
            .run_mobile_plugin(cmd, args)
            .map_err(|_| io::ErrorKind::PermissionDenied.into())
    }
}
#[cfg(target_os = "android")]
impl Storage for Native {
    fn network(&self) -> String {
        self.invoke("cloudNetwork", serde_json::json!({}))
            .unwrap_or_else(|_| "offline".into())
    }
    fn free_bytes(&self, path: &std::path::Path) -> io::Result<u64> {
        self.invoke("freeBytes", serde_json::json!({"path":path}))
    }
    fn vault(&self, seal: bool, data: &str) -> crate::catalog::Result<String> {
        self.invoke("vault", serde_json::json!({"seal":seal,"data":data}))
            .map_err(|_| crate::catalog::Failure("vault"))
    }
    fn local_access(&self) -> bool {
        self.invoke("localAccess", serde_json::json!({}))
            .unwrap_or(false)
    }
    fn label(&self, locator: &str) -> String {
        self.invoke::<String>("label", serde_json::json!({"uri":locator}))
            .map(|name| format!("{name}/"))
            .unwrap_or_default()
    }
    fn pick(&self, mode: &str) -> io::Result<Vec<String>> {
        self.invoke("pick", serde_json::json!({"mode":mode}))
    }
    fn list(&self, locator: &str, directory: bool) -> io::Result<Vec<Entry>> {
        self.invoke(
            "entries",
            serde_json::json!({"uri":locator,"directory":directory}),
        )
    }
    fn open(&self, locator: &str) -> io::Result<File> {
        use std::os::fd::FromRawFd;
        let fd: i32 = self.invoke("read", serde_json::json!({"uri":locator}))?;
        if fd < 0 {
            return Err(io::ErrorKind::NotFound.into());
        }
        // SAF plugin runs in this process and relinquishes sole ownership via detachFd().
        Ok(unsafe { File::from_raw_fd(fd) })
    }
}

#[tauri::command]
pub async fn export_reading(
    app: tauri::AppHandle,
    extension: String,
    content: String,
) -> Result<bool, &'static str> {
    if content.len() > 64 * 1024 * 1024 || !matches!(extension.as_str(), "json" | "csv" | "md") {
        return Err("limit");
    }
    tauri::async_runtime::spawn_blocking(move || save_data(&app, &extension, content.as_bytes()))
        .await
        .map_err(|_| "access")?
}
pub(crate) fn save_data(
    app: &tauri::AppHandle,
    extension: &str,
    content: &[u8],
) -> Result<bool, &'static str> {
    use std::io::Write;
    let diagnostic = matches!(extension, "logs" | "log" | "zip");
    let extension = if extension == "logs" {
        "json"
    } else {
        extension
    };
    let name = if diagnostic {
        format!("strigis-diagnostics-{}.{extension}", crate::catalog::id())
    } else if extension == "strigis" {
        format!("strigis-{}.strigis", crate::catalog::id())
    } else {
        format!("strigis-reading.{extension}")
    };
    #[cfg(windows)]
    let mut output = {
        let _ = app;
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(name)
            .add_filter(extension, &[extension])
            .save_file()
        else {
            return Ok(false);
        };
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(extension))
        {
            return Err("format");
        }
        if diagnostic || extension == "strigis" {
            File::create_new(path).map_err(|_| "access")?
        } else {
            File::create(path).map_err(|_| "access")?
        }
    };
    #[cfg(target_os = "android")]
    let Some(mut output) = create_document(app, &name, extension)? else {
        return Ok(false);
    };
    output
        .write_all(content)
        .and_then(|_| output.flush())
        .map_err(|_| "access")?;
    Ok(true)
}

#[cfg(target_os = "android")]
pub(crate) fn create_document(
    app: &tauri::AppHandle,
    name: &str,
    extension: &str,
) -> Result<Option<File>, &'static str> {
    use std::os::fd::FromRawFd;
    use tauri::Manager;
    let fd: i32 = app
        .state::<Native>()
        .invoke(
            "create",
            serde_json::json!({"name":name,"extension":extension}),
        )
        .map_err(|_| "access")?;
    // create detaches exactly one descriptor owned by this file.
    Ok((fd >= 0).then(|| unsafe { File::from_raw_fd(fd) }))
}
