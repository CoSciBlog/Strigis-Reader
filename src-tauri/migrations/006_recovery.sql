CREATE TABLE feeds (
 id TEXT PRIMARY KEY, label TEXT NOT NULL, endpoint TEXT NOT NULL, sealed TEXT NOT NULL
) STRICT;
CREATE TABLE storage_policy (
 singleton INTEGER PRIMARY KEY CHECK(singleton=1),
 covers INTEGER NOT NULL CHECK(covers BETWEEN 1 AND 256),
 sections INTEGER NOT NULL CHECK(sections BETWEEN 1 AND 6),
 location TEXT NOT NULL CHECK(location IN ('data','local')),
 retention INTEGER NOT NULL CHECK(retention BETWEEN 1 AND 20)
) STRICT;
INSERT INTO storage_policy VALUES(1,32,3,'data',5);
CREATE TABLE local_backups (
 id TEXT PRIMARY KEY, stamp INTEGER NOT NULL, safety INTEGER NOT NULL,
 encrypted INTEGER NOT NULL, payload BLOB NOT NULL
) STRICT;
CREATE TABLE restore_preferences (
 singleton INTEGER PRIMARY KEY CHECK(singleton=1), ticket TEXT NOT NULL,
 payload TEXT NOT NULL CHECK(json_valid(payload))
) STRICT;
