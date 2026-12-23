CREATE TABLE expanded_storage_policy (
 singleton INTEGER PRIMARY KEY CHECK(singleton=1),
 covers INTEGER NOT NULL CHECK(covers BETWEEN 1 AND 2048),
 sections INTEGER NOT NULL CHECK(sections BETWEEN 1 AND 24),
 location TEXT NOT NULL CHECK(location IN ('data','local')),
 retention INTEGER NOT NULL CHECK(retention BETWEEN 1 AND 20)
) STRICT;
INSERT INTO expanded_storage_policy SELECT singleton,covers,sections,location,retention FROM storage_policy;
DROP TABLE storage_policy;
ALTER TABLE expanded_storage_policy RENAME TO storage_policy;
