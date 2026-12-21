-- Device-local, read-only library connections. Never part of sync or backup.
CREATE TABLE network_folders (
 source TEXT PRIMARY KEY REFERENCES sources(id) ON DELETE CASCADE,
 provider TEXT NOT NULL, sealed TEXT NOT NULL
) STRICT;
