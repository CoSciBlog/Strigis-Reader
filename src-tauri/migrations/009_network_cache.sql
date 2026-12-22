-- Keep older managed imports intact. Their remote hints can now be used for recovery.
ALTER TABLE libraries ADD COLUMN evict_finished INTEGER NOT NULL DEFAULT 0 CHECK(evict_finished IN (0,1));
UPDATE file_references SET locator='remote:' || substr(locator,9)
 WHERE locator LIKE 'network:%' AND source IN (SELECT source FROM network_folders);
CREATE INDEX refs_cache ON file_references(locator) WHERE locator GLOB 'cache:*';
