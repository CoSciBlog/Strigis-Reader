use rusqlite::{Connection, TransactionBehavior};

const MIGRATIONS: &[&str] = &[include_str!("../migrations/001_initial.sql")];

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
        migrate(&mut db)?;
        db.execute("INSERT INTO settings VALUES ('language', 'de')", [])?;
        migrate(&mut db)?;
        let value: String = db.query_row("SELECT value FROM settings", [], |row| row.get(0))?;
        assert_eq!(value, "de");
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
