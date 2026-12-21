use crate::{
    catalog::{Catalog, Failure, Result},
    database,
};
use rusqlite::{Connection, params};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;
use tauri::Manager;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", deny_unknown_fields)]
pub enum Request {
    Inspect,
    Configure {
        covers: u32,
        sections: u32,
        location: String,
    },
    Clear {
        category: String,
    },
}
pub fn trim_covers(db: &Connection) -> rusqlite::Result<usize> {
    db.execute("DELETE FROM covers WHERE id IN (SELECT id FROM (SELECT id,sum(length(jpeg)) OVER (ORDER BY rowid DESC) AS bytes FROM covers WHERE manual=0) WHERE bytes>(SELECT covers*1048576 FROM storage_policy))",[])
}
fn safe(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    !meta.is_symlink()
}
pub fn ensure_private(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let meta = dir.symlink_metadata()?;
    if !safe(&meta) || !meta.is_dir() {
        return Err(Failure("access"));
    }
    Ok(())
}
fn disk_usage(dir: &Path, db: &Connection, clear: bool) -> Result<(u64, u64)> {
    if !dir.try_exists()? {
        return Ok((0, 0));
    }
    ensure_private(dir)?;
    let (mut downloads, mut temporary) = (0, 0);
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let meta = path.symlink_metadata()?;
        if !safe(&meta) || !meta.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|v| v.to_str()) else {
            continue;
        };
        if name.len() == 64 && name.bytes().all(|v| v.is_ascii_hexdigit()) {
            downloads += meta.len();
        } else if name.starts_with(".strigis-")
            && name.ends_with(".part")
            && name.len() == 30
            && name.as_bytes()[9..25].iter().all(u8::is_ascii_alphanumeric)
        {
            let referenced:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM file_references WHERE locator=?1 COLLATE NOCASE UNION ALL SELECT 1 FROM sources WHERE locator=?1 COLLATE NOCASE)",[path.to_string_lossy()],|r|r.get(0))?;
            if !referenced {
                if clear {
                    std::fs::remove_file(path)?;
                } else {
                    temporary += meta.len();
                }
            }
        }
    }
    Ok((downloads, temporary))
}
fn manage(c: &Catalog, db: &mut Connection, request: Request) -> Result<Value> {
    use Request::*;
    let _guard = c.writer.try_lock().map_err(|_| Failure("busy"))?;
    let alternate = c.downloads(true) != c.downloads(false);
    let mut clear = false;
    match request {
        Inspect => (),
        Configure {
            covers,
            sections,
            location,
        } => {
            if !(1..=256).contains(&covers)
                || !(1..=6).contains(&sections)
                || !(location == "data" || alternate && location == "local")
            {
                return Err(Failure("invalid"));
            }
            let tx = db.transaction()?;
            tx.execute(
                "UPDATE storage_policy SET covers=?,sections=?,location=?",
                params![covers, sections, location],
            )?;
            trim_covers(&tx)?;
            tx.commit()?;
        }
        Clear { category } => match category.as_str() {
            "covers" => {
                db.execute("DELETE FROM covers WHERE manual=0", [])?;
            }
            "logs" => {
                db.execute("DELETE FROM cloud_events", [])?;
            }
            "temporary" => clear = true,
            _ => return Err(Failure("invalid")),
        },
    }
    let (mut downloads, mut temporary) = disk_usage(&c.downloads(false), db, clear)?;
    if alternate {
        let (d, t) = disk_usage(&c.downloads(true), db, clear)?;
        downloads += d;
        temporary += t;
    }
    let database = ["", "-wal", "-shm"]
        .iter()
        .map(|suffix| {
            let mut path = c.path.as_os_str().to_os_string();
            path.push(suffix);
            std::fs::metadata(path).map(|m| m.len()).unwrap_or_default()
        })
        .sum::<u64>();
    let bytes = |sql: &str| {
        db.query_row(sql, [], |r| r.get::<_, Option<i64>>(0))
            .map(|n| n.unwrap_or_default())
    };
    let (covers, sections, location): (u32, u32, String) = db.query_row(
        "SELECT covers,sections,location FROM storage_policy",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    Ok(
        json!({"database":database,"downloads":downloads,"temporary":temporary,
        "covers":bytes("SELECT sum(length(jpeg)) FROM covers WHERE manual=0")?,
        "backups":bytes("SELECT sum(length(payload)) FROM local_backups")?,
        "logs":bytes("SELECT sum(length(CAST(json_array(profile,stamp,result,http,retries) AS BLOB))) FROM cloud_events")?,
        "policy":{"covers":covers,"sections":sections,"location":location},"alternate":alternate}),
    )
}

#[tauri::command]
pub async fn storage_info(
    app: tauri::AppHandle,
    request: Request,
) -> std::result::Result<Value, &'static str> {
    tauri::async_runtime::spawn_blocking(move || {
        let client = app.state::<crate::sync::opds::Client>();
        let _lock = client.guard.try_lock().map_err(|_| "busy")?;
        let cat = app.state::<Catalog>();
        let mut db = database::open(&cat.path).map_err(|_| "database")?;
        manage(&cat, &mut db, request).map_err(|e| e.0)
    })
    .await
    .map_err(|_| "database")?
}

#[tauri::command]
pub fn project_link(app: tauri::AppHandle, page: String) -> std::result::Result<(), &'static str> {
    let repo: Value =
        serde_json::from_str(include_str!("../../package.json")).map_err(|_| "invalid")?;
    let base = repo["repository"].as_str().ok_or("invalid")?;
    if base != "https://github.com/CoSciBlog/Strigis-Reader" {
        return Err("invalid");
    }
    let url = format!(
        "{}{}",
        base,
        match page.as_str() {
            "repo" => "",
            "docs" => "/tree/HEAD/docs",
            "issues" => "/issues",
            _ => return Err("invalid"),
        }
    );
    #[cfg(windows)]
    {
        let _ = app;
        use windows::{
            Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
            core::{HSTRING, w},
        };
        // Only the three fixed project URLs above can reach the operating system.
        let result = unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                &HSTRING::from(url),
                None,
                None,
                SW_SHOWNORMAL,
            )
        };
        if (result.0 as isize) <= 32 {
            return Err("access");
        }
    }
    #[cfg(target_os = "android")]
    app.state::<crate::storage::Native>()
        .invoke::<bool>("projectLink", json!({"url":url}))
        .map_err(|_| "access")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn purge_preserves_originals_manual_art_and_downloads() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let c = Catalog::new(temp.path().join("test.db"));
        let mut db = database::open(&c.path)?;
        database::migrate(&mut db)?;
        db.execute_batch("INSERT INTO libraries(id,name) VALUES('l','Shelf'); INSERT INTO books(id,library) VALUES('b','l');
        INSERT INTO covers(id,book,manual,jpeg) VALUES('a','b',0,x'01'),('b','b',1,x'02');")?;
        let dir = c.downloads(false);
        ensure_private(&dir)?;
        let original = dir.join(".strigis-1234567890123456.part");
        let stale = dir.join(".strigis-aaaaaaaaaaaaaaaa.part");
        let book = dir.join("a".repeat(64));
        for file in [&original, &book, &stale] {
            std::fs::write(file, b"keep")?
        }
        db.execute(
            "INSERT INTO sources VALUES('s','l',?,'',0,0)",
            [original.to_string_lossy()],
        )?;
        for name in ["covers", "temporary", "logs"] {
            manage(
                &c,
                &mut db,
                Request::Clear {
                    category: name.into(),
                },
            )?;
        }
        assert!(original.exists() && book.exists() && !stale.exists());
        assert_eq!(
            db.query_row("SELECT sum(manual)*10+count(*) FROM covers", [], |r| r
                .get::<_, i64>(0))?,
            11
        );
        assert!(
            manage(
                &c,
                &mut db,
                Request::Clear {
                    category: "downloads".into()
                }
            )
            .is_err()
        );
        Ok(())
    }
}
