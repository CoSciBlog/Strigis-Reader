use super::*;
use crate::sync::protocol::{Records, category};
use rusqlite::OptionalExtension;

const GROUPS: [&str; 12] = [
    "settings",
    "appearance",
    "profiles",
    "libraries",
    "metadata",
    "favorites",
    "progress",
    "bookmarks",
    "annotations",
    "sessions",
    "statistics",
    "sync",
];
fn fields(groups: &BTreeSet<String>) -> Result<BTreeSet<String>> {
    require(
        !groups.is_empty() && groups.iter().all(|c| GROUPS.contains(&c.as_str())),
        "config",
    )?;
    let mut keys = BTreeSet::new();
    for group in groups {
        match group.as_str() {
            "annotations" => keys.extend(["notes".into(), "highlights".into()]),
            "sessions" => keys.extend(["sessions".into(), "history".into()]),
            "statistics" => keys.extend(["statistics".into(), "goals".into()]),
            "favorites" => keys.extend(["collections".into(), "favorites".into()]),
            "sync" | "libraries" => (),
            _ => {
                keys.insert(group.clone());
            }
        }
    }
    Ok(keys)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Archive {
    kind: String,
    version: u32,
    stamp: i64,
    categories: BTreeSet<String>,
    common: Records,
    shelves: Vec<Shelf>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    accounts: Vec<AppAccount>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AppAccount {
    config: Profile,
    #[serde(skip_serializing_if = "Option::is_none")]
    login: Option<Secret>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition {
    recursive: bool,
    copy: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Shelf {
    id: String,
    name: String,
    definition: Option<Definition>,
    rows: Records,
    config: Option<Profile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    login: Option<Secret>,
}
fn global(k: &str) -> bool {
    k.ends_with(":global") && category(k) != "collections"
}
fn profile(library: &str, fields: &BTreeSet<String>) -> Profile {
    Profile {
        library: library.into(),
        categories: fields.clone(),
        ..Default::default()
    }
}
fn collect(
    db: &Connection,
    library: &str,
    fields: &BTreeSet<String>,
    portable: &Value,
) -> Result<Local> {
    Local::read(db, &profile(library, fields), &State::default(), portable)
}
fn account_snapshot(
    db: &Connection,
    key: &str,
    credentials: bool,
    vault: &impl Fn(bool, &str) -> Result<String>,
) -> Result<AppAccount> {
    let (mut config, _, blob) = load(db, key)?;
    let login = if credentials && !blob.is_empty() {
        let secret: Secret = parse(&vault(false, &blob)?)?;
        require(secret.binding == config.binding()?, "vault")?;
        Some(secret)
    } else {
        None
    };
    config.enabled = false;
    Ok(AppAccount { config, login })
}

pub(super) fn snapshot(
    db: &Connection,
    categories: BTreeSet<String>,
    portable: &Value,
    credentials: bool,
    vault: &impl Fn(bool, &str) -> Result<String>,
) -> Result<Archive> {
    let enabled = fields(&categories)?;
    let mut common = collect(db, "", &enabled, portable)?.rows;
    common.retain(|k, _| global(k));
    for name in ["settings", "appearance", "profiles"] {
        require(
            !enabled.contains(name) || common.contains_key(&format!("{name}:global")),
            "invalid",
        )?;
    }
    let mut shelves = Vec::new();
    let mut stmt=db.prepare("SELECT l.id,l.name,l.recursive,l.copy,c.id FROM libraries l LEFT JOIN cloud_profiles c ON c.library=l.id ORDER BY l.id").db()?;
    let mut cursor = stmt.query([]).db()?;
    while let Some(row) = cursor.next().db()? {
        let id: String = row.get(0).db()?;
        let mut rows = collect(db, &id, &enabled, portable)?.rows;
        rows.retain(|k, _| !global(k));
        let definition = if categories.contains("libraries") {
            Some(Definition {
                recursive: row.get(2).db()?,
                copy: row.get(3).db()?,
            })
        } else {
            None
        };
        let (mut config, mut login) = (None, None);
        if categories.contains("sync")
            && let Some(key) = row.get::<_, Option<String>>(4).db()?
        {
            let account = account_snapshot(db, &key, credentials, vault)?;
            login = account.login;
            let p = account.config;
            config = Some(p);
        }
        if definition.is_some() || config.is_some() || !rows.is_empty() {
            shelves.push(Shelf {
                id,
                name: row.get(1).db()?,
                definition,
                rows,
                config,
                login,
            });
        }
    }
    let mut accounts = Vec::new();
    if categories.contains("sync") {
        let mut query = db
            .prepare("SELECT id FROM cloud_profiles WHERE library IS NULL")
            .db()?;
        for key in query.query_map([], |r| r.get::<_, String>(0)).db()? {
            accounts.push(account_snapshot(db, &key.db()?, credentials, vault)?);
        }
    }
    Ok(Archive {
        accounts,
        kind: "strigis-backup".into(),
        version: 1,
        stamp: now(),
        categories,
        common,
        shelves,
    })
}
impl Archive {
    pub(super) fn check(&self, encrypted: bool) -> Result<()> {
        require(
            self.version == 1 && self.kind == "strigis-backup",
            "version",
        )?;
        let enabled = fields(&self.categories)?;
        let mut seen = BTreeSet::new();
        let mut count = 0;
        let mut check_rows = |rows: &Records, common: bool| -> Result<()> {
            count += rows.len();
            require(count <= 50000, "limit")?;
            for (k, v) in rows {
                require(
                    enabled.contains(category(k)) && global(k) == common && !v.data.is_null(),
                    "invalid",
                )?;
                records::validate(k, v)?;
            }
            Ok(())
        };
        check_rows(&self.common, true)?;
        for account in &self.accounts {
            let p = &account.config;
            require(
                self.categories.contains("sync") && p.library == APP_SCOPE && !p.enabled,
                "config",
            )?;
            p.validate()?;
            if let Some(secret) = &account.login {
                require(encrypted && p.binding()? == secret.binding, "credentials")?;
            }
        }
        require(self.shelves.len() <= 2000, "limit")?;
        for s in &self.shelves {
            require(
                !s.id.is_empty()
                    && s.id.len() <= 128
                    && seen.insert(&s.id)
                    && !s.name.trim().is_empty()
                    && s.name.len() <= 512,
                "invalid",
            )?;
            require(
                s.definition.is_some() == self.categories.contains("libraries"),
                "invalid",
            )?;
            if let Some(p) = &s.config {
                require(
                    self.categories.contains("sync") && p.library == s.id && !p.enabled,
                    "config",
                )?;
                p.validate()?;
            }
            if let Some(secret) = &s.login {
                let p = s.config.as_ref().ok_or("credentials")?;
                require(encrypted && p.binding()? == secret.binding, "credentials")?;
            }
            check_rows(&s.rows, false)?;
        }
        Ok(())
    }
    pub(super) fn describe(&self, db: &Connection, ticket: &str) -> Result<Value> {
        let mut shelves = Vec::new();
        for s in &self.shelves {
            let files = records::files(db, &profile(&s.id, &BTreeSet::new()))?;
            let fps: BTreeSet<_> = files
                .values()
                .map(|f| (&f.identity.fingerprint, &f.identity.format))
                .collect();
            let missing = s
                .rows
                .values()
                .filter(|r| {
                    r.book
                        .as_ref()
                        .is_some_and(|b| !fps.contains(&(&b.fingerprint, &b.format)))
                })
                .count();
            shelves.push(json!({"id":s.id,"name":s.name,"count":s.rows.len(),"missing":missing,"server":s.config.as_ref().map(|p|&p.server)}));
        }
        Ok(
            json!({"ticket":ticket,"stamp":self.stamp,"version":self.version,"categories":self.categories,"count":self.common.len()+self.shelves.iter().map(|s|s.rows.len()).sum::<usize>(),
            "credentials":self.shelves.iter().any(|s|s.login.is_some()) || self.accounts.iter().any(|a|a.login.is_some()),"shelves":shelves}),
        )
    }
}

pub(super) struct Options {
    pub categories: BTreeSet<String>,
    pub replace: bool,
    pub mapping: BTreeMap<String, String>,
    pub credentials: bool,
}
fn select(rows: &Records, local: &Local, replace: bool, skipped: &mut usize) -> Result<Records> {
    let mut result = Records::new();
    let mut slots = BTreeSet::new();
    let occupied: BTreeSet<_> = local
        .rows
        .iter()
        .filter_map(|(key, row)| {
            let file = local.files.get(&row.book.as_ref()?.fingerprint)?;
            Some((category(key), &file.book))
        })
        .collect();
    for (k, r) in rows {
        if !local.enabled.contains(category(k)) {
            continue;
        }
        if r.book.as_ref().is_some_and(|b| !local.matches(b)) {
            *skipped += 1;
            continue;
        }
        let mut collision = local.rows.contains_key(k);
        if matches!(
            category(k),
            "progress" | "profiles" | "metadata" | "collections" | "favorites"
        ) && let Some(file) = r
            .book
            .as_ref()
            .and_then(|b| local.files.get(&b.fingerprint))
        {
            require(slots.insert((category(k), &file.book)), "edition")?;
            collision |= occupied.contains(&(category(k), &file.book));
        }
        if collision && !replace {
            *skipped += 1;
            continue;
        }
        result.insert(k.clone(), r.clone());
    }
    Ok(result)
}
fn restore_account(
    db: &Connection,
    mut p: Profile,
    login: Option<&Secret>,
    o: &Options,
    vault: &impl Fn(bool, &str) -> Result<String>,
) -> Result<bool> {
    p.enabled = false;
    let existing: Option<String> = db
                .query_row(
                    "SELECT id FROM cloud_profiles WHERE library=?1 OR (?1='*' AND library IS NULL AND target=?2)",
                    params![p.library,p.target()?],
                    |r| r.get(0),
                )
                .optional()
                .db()?;
    if let Some(existing) = existing {
        let (prior, _, sealed) = load(db, &existing)?;
        if !o.replace || p.target()? != prior.target()? || prior.provider != p.provider {
            return Ok(false);
        }
        p.id = existing;
        store_binding(db, p, sealed)?;
    } else if o.credentials
        && let Some(login) = login
    {
        p.id.clear();
        let secret = Secret {
            user: login.user.clone(),
            password: login.password.clone(),
            passphrase: login.passphrase.clone(),
            binding: String::new(),
        };
        save(db, p, secret, vault)?;
    } else {
        p.id = id();
        store_binding(db, p, String::new())?;
    }
    Ok(true)
}
pub(super) fn restore(
    db: &mut Connection,
    archive: &Archive,
    o: Options,
    portable: &Value,
    vault: &impl Fn(bool, &str) -> Result<String>,
) -> Result<Value> {
    let enabled = fields(&o.categories)?;
    require(o.categories.is_subset(&archive.categories), "config")?;
    require(
        !o.credentials || o.categories.contains("sync"),
        "credentials",
    )?;
    let tx = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .db()?;
    require(pending(&tx)?.is_null(), "busy")?;
    let mut skipped = 0;
    let mut applied = 0;
    if o.replace {
        let safety = snapshot(
            &tx,
            GROUPS.iter().map(|s| s.to_string()).collect(),
            portable,
            false,
            vault,
        )?;
        let bytes = encode(&safety, "")?;
        store(&tx, &bytes, true, false)?;
    }
    let local = collect(&tx, "", &enabled, portable)?;
    let changes = select(&archive.common, &local, o.replace, &mut skipped)?;
    applied += changes.len();
    let mut web = records::apply(&tx, &profile("", &enabled), &local, &changes)?;
    let mut used = BTreeSet::new();
    for s in &archive.shelves {
        let Some(target) = o.mapping.get(&s.id) else {
            skipped += s
                .rows
                .keys()
                .filter(|k| enabled.contains(category(k)))
                .count();
            skipped += usize::from(o.categories.contains("libraries"));
            skipped += usize::from(o.categories.contains("sync") && s.config.is_some());
            continue;
        };
        let library = if target == "new" {
            require(o.categories.contains("libraries"), "config")?;
            let lib = id();
            tx.execute(
                "INSERT INTO libraries(id,name) VALUES(?,?)",
                params![lib, s.name],
            )
            .map_err(|_| "scope")?;
            lib
        } else {
            let existing: Option<String> = tx
                .query_row("SELECT id FROM libraries WHERE id=?", [target], |r| {
                    r.get(0)
                })
                .optional()
                .db()?;
            existing.ok_or("changed")?
        };
        require(used.insert(library.clone()), "scope")?;
        if o.categories.contains("libraries") && (target == "new" || o.replace) {
            let def = s.definition.as_ref().ok_or("invalid")?;
            tx.execute(
                "UPDATE libraries SET name=?,recursive=?,copy=? WHERE id=?",
                params![s.name, def.recursive, def.copy, library],
            )
            .map_err(|_| "scope")?;
            applied += 1;
        }
        let local = collect(&tx, &library, &enabled, portable)?;
        let rows = select(&s.rows, &local, o.replace, &mut skipped)?;
        let result = records::apply(&tx, &profile(&library, &enabled), &local, &rows)?;
        applied += rows.len();
        if let Some(books) = result["books"].as_object() {
            web["books"]
                .as_object_mut()
                .ok_or("invalid")?
                .extend(books.clone());
        }
        if o.categories.contains("sync")
            && let Some(config) = &s.config
        {
            let mut p = config.clone();
            p.library = library.clone();
            if !restore_account(&tx, p, s.login.as_ref(), &o, vault)? {
                skipped += 1;
                continue;
            }
            applied += 1;
        }
    }
    if o.categories.contains("sync") {
        for account in &archive.accounts {
            if restore_account(
                &tx,
                account.config.clone(),
                account.login.as_ref(),
                &o,
                vault,
            )? {
                applied += 1
            } else {
                skipped += 1
            }
        }
    }
    if web != json!({"books":{}}) {
        tx.execute(
            "INSERT INTO restore_preferences VALUES(1,?,?)",
            params![id(), web.to_string()],
        )
        .db()?;
    }
    let healthy: bool = tx
        .query_row(
            "SELECT NOT EXISTS(SELECT 1 FROM pragma_foreign_key_check)",
            [],
            |r| r.get(0),
        )
        .db()?;
    require(healthy, "database")?;
    tx.commit().db()?;
    Ok(json!({"applied":applied,"skipped":skipped}))
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
