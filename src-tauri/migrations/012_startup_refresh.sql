ALTER TABLE libraries ADD COLUMN refresh_on_start INTEGER NOT NULL DEFAULT 1
    CHECK (refresh_on_start IN (0, 1));
