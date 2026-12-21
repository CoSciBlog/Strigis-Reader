CREATE TABLE reading_device (
 singleton INTEGER PRIMARY KEY CHECK(singleton=1), device TEXT NOT NULL,
 goal INTEGER NOT NULL DEFAULT 0 CHECK(goal BETWEEN 0 AND 1440)
) STRICT;
INSERT INTO reading_device(singleton,device) VALUES(1,lower(hex(randomblob(16))));

CREATE TABLE reading_deletions (
 entity TEXT NOT NULL, id TEXT NOT NULL, revision INTEGER NOT NULL,
 updated INTEGER NOT NULL, device TEXT NOT NULL, PRIMARY KEY(entity,id)
) STRICT;

ALTER TABLE reading_progress ADD COLUMN edition TEXT;
ALTER TABLE reading_progress ADD COLUMN adapter TEXT;
ALTER TABLE reading_progress ADD COLUMN section INTEGER;
ALTER TABLE reading_progress ADD COLUMN last_read INTEGER;
ALTER TABLE reading_progress ADD COLUMN started INTEGER;
ALTER TABLE reading_progress ADD COLUMN completed INTEGER;
ALTER TABLE reading_progress ADD COLUMN status TEXT NOT NULL DEFAULT 'reading'
 CHECK(status IN ('unread','reading','finished','abandoned','rereading'));
ALTER TABLE reading_progress ADD COLUMN furthest REAL NOT NULL DEFAULT 0 CHECK(furthest BETWEEN 0 AND 1);
ALTER TABLE reading_progress ADD COLUMN best_locator TEXT;
ALTER TABLE reading_progress ADD COLUMN best_file TEXT;
ALTER TABLE reading_progress ADD COLUMN device TEXT NOT NULL DEFAULT '';
ALTER TABLE reading_progress ADD COLUMN revision INTEGER NOT NULL DEFAULT 1;
UPDATE reading_progress SET
 edition=(SELECT edition FROM files WHERE id=reading_progress.file),
 adapter=(SELECT format FROM files WHERE id=reading_progress.file),
 last_read=updated*1000, started=updated*1000, updated=updated*1000,
 furthest=fraction,best_locator=locator,best_file=file,device=(SELECT device FROM reading_device);

ALTER TABLE reading_sessions ADD COLUMN file TEXT;
ALTER TABLE reading_sessions ADD COLUMN initial TEXT;
ALTER TABLE reading_sessions ADD COLUMN final TEXT;
ALTER TABLE reading_sessions ADD COLUMN mode TEXT;
ALTER TABLE reading_sessions ADD COLUMN active INTEGER NOT NULL DEFAULT 0 CHECK(active>=0 AND active<=ended-started);
ALTER TABLE reading_sessions ADD COLUMN words INTEGER NOT NULL DEFAULT 0;
ALTER TABLE reading_sessions ADD COLUMN pages INTEGER NOT NULL DEFAULT 0;
ALTER TABLE reading_sessions ADD COLUMN state TEXT NOT NULL DEFAULT 'interrupted';
ALTER TABLE reading_sessions ADD COLUMN device TEXT NOT NULL DEFAULT '';
ALTER TABLE reading_sessions ADD COLUMN revision INTEGER NOT NULL DEFAULT 1;
ALTER TABLE reading_sessions ADD COLUMN updated INTEGER NOT NULL DEFAULT 0;
CREATE INDEX sessions_book ON reading_sessions(book,started);

ALTER TABLE annotations ADD COLUMN file TEXT;
ALTER TABLE annotations ADD COLUMN title TEXT NOT NULL DEFAULT '';
ALTER TABLE annotations ADD COLUMN quote TEXT NOT NULL DEFAULT '';
ALTER TABLE annotations ADD COLUMN color TEXT NOT NULL DEFAULT 'gold';
ALTER TABLE annotations ADD COLUMN device TEXT NOT NULL DEFAULT '';
ALTER TABLE annotations ADD COLUMN revision INTEGER NOT NULL DEFAULT 1;
CREATE INDEX annotations_book ON annotations(book,updated);

-- Also cover library deletion via foreign key cascades. No content survives in the marker.
CREATE TRIGGER mark_deleted AFTER DELETE ON annotations BEGIN
 INSERT OR REPLACE INTO reading_deletions SELECT 'mark',OLD.id,OLD.revision+1,
 CAST(unixepoch('subsec')*1000 AS INTEGER),device FROM reading_device;
END;
CREATE TRIGGER session_deleted AFTER DELETE ON reading_sessions BEGIN
 INSERT OR REPLACE INTO reading_deletions SELECT 'session',OLD.id,OLD.revision+1,
 CAST(unixepoch('subsec')*1000 AS INTEGER),device FROM reading_device;
END;
CREATE TRIGGER progress_deleted AFTER DELETE ON reading_progress BEGIN
 INSERT OR REPLACE INTO reading_deletions SELECT 'progress',OLD.book,OLD.revision+1,
 CAST(unixepoch('subsec')*1000 AS INTEGER),device FROM reading_device;
END;
