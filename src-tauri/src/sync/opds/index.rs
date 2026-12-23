//! Explicit, bounded metadata snapshot. URLs, headers and acquisition tokens stay in memory.
use super::*;
use std::collections::{HashSet, VecDeque};

pub(super) fn build(
    db: &mut Connection,
    catalog: &str,
    root: &Url,
    mut read: impl FnMut(&Url) -> Result<Vec<u8>>,
    check: impl Fn() -> Result<()>,
) -> Result<Value> {
    let mut queue = VecDeque::from([root.clone()]);
    let mut seen = HashSet::from([root.clone()]);
    let mut entries = HashMap::new();
    let mut total = 0;
    while let Some(url) = queue.pop_front() {
        check()?;
        let data = read(&url)?;
        total += data.len();
        require(total <= 64 * 1024 * 1024, "limit")?;
        let mut session = Session::default();
        let page = feed::parse_feed(&data, &url, &mut session)?;
        require(session.targets.len() < 4096, "limit")?;
        let mut visit = |token: &str| -> Result<()> {
            if let Some((link, Kind::Feed)) = session.targets.get(token)
                && seen.insert(link.clone())
            {
                require(seen.len() <= 500, "limit")?;
                queue.push_back(link.clone());
            }
            Ok(())
        };
        visit(&page.next)?;
        for item in page.items {
            visit(&item.browse)?;
            if item.formats.is_empty() {
                visit(&item.detail)?;
                continue;
            }
            let key = item
                .formats
                .first()
                .and_then(|f| session.targets.get(&f.token))
                .ok_or("invalid")?;
            let hash =
                crate::scan::fingerprint(Sha256::new().chain_update(key.0.as_str().as_bytes()));
            let formats = item
                .formats
                .iter()
                .map(|f| f.format.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            entries.insert(hash, (item.title, item.author, item.summary, formats));
            require(entries.len() <= 50000, "limit")?;
        }
    }
    check()?;
    let tx = db.transaction().db()?;
    tx.execute("DELETE FROM offline_titles WHERE feed=?", [catalog])
        .db()?;
    {
        let mut insert = tx
            .prepare("INSERT INTO offline_titles VALUES(?,?,?,?,?,?)")
            .db()?;
        for (hash, (title, author, summary, formats)) in &entries {
            check()?;
            insert
                .execute(params![catalog, hash, title, author, summary, formats])
                .db()?;
        }
    }
    tx.commit().db()?;
    Ok(json!(entries.len()))
}
pub(super) fn search(db: &Connection, catalog: &str, query: &str, offset: usize) -> Result<Value> {
    require(query.len() <= 512, "invalid")?;
    let needle = query.trim().to_lowercase();
    let items=db.prepare("SELECT title,author,summary,formats FROM offline_titles WHERE feed=? ORDER BY title COLLATE NOCASE,identity").db()?
        .query_map([catalog],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?))).db()?
        .filter_map(|row| match row{
            Ok((title,author,summary,formats))=>[&title,&author,&summary,&formats].iter().any(|s|s.to_lowercase().contains(&needle)).then(||Ok(json!({"title":title,"author":author,"summary":summary,"formats":formats}))),
            Err(_)=>Some(Err("database")),
        }).skip(offset).take(51).collect::<Result<Vec<_>>>()?;
    Ok(json!(items))
}
