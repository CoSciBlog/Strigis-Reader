-- Successful recursive listings also preserve paths without book references.
CREATE TABLE library_folders (
    source TEXT NOT NULL REFERENCES sources ON DELETE CASCADE,
    path TEXT NOT NULL,
    PRIMARY KEY (source, path)
) STRICT, WITHOUT ROWID;
