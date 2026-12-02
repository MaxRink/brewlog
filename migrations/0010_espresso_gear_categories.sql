-- no-transaction
-- Add espresso gear categories. SQLite cannot alter a CHECK constraint, so the
-- gear table is rebuilt with the documented procedure:
-- https://www.sqlite.org/lang_altertable.html#otheralter
--
-- Foreign keys stay off while the table is swapped. With them on, DROP TABLE
-- would run an implicit DELETE and fire ON DELETE SET NULL on brews.filter_paper_id.
-- PRAGMA foreign_keys is a no-op inside a transaction, hence "no-transaction".
-- Rows keep their ids, so every brew reference stays valid. The script is
-- safe to run again if the process stops before sqlx records it.
--
-- This runs on every instance, whether or not BREWLOG_ESPRESSO is set, so the
-- schema never depends on the feature flag.
PRAGMA foreign_keys = OFF;

BEGIN;

DROP TABLE IF EXISTS gear_new;

CREATE TABLE gear_new (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    category TEXT NOT NULL CHECK (
        category IN ('grinder', 'brewer', 'filter_paper', 'espresso_machine', 'portafilter', 'basket')
    ),
    make TEXT NOT NULL,
    model TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

INSERT INTO gear_new (id, category, make, model, created_at, updated_at)
SELECT id, category, make, model, created_at, updated_at FROM gear;

DROP TABLE gear;
ALTER TABLE gear_new RENAME TO gear;
CREATE INDEX idx_gear_category ON gear(category);

COMMIT;

PRAGMA foreign_keys = ON;
