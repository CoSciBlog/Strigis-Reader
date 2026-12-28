use super::*;
use std::collections::{BTreeMap, BTreeSet};

pub type Records = BTreeMap<String, Record>;
#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    pub fingerprint: String,
    pub format: String,
    pub work: String,
    pub identifier: String,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub device: String,
    pub rev: u64,
    pub modified: i64,
    pub book: Option<Identity>,
    pub data: Value,
}
impl Record {
    pub fn digest(&self) -> String {
        let mut v = self.data.clone();
        v.sort_all_objects();
        hash(v.to_string().as_bytes())
    }
    fn version(&self) -> Base {
        Base {
            rev: self.rev,
            digest: self.digest(),
            deleted: self.data.is_null(),
            book: self.book.clone(),
        }
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub version: u32,
    pub profile: String,
    pub generation: u64,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "unique_records"
    )]
    pub books: book_index::Index,
    #[serde(deserialize_with = "unique_records")]
    pub records: Records,
}
fn unique_records<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    input: D,
) -> std::result::Result<BTreeMap<String, T>, D::Error> {
    use serde::de::{Error, MapAccess, Visitor};
    struct Unique<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Unique<T> {
        type Value = BTreeMap<String, T>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("distinct record keys")
        }
        fn visit_map<M: MapAccess<'de>>(
            self,
            mut map: M,
        ) -> std::result::Result<Self::Value, M::Error> {
            let mut rows = BTreeMap::new();
            while let Some((key, value)) = map.next_entry::<String, T>()? {
                if rows.len() >= 50000 || rows.insert(key, value).is_some() {
                    return Err(M::Error::custom("invalid record set"));
                }
            }
            Ok(rows)
        }
    }
    input.deserialize_map(Unique(std::marker::PhantomData))
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Base {
    pub rev: u64,
    pub digest: String,
    pub deleted: bool,
    pub book: Option<Identity>,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Conflict {
    pub key: String,
    pub fingerprint: Option<String>,
    pub local: String,
    pub remote: String,
    pub revision: u64,
    pub here: i64,
    pub there: i64,
    pub merge: bool,
    pub preferred: String,
    pub local_deleted: bool,
    pub remote_deleted: bool,
    pub choice: String,
    pub local_summary: Value,
    pub remote_summary: Value,
}
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct State {
    pub generation: u64,
    pub books: book_index::Index,
    pub previews: BTreeMap<String, book_index::Preview>,
    pub expected: BTreeMap<String, String>,
    pub base: BTreeMap<String, Base>,
    pub deferred: BTreeMap<String, Base>,
    pub links: BTreeMap<String, String>,
    pub conflicts: Vec<Conflict>,
    pub missing: BTreeMap<String, Identity>,
}
pub fn category(key: &str) -> &str {
    key.split_once(':').map_or(key, |v| v.0)
}
fn summary(data: &Value) -> Value {
    if data.is_null() {
        return Value::Null;
    }
    if data.is_number() {
        return data.clone();
    }
    let mut result = json!({});
    for field in [
        "status", "fraction", "furthest", "mode", "started", "ended", "active", "kind", "color",
        "language", "theme", "fontSize",
    ] {
        if let Some(v) = data
            .get(field)
            .filter(|v| v.is_number() || v.as_str().is_some_and(|s| s.len() <= 25))
        {
            result[field] = v.clone()
        }
    }
    result
}
fn preference(a: &Record, b: &Record) -> bool {
    a.data["lastRead"].as_i64().unwrap_or(a.modified)
        >= b.data["lastRead"].as_i64().unwrap_or(b.modified)
}
fn combine(key: &str, a: &Record, b: &Record) -> Option<Value> {
    if a.data.is_null() || b.data.is_null() {
        return None;
    }
    match category(key) {
        "progress" => {
            let mut merged = if preference(a, b) {
                a.data.clone()
            } else {
                b.data.clone()
            };
            for r in [a, b] {
                if r.data["furthest"].as_f64() > merged["furthest"].as_f64() {
                    for k in ["furthest", "best", "bestFile"] {
                        merged[k] = r.data[k].clone()
                    }
                }
            }
            Some(merged)
        }
        "collections" => {
            let mut names = BTreeSet::new();
            for name in a.data.as_array()?.iter().chain(b.data.as_array()?) {
                names.insert(name.as_str()?);
            }
            Some(json!(names))
        }
        "bookmarks" | "notes" | "highlights"
            if a.data["anchor"] == b.data["anchor"]
                && a.data["quote"] == b.data["quote"]
                && a.data["title"] == b.data["title"]
                && a.data["color"] == b.data["color"] =>
        {
            let mut merged = a.data.clone();
            let text = format!(
                "{}\n\n{}",
                a.data["body"].as_str()?,
                b.data["body"].as_str()?
            );
            if text.len() > 12000 {
                return None;
            }
            merged["body"] = json!(text);
            Some(merged)
        }
        _ => None,
    }
}
pub struct Plan {
    pub uploads: usize,
    pub downloads: Records,
    pub state: State,
}
pub fn reconcile(doc: &mut Document, local: &records::Local, state: &State) -> Result<Plan> {
    require(
        doc.generation >= state.generation && doc.generation < i64::MAX as u64,
        "rollback",
    )?;
    let mut result = Plan {
        uploads: 0,
        downloads: Records::new(),
        state: State {
            generation: doc.generation,
            base: state.base.clone(),
            deferred: state.deferred.clone(),
            links: state.links.clone(),
            conflicts: state
                .conflicts
                .iter()
                .filter(|v| !local.enabled.contains(category(&v.key)))
                .cloned()
                .collect(),
            ..State::default()
        },
    };
    let keys: BTreeSet<_> = local
        .rows
        .keys()
        .chain(doc.records.keys())
        .chain(state.base.keys())
        .cloned()
        .collect();
    for key in keys {
        check_cancel()?;
        // Library-specific names cannot be projected onto unrelated libraries.
        // App-wide memberships create collections only beside the matched books.
        if (local.app_wide && key == "collections:global")
            || !local.enabled.contains(category(&key))
        {
            continue;
        }
        let base = state.base.get(&key);
        let remote = doc.records.get(&key);
        if let Some(old) = base {
            let rec = remote.ok_or("rollback")?;
            require(
                old.book.as_ref().map(|b| (&b.fingerprint, &b.format))
                    == rec.book.as_ref().map(|b| (&b.fingerprint, &b.format)),
                "edition",
            )?;
            require(
                rec.rev > old.rev || (rec.rev == old.rev && rec.digest() == old.digest),
                "rollback",
            )?;
        }
        let here = local.rows.get(&key);
        if let Some(r) = remote {
            records::validate(&key, r)?;
            if let Some(b) = &r.book {
                if !local.matches(b) {
                    if !r.data.is_null() && !local.ambiguous.contains(&b.fingerprint) {
                        result
                            .state
                            .missing
                            .insert(b.fingerprint.clone(), b.clone());
                        result
                            .state
                            .previews
                            .entry(b.fingerprint.clone())
                            .or_default()
                            .add(&key, &r.data);
                    }
                    continue;
                }
                if let Some(h) = here {
                    require(
                        h.book.as_ref().map(|b| &b.fingerprint) == Some(&b.fingerprint),
                        "edition",
                    )?;
                }
            }
        }
        let mut proposed = here.cloned();
        let same = here.map(|r| &r.data) == remote.map(|r| &r.data)
            || (here.is_none() && remote.is_some_and(|r| r.data.is_null()));
        if !same {
            let mine = here.is_some_and(|r| base.is_none_or(|old| old.digest != r.digest()));
            let theirs = remote.is_some_and(|r| base.is_none_or(|old| old.rev != r.rev));
            let mut publish = mine;
            if mine && theirs {
                let left = here.unwrap();
                let right = remote.unwrap();
                let merge = combine(&key, left, right);
                let preferred = if category(&key) == "progress" && !preference(left, right) {
                    "remote"
                } else {
                    "local"
                };
                let conflict = Conflict {
                    key: key.clone(),
                    fingerprint: left.book.as_ref().map(|b| b.fingerprint.clone()),
                    local: left.digest(),
                    remote: right.digest(),
                    revision: right.rev,
                    here: left.modified,
                    there: right.modified,
                    local_deleted: left.data.is_null(),
                    remote_deleted: right.data.is_null(),
                    merge: merge.is_some(),
                    preferred: preferred.into(),
                    local_summary: summary(&left.data),
                    remote_summary: summary(&right.data),
                    choice: String::new(),
                };
                let choice = state
                    .conflicts
                    .iter()
                    .find(|c| {
                        c.key == key
                            && c.local == conflict.local
                            && c.remote == conflict.remote
                            && c.revision == conflict.revision
                    })
                    .map(|c| c.choice.as_str());
                match choice {
                    Some("local") => (),
                    Some("remote") => publish = false,
                    Some("merge") if merge.is_some() => {
                        let row = proposed.as_mut().unwrap();
                        row.data = merge.unwrap();
                        row.modified = now();
                        result.downloads.insert(key.clone(), row.clone());
                    }
                    _ => {
                        result.state.conflicts.push(conflict);
                        continue;
                    }
                }
            }
            if publish {
                let mut row = proposed.ok_or("invalid")?;
                row.rev = remote.map_or(1, |r| r.rev + 1);
                row.device = local.device.clone();
                records::validate(&key, &row)?;
                doc.records.insert(key.clone(), row);
                result.uploads += 1;
            } else if let Some(row) = remote {
                result.downloads.insert(key.clone(), row.clone());
            }
        }
        if let Some(r) = doc.records.get(&key) {
            result.state.base.insert(key, r.version());
        }
    }
    // A work has a single reader position and a single value for each work-level field.
    // Never collapse two independent live editions into the same local slot.
    let mut slots = BTreeSet::new();
    for (key, row) in local
        .rows
        .iter()
        .filter(|(k, _)| !result.downloads.contains_key(*k))
        .chain(&result.downloads)
    {
        if !row.data.is_null()
            && matches!(
                category(key),
                "progress" | "profiles" | "metadata" | "collections" | "favorites"
            )
            && let Some(file) = row
                .book
                .as_ref()
                .and_then(|b| local.files.get(&b.fingerprint))
        {
            require(slots.insert((category(key), &file.book)), "edition")?;
        }
    }
    result.uploads += doc.index_books(local);
    doc.validate_index()?;
    for (fp, file) in &local.files {
        if !file.manual
            && file.hint.as_ref().is_some_and(|h| h.content.is_none())
            && let Some(content) = doc.books.get(fp).and_then(|h| h.content.as_ref())
        {
            result
                .state
                .expected
                .insert(file.id.clone(), content.clone());
        }
    }
    result.state.books.clone_from(&doc.books);
    if result.uploads > 0 {
        doc.generation += 1;
        result.state.generation = doc.generation
    }
    Ok(result)
}
