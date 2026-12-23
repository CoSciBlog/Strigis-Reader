-- Device-local references only. The existing feed owns the endpoint and login.
CREATE TABLE library_catalogs (
 library TEXT NOT NULL REFERENCES libraries(id) ON DELETE CASCADE,
 feed TEXT NOT NULL REFERENCES feeds(id) ON DELETE CASCADE,
 PRIMARY KEY (library, feed)
) STRICT, WITHOUT ROWID;
CREATE INDEX library_catalogs_feed ON library_catalogs(feed);
