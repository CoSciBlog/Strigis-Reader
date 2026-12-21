-- Track only regenerable artwork. Avoid rescanning every cover after each insertion.
CREATE TABLE cover_usage (
 singleton INTEGER PRIMARY KEY CHECK(singleton=1),
 bytes INTEGER NOT NULL CHECK(bytes>=0)
) STRICT;
INSERT INTO cover_usage SELECT 1,coalesce(sum(length(jpeg)),0) FROM covers WHERE manual=0;
CREATE TRIGGER cover_added AFTER INSERT ON covers WHEN NEW.manual=0 BEGIN
 UPDATE cover_usage SET bytes=bytes+length(NEW.jpeg);
END;
CREATE TRIGGER cover_removed AFTER DELETE ON covers WHEN OLD.manual=0 BEGIN
 UPDATE cover_usage SET bytes=bytes-length(OLD.jpeg);
END;
CREATE TRIGGER cover_changed AFTER UPDATE OF manual,jpeg ON covers BEGIN
 UPDATE cover_usage SET bytes=bytes-iif(OLD.manual=0,length(OLD.jpeg),0)+iif(NEW.manual=0,length(NEW.jpeg),0);
END;
-- Older failures cannot reliably be attributed to a probe or a transfer.
ALTER TABLE cloud_events ADD COLUMN probe INTEGER CHECK(probe IN (0,1));
UPDATE cloud_events SET probe=1 WHERE result='tested';
