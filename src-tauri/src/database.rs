use rusqlite::{Connection, TransactionBehavior};

const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_initial.sql"),
    include_str!("../migrations/002_catalog.sql"),
    include_str!("../migrations/003_reading.sql"),
];

pub fn open(path: &std::path::Path) -> rusqlite::Result<Connection> {
    let db = Connection::open(path)?;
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
    fn repeat_keeps_data() -> rusqlite::Result<()> {
        let mut db = Connection::open_in_memory()?;
        apply(&mut db, &MIGRATIONS[..1])?;
        db.execute("INSERT INTO settings VALUES ('language', 'de')", [])?;
        migrate(&mut db)?;
        migrate(&mut db)?;
        let version: u32 = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
        assert_eq!(version, 3);
        let value: String = db.query_row("SELECT value FROM settings", [], |row| row.get(0))?;
        assert_eq!(value, "de");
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
        migrate(&mut db)?;
        db.execute(
            "INSERT INTO reading_progress VALUES ('book',NULL,'p',0.5,1)",
            [],
        )?;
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
