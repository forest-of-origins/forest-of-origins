-- Forest of Origins (FOO-Spec) Phase 2 Read-Only SQLite + FTS5 Index Schema

CREATE TABLE IF NOT EXISTS metadata (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS substrates (
    code TEXT PRIMARY KEY,
    label_zh TEXT NOT NULL,
    description TEXT NOT NULL,
    payload_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS environments (
    code TEXT PRIMARY KEY,
    label_zh TEXT NOT NULL,
    description TEXT NOT NULL,
    payload_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS guilds (
    id TEXT PRIMARY KEY,
    label TEXT NOT NULL,
    label_zh TEXT,
    description TEXT NOT NULL,
    payload_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS evidence (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    source_kind TEXT NOT NULL,
    culture_or_region TEXT,
    citation TEXT,
    summary TEXT NOT NULL,
    payload_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS entities (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    layer TEXT NOT NULL,
    name TEXT NOT NULL,
    name_zh TEXT,
    root_id TEXT,
    substrate TEXT,
    environment TEXT,
    epistemic_status TEXT,
    summary TEXT NOT NULL,
    payload_json TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_entities_kind ON entities (kind);
CREATE INDEX IF NOT EXISTS idx_entities_root_id ON entities (root_id);
CREATE INDEX IF NOT EXISTS idx_entities_substrate ON entities (substrate);
CREATE INDEX IF NOT EXISTS idx_entities_environment ON entities (environment);
CREATE INDEX IF NOT EXISTS idx_entities_epistemic_status ON entities (epistemic_status);

CREATE TABLE IF NOT EXISTS entity_guilds (
    entity_id TEXT NOT NULL,
    guild_id TEXT NOT NULL,
    PRIMARY KEY (entity_id, guild_id)
);

CREATE INDEX IF NOT EXISTS idx_entity_guilds_guild_id ON entity_guilds (guild_id);

CREATE TABLE IF NOT EXISTS edges (
    id TEXT PRIMARY KEY,
    source_type TEXT NOT NULL,
    source_id TEXT NOT NULL,
    target_id TEXT NOT NULL,
    edge_type TEXT NOT NULL,
    is_backbone INTEGER NOT NULL,
    weight REAL,
    epistemic_status TEXT NOT NULL,
    payload_json TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_edges_source_id ON edges (source_id);
CREATE INDEX IF NOT EXISTS idx_edges_target_id ON edges (target_id);
CREATE INDEX IF NOT EXISTS idx_edges_edge_type ON edges (edge_type);

CREATE TABLE IF NOT EXISTS agents (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    name_zh TEXT,
    substrate TEXT NOT NULL,
    origin_clade_id TEXT,
    mechanism TEXT NOT NULL,
    payload_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS vernaculars (
    id TEXT PRIMARY KEY,
    term TEXT NOT NULL,
    language_or_culture TEXT NOT NULL,
    computed_grade TEXT NOT NULL,
    mrca_json TEXT NOT NULL,
    payload_json TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_vernaculars_grade ON vernaculars (computed_grade);

CREATE TABLE IF NOT EXISTS vernacular_mappings (
    vernacular_id TEXT NOT NULL,
    target_type TEXT NOT NULL,
    target_id TEXT NOT NULL,
    start_year INTEGER,
    end_year INTEGER,
    era_label TEXT NOT NULL,
    confidence REAL NOT NULL,
    notes TEXT
);

CREATE INDEX IF NOT EXISTS idx_vernacular_mappings_vid ON vernacular_mappings (vernacular_id);
CREATE INDEX IF NOT EXISTS idx_vernacular_mappings_tid ON vernacular_mappings (target_id);

CREATE TABLE IF NOT EXISTS search_docs (
    entity_id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    title TEXT NOT NULL,
    subtitle TEXT NOT NULL,
    body TEXT NOT NULL,
    tags TEXT NOT NULL
);

CREATE VIRTUAL TABLE IF NOT EXISTS search_fts USING fts5(
    entity_id UNINDEXED,
    kind UNINDEXED,
    title,
    subtitle,
    body,
    tags,
    tokenize = 'unicode61 remove_diacritics 2'
);
