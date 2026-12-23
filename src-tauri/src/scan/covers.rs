//! Manual rescans rebuild generated artwork without changing book metadata,
//! file identities, reading positions or user-selected covers.
use super::Scan;
use crate::{
    catalog::{self, Failure, Result},
    formats::{Embedded, MetadataProvider},
    log, reader,
};
use rusqlite::params;

struct Candidate {
    book: String,
    file: String,
    fingerprint: String,
    size: u64,
    name: String,
}

impl Scan<'_> {
    pub(super) fn reload_local_covers(&mut self, last_file: i64) -> Result<()> {
        // Include offline copies and downloads, even if the original source
        // has disappeared. Prefer the selected edition when several have art.
        let files = self
            .db
            .prepare(
                "SELECT e.book,f.id,f.fingerprint,f.size,min(r.name)
             FROM files f JOIN editions e ON e.id=f.edition JOIN books b ON b.id=e.book
             JOIN file_references r ON r.file=f.id
             WHERE f.library=? AND f.rowid<=? AND f.size>0
             AND f.format IN ('EPUB','CBZ','FB2','MOBI','AZW3')
             AND r.missing=0 AND r.locator NOT LIKE 'remote:%' AND r.locator NOT LIKE 'network:%'
             AND NOT EXISTS(SELECT 1 FROM covers WHERE book=b.id AND manual=1)
             GROUP BY f.id ORDER BY e.book, f.id=b.preferred DESC, f.rowid",
            )?
            .query_map(params![self.lib, last_file], |r| {
                Ok(Candidate {
                    book: r.get(0)?,
                    file: r.get(1)?,
                    fingerprint: r.get(2)?,
                    size: r.get::<_, i64>(3)? as u64,
                    name: r.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut completed = None;
        for file in files {
            self.check()?;
            if completed.as_ref() == Some(&file.book) {
                continue;
            }
            let result = self.reload_local_cover(&file);
            if matches!(result, Ok(true)) {
                completed = Some(file.book);
            }
            self.cover_result(result)?;
            self.publish();
        }
        Ok(())
    }

    fn reload_local_cover(&mut self, file: &Candidate) -> Result<bool> {
        let mut input = reader::snapshot(
            self.state,
            self.storage,
            self.db,
            &file.file,
            file.fingerprint.split(':').next().unwrap_or_default(),
            file.size,
            &|| self.check().is_err(),
        )
        .map_err(Failure)?;
        let Some(bytes) = Embedded
            .inspect(&mut input, &file.name)
            .map_err(Failure)?
            .cover
        else {
            return Ok(false);
        };
        self.check()?;
        let tx = self.db.transaction()?;
        catalog::artwork(&tx, &file.book, &bytes, false)?;
        tx.commit()?;
        Ok(true)
    }

    pub(super) fn cover_result(&mut self, result: Result<bool>) -> Result<()> {
        match result {
            Ok(true) => self.report.reloaded += 1,
            Ok(false) => {}
            Err(error @ Failure("database" | "cancelled")) => return Err(error),
            Err(_) => {
                self.report.artwork += 1;
                log("warn", "cover.failed");
            }
        }
        Ok(())
    }
}
