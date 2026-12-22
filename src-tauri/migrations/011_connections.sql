-- Shared connections are local to the device. Only their display metadata is public.
CREATE TABLE network_connections (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE COLLATE NOCASE,
    provider TEXT NOT NULL,
    can_sync INTEGER NOT NULL CHECK(can_sync IN (0,1)),
    sealed TEXT NOT NULL
) STRICT;

CREATE TABLE network_links (
    source TEXT PRIMARY KEY REFERENCES network_folders(source) ON DELETE CASCADE,
    connection TEXT NOT NULL REFERENCES network_connections(id) ON DELETE RESTRICT
) STRICT;
CREATE INDEX network_links_connection ON network_links(connection);
