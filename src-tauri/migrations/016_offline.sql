-- Device-only cache policy, offline folder subscriptions and OPDS metadata.
CREATE TABLE offline_policy (
 id INTEGER PRIMARY KEY CHECK(id=1), settings TEXT NOT NULL CHECK(json_valid(settings))
) STRICT;
INSERT INTO offline_policy VALUES(1,'{}');
CREATE TABLE offline_folders (
 source TEXT NOT NULL REFERENCES network_folders(source) ON DELETE CASCADE,
 folder TEXT NOT NULL, PRIMARY KEY(source,folder)
) STRICT;
CREATE TABLE cache_usage (
 file TEXT PRIMARY KEY REFERENCES files(id) ON DELETE CASCADE, accessed INTEGER NOT NULL
) STRICT;
INSERT OR IGNORE INTO cache_usage SELECT file,unixepoch() FROM file_references WHERE locator GLOB 'cache:*';
CREATE TRIGGER cache_added AFTER INSERT ON file_references WHEN new.locator GLOB 'cache:*'
BEGIN
 INSERT INTO cache_usage VALUES(new.file,unixepoch()) ON CONFLICT(file) DO UPDATE SET accessed=unixepoch();
END;
CREATE TABLE offline_titles (
 feed TEXT NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
 identity TEXT NOT NULL,title TEXT NOT NULL,author TEXT NOT NULL,summary TEXT NOT NULL,
 formats TEXT NOT NULL, PRIMARY KEY(feed,identity)
) STRICT;
CREATE VIEW reusable_cache AS
 SELECT r.source,r.locator,r.file,r.size,f.library,u.accessed
 FROM file_references r JOIN files f ON f.id=r.file JOIN cache_usage u ON u.file=f.id
 JOIN network_folders n ON n.source=r.source
 WHERE r.locator GLOB 'cache:*'
 AND EXISTS(SELECT 1 FROM file_references other WHERE other.file=f.id AND other.source=r.source
 AND other.locator GLOB 'remote:*' AND other.missing=0)
 AND NOT EXISTS(SELECT 1 FROM offline_folders p WHERE p.source=r.source AND substr(r.folder,1,length(p.folder))=p.folder);
