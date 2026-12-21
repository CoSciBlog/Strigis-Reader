mod database;

use tauri::Manager;

fn log(level: &str, event: &'static str) {
    // Deliberately omit error strings, paths, identifiers and content.
    eprintln!(
        "{}",
        serde_json::json!({"level":level, "event":event, "version":env!("CARGO_PKG_VERSION")})
    );
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default()
        .setup(|app| {
            let init = || -> Result<(), Box<dyn std::error::Error>> {
                let dir = app.path().app_data_dir()?;
                std::fs::create_dir_all(&dir)?;
                let mut db = rusqlite::Connection::open(dir.join("strigis.sqlite3"))?;
                database::migrate(&mut db)?;
                Ok(())
            };
            if init().is_err() {
                log("error", "storage.failed");
                return Err("Local storage initialization failed".into());
            }
            log("info", "storage.ready");
            Ok(())
        })
        .run(tauri::generate_context!());
    if result.is_err() {
        log("error", "startup.failed");
        std::process::exit(1);
    }
}
