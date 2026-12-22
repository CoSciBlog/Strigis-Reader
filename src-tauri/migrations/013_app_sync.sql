-- App-wide accounts have no library owner. Keep legacy destinations, secrets,
-- queues and logs intact, but require opt-in before sharing additional libraries.
CREATE TABLE app_profiles(
 id TEXT PRIMARY KEY, library TEXT UNIQUE REFERENCES libraries ON DELETE CASCADE,
 target TEXT NOT NULL UNIQUE, config TEXT NOT NULL CHECK(json_valid(config)),
 sealed TEXT NOT NULL, state TEXT NOT NULL DEFAULT '{}' CHECK(json_valid(state)),
 requested INTEGER NOT NULL DEFAULT 0, success INTEGER, report TEXT NOT NULL DEFAULT '{}'
) STRICT;
INSERT INTO app_profiles
 SELECT id,library,target,json_set(config,'$.enabled',json('false'),'$.interval',0),
        sealed,state,requested,success,report FROM cloud_profiles;
CREATE TEMP TABLE saved_queue AS SELECT * FROM cloud_queue;
CREATE TEMP TABLE saved_events AS SELECT * FROM cloud_events ORDER BY rowid;
DELETE FROM cloud_queue;
DELETE FROM cloud_events;
DROP TABLE cloud_profiles;
ALTER TABLE app_profiles RENAME TO cloud_profiles;
INSERT INTO cloud_queue SELECT * FROM saved_queue;
INSERT INTO cloud_events SELECT * FROM saved_events ORDER BY rowid;
DROP TABLE saved_queue;
DROP TABLE saved_events;
