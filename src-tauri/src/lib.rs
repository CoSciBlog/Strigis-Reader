mod activity;
mod catalog;
mod database;
mod device;
mod diagnostics;
mod formats;
mod maintenance;
mod network;
mod reader;
mod scan;
mod statistics_image;
mod storage;
mod sync;
mod updates;

use tauri::Manager;

fn log(level: &str, event: &'static str) {
    diagnostics::journal::capture(level, event);
    // Deliberately omit error strings, paths, identifiers and content.
    eprintln!(
        "{}",
        serde_json::json!({"level":level, "event":event, "version":env!("CARGO_PKG_VERSION")})
    );
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    diagnostics::performance::start();
    diagnostics::journal::hook();
    let builder = tauri::Builder::default()
        .manage(updates::Transfer::default())
        .manage(sync::opds::Client::default())
        .manage(sync::backup::Preview::default())
        .manage(reader::Reader::default());
    #[cfg(windows)]
    let builder = builder
        .on_window_event(reader::finish_before_close)
        .manage(storage::Native)
        .manage(device::Desktop::default());
    #[cfg(target_os = "android")]
    let builder = builder.plugin(
        tauri::plugin::Builder::<tauri::Wry>::new("storage")
            .setup(|app, api| {
                let handle = api.register_android_plugin(
                    "io.github.cosciblog.strigisreader",
                    "StoragePlugin",
                )?;
                app.manage(storage::Native(handle));
                Ok(())
            })
            .build(),
    );
    #[cfg(target_os = "android")]
    let builder = builder.plugin(
        tauri::plugin::Builder::<tauri::Wry>::new("reading")
            .setup(|app, api| {
                app.manage(device::Android(api.register_android_plugin(
                    "io.github.cosciblog.strigisreader",
                    "ReadingPlugin",
                )?));
                Ok(())
            })
            .build(),
    );
    let result = builder
        .invoke_handler(tauri::generate_handler![
            diagnostics::diagnostics,
            diagnostics::developer,
            activity::activity,
            sync::cloud,
            sync::opds::opds,
            sync::backup::backup,
            maintenance::storage_info,
            maintenance::project_link,
            updates::updates,
            storage::export_reading,
            statistics_image::export_statistics_image,
            device::reader_device,
            device::reader_event,
            device::reader_voices,
            device::reader_speak,
            device::reader_silence,
            catalog::library,
            reader::open_reader,
            reader::reader_part,
            reader::reader_image_sizes,
            reader::reader_save,
            reader::shutdown_complete,
            reader::close_reader
        ])
        .setup(|app| {
            let init = || -> Result<(), Box<dyn std::error::Error>> {
                let dir = app.path().app_data_dir()?;
                std::fs::create_dir_all(&dir)?;
                diagnostics::journal::initialize(&dir);
                let file = dir.join("strigis.sqlite3");
                let mut db = database::open(&file)?;
                db.pragma_update(None, "journal_mode", "WAL")?;
                database::migrate(&mut db)
                    .inspect_err(|_| log("error", "database.migration_failed"))?;
                activity::recover(&db)?;
                let mut catalog = catalog::Catalog::new(file.clone());
                catalog.local = app.path().app_local_data_dir()?;
                app.manage(catalog);
                let schema = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
                app.manage(diagnostics::Diagnostics::new(
                    schema,
                    &dir,
                    &file,
                    &app.config().identifier,
                ));
                Ok(())
            };
            if init().is_err() {
                log("error", "storage.failed");
                return Err("Local storage initialization failed".into());
            }
            log("info", "storage.ready");
            #[cfg(windows)]
            diagnostics::journal::capture("debug", "windows.ready");
            #[cfg(target_os = "android")]
            diagnostics::journal::capture("debug", "android.ready");
            diagnostics::journal::capture("info", "application.ready");
            Ok(())
        })
        .run(tauri::generate_context!());
    if result.is_err() {
        log("error", "startup.failed");
        std::process::exit(1);
    }
}

#[cfg(all(test, windows))]
mod library_tests;
