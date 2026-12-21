-- One explicit remote binding per local library. A removed library cannot be queued.
CREATE TABLE cloud_profiles(
 id TEXT PRIMARY KEY, library TEXT NOT NULL UNIQUE REFERENCES libraries ON DELETE CASCADE,
 target TEXT NOT NULL UNIQUE, config TEXT NOT NULL CHECK(json_valid(config)),
 sealed TEXT NOT NULL, state TEXT NOT NULL DEFAULT '{}' CHECK(json_valid(state)),
 requested INTEGER NOT NULL DEFAULT 0, success INTEGER, report TEXT NOT NULL DEFAULT '{}'
) STRICT;
CREATE TABLE cloud_queue(
 profile TEXT NOT NULL REFERENCES cloud_profiles ON DELETE CASCADE,
 record TEXT NOT NULL, digest TEXT NOT NULL, PRIMARY KEY(profile,record)
) STRICT;
CREATE TABLE cloud_events(
 profile TEXT NOT NULL REFERENCES cloud_profiles ON DELETE CASCADE,
 stamp INTEGER NOT NULL, result TEXT NOT NULL, http INTEGER, retries INTEGER NOT NULL
) STRICT;
-- A history-only or statistics-only projection never fabricates reader anchors.
CREATE TABLE cloud_samples(
 id TEXT NOT NULL, category TEXT NOT NULL, book TEXT NOT NULL REFERENCES books ON DELETE CASCADE,
 file TEXT NOT NULL REFERENCES files ON DELETE CASCADE,
 payload TEXT NOT NULL CHECK(json_valid(payload)), PRIMARY KEY(id,category)
) STRICT;
CREATE INDEX cloud_samples_by_book ON cloud_samples(book);
