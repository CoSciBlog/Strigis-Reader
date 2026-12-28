ALTER TABLE libraries ADD COLUMN folder_view INTEGER NOT NULL DEFAULT 0
    CHECK (folder_view IN (0, 1));
