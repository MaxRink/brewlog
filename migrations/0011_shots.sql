-- Espresso shots live next to brews and leave the filter workflow unchanged.
-- The table exists on every instance; BREWLOG_ESPRESSO only controls whether
-- the API accepts shots, so toggling the flag later needs no migration.
CREATE TABLE shots (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    bag_id INTEGER NOT NULL REFERENCES bags(id) ON DELETE CASCADE,
    grinder_id INTEGER NOT NULL REFERENCES gear(id) ON DELETE RESTRICT,
    machine_id INTEGER NOT NULL REFERENCES gear(id) ON DELETE RESTRICT,
    portafilter_id INTEGER REFERENCES gear(id) ON DELETE SET NULL,
    basket_id INTEGER REFERENCES gear(id) ON DELETE SET NULL,
    grind_setting REAL,
    -- Measured masses in grams. NULL means unknown, never zero.
    dose REAL NOT NULL CHECK (dose > 0),
    beverage_mass REAL,
    target_dose REAL,
    target_beverage_mass REAL,
    -- Seconds from pump start to pump stop, preinfusion included.
    shot_time REAL,
    preinfusion_time REAL,
    -- Degrees Celsius: machine setpoint vs. measured brew water.
    temp_setpoint REAL,
    temp_measured REAL,
    -- Percent, only when measured (refractometer), never derived.
    tds REAL,
    extraction_yield REAL,
    profile TEXT,
    stop_reason TEXT,
    notes TEXT,
    enjoyment INTEGER,
    sensory_json TEXT,
    inventory_deducted REAL NOT NULL DEFAULT 0 CHECK (inventory_deducted >= 0),
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE INDEX idx_shots_bag_id ON shots(bag_id);
CREATE INDEX idx_shots_grinder_id ON shots(grinder_id);
CREATE INDEX idx_shots_machine_id ON shots(machine_id);
CREATE INDEX idx_shots_portafilter_id ON shots(portafilter_id);
CREATE INDEX idx_shots_basket_id ON shots(basket_id);
