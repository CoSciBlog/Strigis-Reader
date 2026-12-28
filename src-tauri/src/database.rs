use rusqlite::{Connection, TransactionBehavior};

pub const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_initial.sql"),
    include_str!("../migrations/002_catalog.sql"),
    include_str!("../migrations/003_reading.sql"),
    include_str!("../migrations/004_activity.sql"),
    include_str!("../migrations/005_cloud.sql"),
    include_str!("../migrations/006_recovery.sql"),
    include_str!("../migrations/007_cover_usage.sql"),
    include_str!("../migrations/008_network_folders.sql"),
    include_str!("../migrations/009_network_cache.sql"),
    include_str!("../migrations/010_library_folders.sql"),
    include_str!("../migrations/011_connections.sql"),
    include_str!("../migrations/012_startup_refresh.sql"),
    include_str!("../migrations/013_app_sync.sql"),
    include_str!("../migrations/014_cache_limits.sql"),
    include_str!("../migrations/015_library_catalogs.sql"),
    include_str!("../migrations/016_offline.sql"),
    include_str!("../migrations/017_folder_view.sql"),
];

pub fn open(path: &std::path::Path) -> rusqlite::Result<Connection> {
    let mut db = Connection::open(path)?;
    crate::diagnostics::performance::attach(&mut db);
    db.busy_timeout(std::time::Duration::from_secs(5))?;
    db.pragma_update(None, "foreign_keys", true)?;
    Ok(db)
}

pub fn migrate(db: &mut Connection) -> rusqlite::Result<()> {
    apply(db, MIGRATIONS)
}

fn apply(db: &mut Connection, migrations: &[&str]) -> rusqlite::Result<()> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: u32 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let version = version as usize;
    if version > migrations.len() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    for (index, sql) in migrations.iter().enumerate().skip(version) {
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (index + 1) as u32)?;
    }
    tx.commit()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_sync_upgrade_preserves_bindings_and_pauses_sharing() -> rusqlite::Result<()> {
        let mut db = Connection::open_in_memory()?;
        db.pragma_update(None, "foreign_keys", true)?;
        apply(&mut db, &MIGRATIONS[..12])?;
        db.execute_batch(
            r#"INSERT INTO libraries(id,name) VALUES('a','Shelf');
        INSERT INTO cloud_profiles(id,library,target,config,sealed,state)
          VALUES('p','a','dest','{"enabled":true,"interval":60}','opaque','{"generation":7}');
        INSERT INTO cloud_events VALUES('p',1,'ok',200,0,0);
        INSERT INTO cloud_queue VALUES('p','key','value');"#,
        )?;
        migrate(&mut db)?;
        assert!(db.query_row(
            "SELECT sealed='opaque' AND json_extract(state,'$.generation')=7
            AND json_extract(config,'$.enabled')=0 AND json_extract(config,'$.interval')=0
            AND EXISTS(SELECT 1 FROM cloud_events) AND EXISTS(SELECT 1 FROM cloud_queue)
            FROM cloud_profiles",
            [],
            |r| r.get::<_, bool>(0)
        )?);
        db.execute("DELETE FROM cloud_profiles", [])?;
        assert_eq!(
            db.query_row(
                "SELECT (SELECT count(*) FROM cloud_events)+(SELECT count(*) FROM cloud_queue)",
                [],
                |r| r.get::<_, u32>(0)
            )?,
            0
        );
        Ok(())
    }

    #[test]
    fn startup_refresh_upgrade_preserves_opt_out() -> rusqlite::Result<()> {
        let mut db = Connection::open_in_memory()?;
        apply(&mut db, &MIGRATIONS[..11])?;
        db.execute("INSERT INTO libraries(id,name) VALUES('l','Shelf')", [])?;
        migrate(&mut db)?;
        let enabled = |db: &Connection| {
            db.query_row("SELECT refresh_on_start FROM libraries", [], |row| {
                row.get::<_, bool>(0)
            })
        };
        assert!(enabled(&db)?);
        db.execute("UPDATE libraries SET refresh_on_start=0", [])?;
        migrate(&mut db)?;
        assert!(!enabled(&db)?);
        Ok(())
    }

    #[test]
    fn larger_cache_limits_keep_existing_policy() -> rusqlite::Result<()> {
        let mut db = Connection::open_in_memory()?;
        apply(&mut db, &MIGRATIONS[..13])?;
        db.execute(
            "UPDATE storage_policy SET covers=128,sections=5,location='local',retention=9",
            [],
        )?;
        migrate(&mut db)?;
        assert!(db.query_row("SELECT covers=128 AND sections=5 AND location='local' AND retention=9 FROM storage_policy",[],|r|r.get::<_,bool>(0))?);
        db.execute("UPDATE storage_policy SET covers=2048, sections=24", [])?;
        assert!(
            db.execute("UPDATE storage_policy SET covers=2049", [])
                .is_err()
        );
        assert!(
            db.execute("UPDATE storage_policy SET sections=25", [])
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn repeat_keeps_data() -> rusqlite::Result<()> {
        let mut db = Connection::open_in_memory()?;
        apply(&mut db, &MIGRATIONS[..1])?;
        db.execute("INSERT INTO settings VALUES ('language', 'de')", [])?;
        migrate(&mut db)?;
        migrate(&mut db)?;
        let version: u32 = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
        assert_eq!(version, 17);
        let value: String = db.query_row("SELECT value FROM settings", [], |row| row.get(0))?;
        assert_eq!(value, "de");
        Ok(())
    }

    #[test]
    fn folder_view_upgrade_preserves_flat_shelves_and_scan_options() -> rusqlite::Result<()> {
        let mut db = Connection::open_in_memory()?;
        apply(&mut db, &MIGRATIONS[..16])?;
        db.execute(
            "INSERT INTO libraries(id,name,recursive,refresh_on_start) VALUES('a','Shelf',1,0)",
            [],
        )?;
        migrate(&mut db)?;
        assert!(db.query_row(
            "SELECT folder_view=0 AND recursive=1 AND refresh_on_start=0 FROM libraries WHERE id='a'",
            [],
            |r| r.get::<_, bool>(0),
        )?);
        db.execute("UPDATE libraries SET folder_view=1", [])?;
        migrate(&mut db)?;
        assert!(db.query_row("SELECT folder_view FROM libraries", [], |r| {
            r.get::<_, bool>(0)
        })?);
        Ok(())
    }

    #[test]
    fn network_cache_upgrade_preserves_legacy_imports() -> rusqlite::Result<()> {
        let mut db = Connection::open_in_memory()?;
        apply(&mut db, &MIGRATIONS[..8])?;
        db.execute_batch(
            "INSERT INTO libraries(id,name) VALUES('l','Shelf');
            INSERT INTO books(id,library) VALUES('b','l');
            INSERT INTO editions VALUES('e','b','');
            INSERT INTO files VALUES('f','l','e','abc','TXT',32,'','','{}');
            INSERT INTO sources VALUES('s','l','network:key','Share/',1,1);
            INSERT INTO network_folders VALUES('s','webdav','sealed');
            INSERT INTO file_references VALUES('s','managed:abc','f','','book.txt',1,32,0,'old'),
                ('s','network:book.txt','f','','book.txt',1,32,0,'old')",
        )?;
        migrate(&mut db)?;
        assert_eq!(
            db.query_row("SELECT evict_finished FROM libraries", [], |r| r
                .get::<_, i64>(0))?,
            0
        );
        assert_eq!(db.query_row("SELECT count(*) FROM file_references WHERE locator IN ('managed:abc','remote:book.txt')",[],|r|r.get::<_,i64>(0))?,2);
        Ok(())
    }

    #[test]
    fn existing_local_sources_survive_network_upgrade() -> rusqlite::Result<()> {
        let mut db = Connection::open_in_memory()?;
        db.pragma_update(None, "foreign_keys", true)?;
        apply(&mut db, &MIGRATIONS[..7])?;
        db.execute_batch(
            "INSERT INTO libraries(id,name) VALUES('l','Shelf');
            INSERT INTO sources VALUES('s','l','local','Books/',1,0)",
        )?;
        migrate(&mut db)?;
        migrate(&mut db)?;
        let count = |table| {
            db.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| {
                r.get::<_, u32>(0)
            })
        };
        assert_eq!(count("sources")?, 1);
        assert_eq!(count("network_folders")?, 0);
        db.execute_batch(
            "INSERT INTO network_folders VALUES('s','webdav','sealed');
            DELETE FROM libraries WHERE id='l'",
        )?;
        assert_eq!(count("network_folders")?, 0);
        Ok(())
    }

    #[test]
    fn catalog_survives_reading_schema_upgrade() -> rusqlite::Result<()> {
        let mut db = Connection::open_in_memory()?;
        apply(&mut db, &MIGRATIONS[..2])?;
        db.execute(
            "INSERT INTO libraries(id,name) VALUES ('lib','Library')",
            [],
        )?;
        db.execute("INSERT INTO books(id,library) VALUES ('book','lib')", [])?;
        apply(&mut db, &MIGRATIONS[..3])?;
        db.execute(
            "INSERT INTO reading_progress VALUES ('book',NULL,'p',0.5,1)",
            [],
        )?;
        migrate(&mut db)?;
        assert_eq!(
            db.query_row(
                "SELECT locator,furthest,last_read FROM reading_progress",
                [],
                |row| Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, f64>(1)?,
                    row.get::<_, i64>(2)?
                ))
            )?,
            ("p".into(), 0.5, 1000)
        );
        assert!(
            db.execute("UPDATE reading_progress SET fraction=2", [])
                .is_err()
        );
        assert_eq!(
            db.query_row("SELECT count(*) FROM books", [], |row| row.get::<_, i64>(0))?,
            1
        );
        Ok(())
    }

    #[test]
    fn upgrade_counts_only_generated_covers_and_tracks_cascades() -> rusqlite::Result<()> {
        let mut db = Connection::open_in_memory()?;
        db.pragma_update(None, "foreign_keys", true)?;
        apply(&mut db, &MIGRATIONS[..6])?;
        db.execute_batch("INSERT INTO libraries(id,name) VALUES('l','Test');
        INSERT INTO books(id,library) VALUES('b','l');
        INSERT INTO covers(id,book,manual,jpeg) VALUES('a','b',0,zeroblob(20)),('m','b',1,zeroblob(45))")?;
        migrate(&mut db)?;
        let usage = || db.query_row("SELECT bytes FROM cover_usage", [], |r| r.get::<_, u32>(0));
        assert_eq!(usage()?, 20);
        db.execute("UPDATE covers SET manual=0 WHERE id='m'", [])?;
        assert_eq!(usage()?, 65);
        db.execute("DELETE FROM libraries", [])?;
        assert_eq!(usage()?, 0);
        Ok(())
    }

    #[test]
    fn failed_batch_rolls_back() -> rusqlite::Result<()> {
        let mut db = Connection::open_in_memory()?;
        assert!(apply(&mut db, &[MIGRATIONS[0], "INVALID"]).is_err());
        let version: i32 = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
        assert_eq!(version, 0);
        migrate(&mut db)
    }

    #[test]
    fn refuses_downgrade() -> rusqlite::Result<()> {
        let mut db = Connection::open_in_memory()?;
        db.pragma_update(None, "user_version", 999)?;
        assert!(migrate(&mut db).is_err());
        Ok(())
    }
}
