PRAGMA foreign_keys = ON;

CREATE TABLE model (
    id_model INTEGER PRIMARY KEY,
    mdl_name TEXT NOT NULL,
    mdl_description TEXT,
    mdl_created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    mdl_updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE sheet (
    id_sheet INTEGER PRIMARY KEY,
    id_model INTEGER NOT NULL,
    sht_name TEXT NOT NULL,
    sht_description TEXT,
    sht_last_access TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

    FOREIGN KEY (id_model) REFERENCES model(id_model)
    ON DELETE CASCADE
);

CREATE TABLE page (
    id_page INTEGER PRIMARY KEY,
    id_model INTEGER NOT NULL,
    pg_title TEXT NOT NULL,
    pg_description TEXT,

    FOREIGN KEY (id_model) REFERENCES model(id_model)
    ON DELETE CASCADE
);

CREATE TABLE component (
    id_component INTEGER PRIMARY KEY,
    cpt_label TEXT NOT NULL,
    cpt_description TEXT NOT NULL,
    cpt_type TEXT NOT NULL
);

CREATE TABLE page_component (
    id_page_component INTEGER PRIMARY KEY,
    id_page INTEGER NOT NULL,
    id_component INTEGER NOT NULL,
    pg_cpt_name TEXT NOT NULL,
    pg_cpt_description TEXT,
    pg_cpt_value TEXT,
    pg_cpt_toggle BOOLEAN NOT NULL
        CHECK (pg_cpt_toggle IN (0, 1)),
    pg_cpt_position INTEGER NOT NULL,

    FOREIGN KEY (id_page) REFERENCES page(id_page)
    ON DELETE CASCADE,

    FOREIGN KEY (id_component) REFERENCES component(id_component)
    ON DELETE CASCADE
);

CREATE INDEX idx_sheet_model
ON sheet(id_model);

CREATE INDEX idx_page_model
ON page(id_model);

CREATE INDEX idx_page_component_page_position
ON page_component(id_page, pg_cpt_position);

CREATE INDEX idx_page_component_component
ON page_component(id_component);
