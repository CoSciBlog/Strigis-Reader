SELECT json_object(
 'id', b.id, 'added', b.added, 'preferred', b.preferred,
 'status', p.status, 'progress', CASE WHEN p.status != 'unread' AND (p.last_read IS NOT NULL OR p.fraction>0) THEN p.fraction END,
 'favorite', fav.book IS NOT NULL, 'edited', m.book IS NOT NULL,
 'cover', (SELECT id FROM covers WHERE book=b.id ORDER BY manual DESC LIMIT 1),
 'collections', json((SELECT json_group_array(collection) FROM members WHERE book=b.id)),
 'title', json_extract(coalesce(m.overrides,f.metadata),'$.title'),
 'author', json_extract(coalesce(m.overrides,f.metadata),'$.author'),
 'series', json_extract(coalesce(m.overrides,f.metadata),'$.series'),
 'number', json_extract(coalesce(m.overrides,f.metadata),'$.number'),
 'language', json_extract(coalesce(m.overrides,f.metadata),'$.language'),
 'tags', json((SELECT json_group_array(name) FROM tags WHERE book=b.id)),
 'files', json((SELECT json_group_array(json_object(
   'id', x.id, 'format', x.format, 'size', x.size,
   'locations', json((SELECT json_group_array(json_object(
     'name', r.name, 'folder', s.label || r.folder,
     'source', CASE WHEN s.directory THEN s.id END, 'relative', r.folder, 'remote', r.locator LIKE 'remote:%', 'cached', r.locator LIKE 'cache:%',
     'managed', (r.locator LIKE 'cache:%' OR r.locator LIKE 'managed:%' OR r.locator LIKE 'download:%' OR r.locator LIKE 'local-download:%'), 'missing', r.missing
   )) FROM file_references r JOIN sources s ON s.id=r.source WHERE r.file=x.id AND r.locator NOT LIKE 'network:%'))
 )) FROM editions e JOIN files x ON x.edition=e.id WHERE e.book=b.id))
)
FROM books b JOIN files f ON f.id=b.preferred
LEFT JOIN reading_progress p ON p.book=b.id
LEFT JOIN favorites fav ON fav.book=b.id LEFT JOIN metadata m ON m.book=b.id
WHERE b.library=?1
 AND (?2 IS NULL OR b.id IN (SELECT book FROM members WHERE collection=?2))
ORDER BY b.rowid DESC
