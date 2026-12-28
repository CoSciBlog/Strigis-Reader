//! Portable file hints for reading data. Locators, source roots and folder names
//! never leave the catalog. A listing key is not a verified content digest.
use super::{protocol::Document, records::File, *};
use std::collections::BTreeMap;

pub type Index = BTreeMap<String, Hint>;

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Preview {
    progress: Option<Value>,
    marks: Vec<Value>,
}

impl Preview {
    pub fn add(&mut self, key: &str, data: &Value) {
        match protocol::category(key) {
            "progress" => self.progress = Some(json!({"fraction":data["fraction"], "status":data["status"]})),
            "bookmarks" | "notes" | "highlights" => self.marks.push(json!({
                "id":key,"kind":data["kind"],"title":data["title"],"body":data["body"],"quote":data["quote"]
            })),
            _ => (),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Hint {
    pub name: String,
    folder: String,
    size: i64,
    pub content: Option<String>,
}

fn valid_name(name: &str) -> bool {
    !name.trim().is_empty()
        && name.len() <= 1024
        && !name.contains(['/', '\\', ':', '?', '#'])
        && !name.chars().any(char::is_control)
        && !matches!(name, "." | "..")
}

impl Hint {
    pub fn new(name: String, folder: String, size: i64, fingerprint: &str) -> Option<Self> {
        (valid_name(&name) && size > 0).then(|| Self {
            name,
            folder: hash(folder.replace('\\', "/").trim_matches('/').as_bytes()),
            size,
            content: (!fingerprint.starts_with("pending:")).then(|| fingerprint.to_owned()),
        })
    }

    pub fn key(&self) -> String {
        hash(
            format!(
                "strigis/listing/1/{}/{}/{}",
                self.folder, self.size, self.name
            )
            .as_bytes(),
        )
    }
}

impl Document {
    pub fn validate_index(&self) -> Result<()> {
        let referenced: BTreeSet<_> = self
            .records
            .values()
            .filter_map(|r| r.book.as_ref().map(|b| &b.fingerprint))
            .collect();
        for (key, hint) in &self.books {
            require(
                referenced.contains(key)
                    && valid_name(&hint.name)
                    && hint.size > 0
                    && records::digest(&hint.folder)
                    && hint.content.as_deref().is_none_or(records::digest)
                    && (hint.content.as_ref() == Some(key) || hint.key() == *key),
                "invalid",
            )?;
        }
        Ok(())
    }

    // Only disclose names for enabled, live records. Keep the first device's
    // spelling on exact matches, so renames cannot cause alternating writes.
    pub fn index_books(&mut self, local: &Local) -> usize {
        let mut updates = 0;
        // Existing hints remain with tombstones so a listing-only peer can
        // still receive deletion of the last mark. Never add one for a deletion.
        for (key, row) in &self.records {
            let Some(book) = &row.book else { continue };
            if row.data.is_null() {
                continue;
            }
            let fp = &book.fingerprint;
            if !local.enabled.contains(protocol::category(key)) {
                continue;
            }
            let Some(file) = local.files.get(fp) else {
                continue;
            };
            let Some(hint) = &file.hint else { continue };
            if file.manual || file.identity.format != book.format {
                continue;
            }
            if let Some(old) = self.books.get_mut(fp) {
                if old.content.is_none() && hint.content.is_some() {
                    old.content.clone_from(&hint.content);
                    updates += 1;
                }
            } else {
                self.books.insert(fp.clone(), hint.clone());
                updates += 1;
            }
        }
        updates
    }
}

/// Return only unambiguous addresses. Never match different known contents
/// by name. A first download may verify a formerly provisional address.
pub fn bind(files: &mut BTreeMap<String, File>, index: &Index, ambiguous: &mut BTreeSet<String>) {
    let mut listings = BTreeMap::new();
    let mut contents = BTreeMap::new();
    for (fp, hint) in index {
        listings
            .entry(hint.key())
            .and_modify(|v| *v = None)
            .or_insert(Some(fp));
        if let Some(content) = &hint.content {
            contents
                .entry(content)
                .and_modify(|v| *v = None)
                .or_insert(Some(fp));
        }
    }
    let mut counts = BTreeMap::new();
    for f in files.values() {
        if let Some(h) = &f.hint {
            *counts.entry(h.key()).or_insert(0) += 1;
        }
    }
    files.retain(|_, f| {
        if f.manual {
            return true;
        }
        if let Some(Some(fp)) = contents.get(&f.stored) {
            f.identity.fingerprint = (*fp).clone();
            return true;
        }
        // Listings without a known size are offered for manual linking only.
        let Some(h) = &f.hint else {
            return !f.stored.starts_with("pending:");
        };
        let path = h.key();
        if h.content.is_some() {
            if counts[&path] == 1 && index.get(&path).is_some_and(|r| r.content.is_none()) {
                f.identity.fingerprint = path;
            }
        } else if counts[&path] != 1 || listings.get(&path) == Some(&None) {
            // Count an ambiguous listing separately from an ambiguous digest.
            // A user can still explicitly choose one of the catalog entries.
            ambiguous.insert(format!("listing:{path}"));
            return false;
        } else if let Some(Some(fp)) = listings.get(&path) {
            f.identity.fingerprint = (*fp).clone();
        } else {
            f.identity.fingerprint = path;
        }
        true
    });
}
