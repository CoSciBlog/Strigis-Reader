use serde_json::{Value, json};
use std::path::Path;
use tauri::State;

pub struct Diagnostics(pub Value);

impl Diagnostics {
    pub fn new(schema: u32, dir: &Path, file: &Path, identifier: &str) -> Self {
        // Expose only the known app identifier and the filename, never a user profile.
        let folder = if dir.ends_with(identifier) {
            Path::new("$DATA").join(identifier)
        } else {
            Path::new("$APPDATA").to_path_buf()
        };
        let database = folder.join(file.file_name().unwrap_or_default());
        Self(json!({
            "commit": option_env!("STRIGIS_COMMIT"),
            "architecture": std::env::consts::ARCH,
            "platform": std::env::consts::OS,
            "runtime": format!("Tauri {} · SQLite {}",tauri::VERSION,rusqlite::version()),
            "schema": schema,
            "dataPath": folder,
            "database": database,
            "logLevel": "info",
        }))
    }
}

#[tauri::command]
pub fn diagnostics(state: State<'_, Diagnostics>) -> Value {
    state.0.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn report_only_contains_build_and_schema_data() {
        let dir = Path::new("private-user/io.test");
        let report = Diagnostics::new(42, dir, &dir.join("test.db"), "io.test").0;
        assert_eq!(report["schema"], 42);
        assert_eq!(report["platform"], std::env::consts::OS);
        assert_eq!(report["architecture"], std::env::consts::ARCH);
        assert!(
            report["runtime"]
                .as_str()
                .unwrap()
                .contains(rusqlite::version())
        );
        assert!(!report.to_string().contains("private-user"));
        assert!(report["database"].as_str().unwrap().ends_with("test.db"));
        assert!(report["dataPath"].as_str().unwrap().ends_with("io.test"));
    }
}
