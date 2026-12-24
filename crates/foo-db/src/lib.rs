//! Read-only SQLite + FTS5 projection and query layer for `FOO-Spec`.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use foo_core::{
    AppendixCategory, CompositeKind, ConditionKind, EcologicalGuild, EpistemicProfile,
    EvidenceRecord, PhylogeneticEdge, PhylogeneticGrade, PlaneEnvironmentEntry, ResolvedBundle,
    ResolvedVernacular, SubstrateEntry, VernacularTargetRef,
};
use serde::{Deserialize, Serialize};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteRow};
use sqlx::{QueryBuilder, Row, Sqlite, SqlitePool, Transaction};
use thiserror::Error;

const SCHEMA_SQL: &str = include_str!("schema.sql");

/// Errors returned by [`FooDatabase`] projection and query operations.
#[derive(Debug, Error)]
pub enum DbError {
    #[error("SQLite error: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid or missing bundle metadata: {0}")]
    InvalidBundle(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Summary counts of a projected SQLite FTS5 index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexStats {
    pub schema_version: String,
    pub substrates: u64,
    pub environments: u64,
    pub roots: u64,
    pub clades: u64,
    pub edges: u64,
    pub composites: u64,
    pub agents: u64,
    pub conditions: u64,
    pub appendices: u64,
    pub guilds: u64,
    pub evidence: u64,
    pub vernaculars: u64,
    pub fts_documents: u64,
}

/// Optional orthogonal filters for listing L1/L2 entities.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EntityFilter {
    pub kind: Option<String>,
    pub root_id: Option<String>,
    pub substrate: Option<String>,
    pub environment: Option<String>,
    pub guild_id: Option<String>,
    pub epistemic_status: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

/// Compact summary row for an indexed L1/L2 entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntitySummary {
    pub id: String,
    pub kind: String,
    pub layer: String,
    pub name: String,
    pub name_zh: Option<String>,
    pub root_id: Option<String>,
    pub substrate: Option<String>,
    pub environment: Option<String>,
    pub epistemic_status: Option<String>,
    pub summary: String,
}

/// Compact summary of a vernacular term mapped to an entity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VernacularSummary {
    pub id: String,
    pub term: String,
    pub language_or_culture: String,
    pub computed_grade: String,
}

/// Full entity record with guild tags, incident edges, and reverse vernacular references.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityDetail {
    pub summary: EntitySummary,
    pub payload: serde_json::Value,
    pub guild_ids: Vec<String>,
    pub outgoing_edges: Vec<PhylogeneticEdge>,
    pub incoming_edges: Vec<PhylogeneticEdge>,
    pub mapped_vernaculars: Vec<VernacularSummary>,
}

/// Ranked FTS5 / fallback search hit across L0–L4 documents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchHit {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub subtitle: String,
    pub snippet: String,
    pub score: f64,
}

/// SQLite + FTS5 database handle supporting index rebuild and read-only queries.
#[derive(Clone)]
pub struct FooDatabase {
    pool: SqlitePool,
}

fn epistemic_status_label(profile: &EpistemicProfile) -> &'static str {
    match profile {
        EpistemicProfile::Resolved { .. } => "RESOLVED",
        EpistemicProfile::PartiallyMapped { .. } => "PARTIALLY_MAPPED",
        EpistemicProfile::Hypothetical { .. } => "HYPOTHETICAL",
        EpistemicProfile::IncertaeSedis { .. } => "INCERTAE_SEDIS",
        EpistemicProfile::SynonymDeprecated { .. } => "SYNONYM_DEPRECATED",
    }
}

fn grade_label(grade: PhylogeneticGrade) -> &'static str {
    match grade {
        PhylogeneticGrade::Monophyletic => "MONOPHYLETIC",
        PhylogeneticGrade::Paraphyletic => "PARAPHYLETIC",
        PhylogeneticGrade::Polyphyletic => "POLYPHYLETIC",
        PhylogeneticGrade::NonPhylogenetic => "NON_PHYLOGENETIC",
    }
}

fn composite_kind_label(kind: CompositeKind) -> &'static str {
    match kind {
        CompositeKind::SymbiontHolobiont => "SYMBIONT_HOLOBIONT",
        CompositeKind::Chimera => "CHIMERA",
        CompositeKind::EmbodiedVessel => "EMBODIED_VESSEL",
    }
}

fn appendix_category_label(category: AppendixCategory) -> &'static str {
    match category {
        AppendixCategory::AbioticPhenomenon => "ABIOTIC_PHENOMENON",
        AppendixCategory::FieldEcho => "FIELD_ECHO",
        AppendixCategory::StaticArtifactOrAutomaton => "STATIC_ARTIFACT_OR_AUTOMATON",
        AppendixCategory::AutonomousSingletonArtifact => "AUTONOMOUS_SINGLETON_ARTIFACT",
    }
}

fn row_to_summary(row: &SqliteRow) -> Result<EntitySummary, sqlx::Error> {
    Ok(EntitySummary {
        id: row.try_get("id")?,
        kind: row.try_get("kind")?,
        layer: row.try_get("layer")?,
        name: row.try_get("name")?,
        name_zh: row.try_get("name_zh")?,
        root_id: row.try_get("root_id")?,
        substrate: row.try_get("substrate")?,
        environment: row.try_get("environment")?,
        epistemic_status: row.try_get("epistemic_status")?,
        summary: row.try_get("summary")?,
    })
}

async fn insert_search_doc(
    tx: &mut Transaction<'_, Sqlite>,
    entity_id: &str,
    kind: &str,
    title: &str,
    subtitle: &str,
    body: &str,
    tags: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO search_docs (entity_id, kind, title, subtitle, body, tags) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(entity_id)
    .bind(kind)
    .bind(title)
    .bind(subtitle)
    .bind(body)
    .bind(tags)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        "INSERT INTO search_fts (entity_id, kind, title, subtitle, body, tags) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(entity_id)
    .bind(kind)
    .bind(title)
    .bind(subtitle)
    .bind(body)
    .bind(tags)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn insert_entity_row(
    tx: &mut Transaction<'_, Sqlite>,
    id: &str,
    kind: &str,
    layer: &str,
    name: &str,
    name_zh: Option<&str>,
    root_id: Option<&str>,
    substrate: Option<&str>,
    environment: Option<&str>,
    epistemic_status: Option<&str>,
    summary: &str,
    payload_json: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO entities (id, kind, layer, name, name_zh, root_id, substrate, environment, epistemic_status, summary, payload_json) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(kind)
    .bind(layer)
    .bind(name)
    .bind(name_zh)
    .bind(root_id)
    .bind(substrate)
    .bind(environment)
    .bind(epistemic_status)
    .bind(summary)
    .bind(payload_json)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

fn guild_tags_for(
    ids: &[foo_core::GuildId],
    guild_map: &BTreeMap<&str, &EcologicalGuild>,
) -> String {
    ids.iter()
        .map(|gid| match guild_map.get(gid.0.as_str()) {
            Some(g) => format!(
                "{} {} {}",
                gid.0,
                g.label,
                g.label_zh.as_deref().unwrap_or("")
            ),
            None => gid.0.clone(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn build_fts_query(raw_query: &str) -> Option<String> {
    let tokens: Vec<String> = raw_query
        .split_whitespace()
        .map(str::trim)
        .filter(|tok| !tok.is_empty())
        .map(|tok| format!("\"{}\"*", tok.replace('"', "\"\"")))
        .collect();
    if tokens.is_empty() {
        None
    } else {
        Some(tokens.join(" "))
    }
}

fn count_u64(row: &SqliteRow) -> Result<u64, sqlx::Error> {
    let value: i64 = row.try_get(0)?;
    Ok(u64::try_from(value).unwrap_or(0))
}

fn truncate_snippet(text: &str, max_chars: usize) -> String {
    let compact = text.trim();
    if compact.chars().count() <= max_chars {
        compact.to_owned()
    } else {
        let prefix: String = compact.chars().take(max_chars).collect();
        format!("{prefix}…")
    }
}

impl FooDatabase {
    /// Opens an isolated in-memory SQLite database suitable for tests and ephemeral API instances.
    pub async fn open_in_memory() -> Result<Self, DbError> {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await?;
        Ok(Self { pool })
    }

    /// Opens a file-backed SQLite database. Writable opens use `DELETE` journal mode so finished
    /// indexes are self-contained single files safe for read-only container mounts without `-wal`/`-shm` sidecars.
    pub async fn open_file(path: &Path, writable: bool) -> Result<Self, DbError> {
        if writable
            && let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }

        let mut opts = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(writable)
            .read_only(!writable);
        if writable {
            opts = opts.journal_mode(SqliteJournalMode::Delete);
        }

        let max_conns = if writable { 1 } else { 4 };
        let pool = SqlitePoolOptions::new()
            .max_connections(max_conns)
            .connect_with(opts)
            .await?;
        Ok(Self { pool })
    }

    /// Idempotently creates the schema and replaces all index rows from a validated [`ResolvedBundle`].
    #[allow(clippy::too_many_lines)]
    pub async fn rebuild_from_bundle(
        &self,
        bundle: &ResolvedBundle,
    ) -> Result<IndexStats, DbError> {
        sqlx::raw_sql(SCHEMA_SQL).execute(&self.pool).await?;

        let mut tx = self.pool.begin().await?;
        for sql in [
            "DELETE FROM search_fts",
            "DELETE FROM search_docs",
            "DELETE FROM vernacular_mappings",
            "DELETE FROM vernaculars",
            "DELETE FROM agents",
            "DELETE FROM edges",
            "DELETE FROM entity_guilds",
            "DELETE FROM entities",
            "DELETE FROM evidence",
            "DELETE FROM guilds",
            "DELETE FROM environments",
            "DELETE FROM substrates",
            "DELETE FROM metadata",
        ] {
            sqlx::query(sql).execute(&mut *tx).await?;
        }

        let bundle_json = serde_json::to_string(bundle)?;
        for (key, value) in [
            ("schema_version", bundle.schema_version.as_str()),
            ("bundle_json", bundle_json.as_str()),
        ] {
            sqlx::query("INSERT INTO metadata (key, value) VALUES (?, ?)")
                .bind(key)
                .bind(value)
                .execute(&mut *tx)
                .await?;
        }

        let guild_map: BTreeMap<&str, &EcologicalGuild> =
            bundle.guilds.iter().map(|g| (g.id.0.as_str(), g)).collect();
        let substrate_map: BTreeMap<&str, &SubstrateEntry> = bundle
            .substrates
            .iter()
            .map(|s| (s.code.0.as_str(), s))
            .collect();

        for sub in &bundle.substrates {
            let payload = serde_json::to_string(sub)?;
            sqlx::query(
                "INSERT INTO substrates (code, label_zh, description, payload_json) VALUES (?, ?, ?, ?)",
            )
            .bind(&sub.code.0)
            .bind(&sub.label_zh)
            .bind(&sub.description)
            .bind(&payload)
            .execute(&mut *tx)
            .await?;

            let tags = format!("L0 substrate {} {}", sub.code.0, sub.examples.join(" "));
            insert_search_doc(
                &mut tx,
                &sub.code.0,
                "substrate",
                &sub.label_zh,
                &sub.code.0,
                &sub.description,
                &tags,
            )
            .await?;
        }

        for env in &bundle.environments {
            let payload = serde_json::to_string(env)?;
            sqlx::query(
                "INSERT INTO environments (code, label_zh, description, payload_json) VALUES (?, ?, ?, ?)",
            )
            .bind(&env.code.0)
            .bind(&env.label_zh)
            .bind(&env.description)
            .bind(&payload)
            .execute(&mut *tx)
            .await?;
        }

        for guild in &bundle.guilds {
            let payload = serde_json::to_string(guild)?;
            sqlx::query(
                "INSERT INTO guilds (id, label, label_zh, description, payload_json) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(&guild.id.0)
            .bind(&guild.label)
            .bind(guild.label_zh.as_deref())
            .bind(&guild.description)
            .bind(&payload)
            .execute(&mut *tx)
            .await?;

            let title = guild.label_zh.as_deref().unwrap_or(&guild.label);
            let tags = format!("L3 guild {}", guild.id.0);
            insert_search_doc(
                &mut tx,
                &guild.id.0,
                "guild",
                title,
                &guild.label,
                &guild.description,
                &tags,
            )
            .await?;
        }

        for ev in &bundle.evidence {
            let payload = serde_json::to_string(ev)?;
            sqlx::query(
                "INSERT INTO evidence (id, title, source_kind, culture_or_region, citation, summary, payload_json) VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&ev.id.0)
            .bind(&ev.title)
            .bind(&ev.source_kind)
            .bind(ev.culture_or_region.as_deref())
            .bind(ev.citation.as_deref())
            .bind(&ev.summary)
            .bind(&payload)
            .execute(&mut *tx)
            .await?;

            let subtitle = format!(
                "{} {}",
                ev.source_kind,
                ev.culture_or_region.as_deref().unwrap_or("")
            );
            let tags = format!(
                "L4 evidence {} {}",
                ev.id.0,
                ev.citation.as_deref().unwrap_or("")
            );
            insert_search_doc(
                &mut tx,
                &ev.id.0,
                "evidence",
                &ev.title,
                subtitle.trim(),
                &ev.summary,
                &tags,
            )
            .await?;
        }

        for root in &bundle.roots {
            let payload = serde_json::to_string(root)?;
            let status = epistemic_status_label(&root.epistemic);
            insert_entity_row(
                &mut tx,
                &root.id.0,
                "root",
                "L1",
                &root.name,
                root.name_zh.as_deref(),
                Some(&root.id.0),
                Some(&root.primary_substrate.0),
                Some(&root.native_environment.0),
                Some(status),
                &root.summary,
                &payload,
            )
            .await?;

            let title = root.name_zh.as_deref().unwrap_or(&root.name);
            let sub_zh = substrate_map
                .get(root.primary_substrate.0.as_str())
                .map_or("", |s| s.label_zh.as_str());
            let tags = format!(
                "L1 root {} {} {} {} {}",
                root.id.0, root.primary_substrate.0, sub_zh, root.native_environment.0, status
            );
            insert_search_doc(
                &mut tx,
                &root.id.0,
                "root",
                title,
                &root.name,
                &root.summary,
                &tags,
            )
            .await?;
        }

        for clade in &bundle.clades {
            let payload = serde_json::to_string(clade)?;
            let status = epistemic_status_label(&clade.epistemic);
            insert_entity_row(
                &mut tx,
                &clade.id.0,
                "clade",
                "L1",
                &clade.name,
                clade.name_zh.as_deref(),
                Some(&clade.root_id.0),
                Some(&clade.substrate.0),
                Some(&clade.environment.0),
                Some(status),
                &clade.summary,
                &payload,
            )
            .await?;

            for gid in &clade.guild_ids {
                sqlx::query(
                    "INSERT OR IGNORE INTO entity_guilds (entity_id, guild_id) VALUES (?, ?)",
                )
                .bind(&clade.id.0)
                .bind(&gid.0)
                .execute(&mut *tx)
                .await?;
            }

            let title = clade.name_zh.as_deref().unwrap_or(&clade.name);
            let sub_zh = substrate_map
                .get(clade.substrate.0.as_str())
                .map_or("", |s| s.label_zh.as_str());
            let tags = format!(
                "L1 clade {} {} {} {} {} {} {}",
                clade.id.0,
                clade.root_id.0,
                clade.substrate.0,
                sub_zh,
                clade.environment.0,
                status,
                guild_tags_for(&clade.guild_ids, &guild_map)
            );
            insert_search_doc(
                &mut tx,
                &clade.id.0,
                "clade",
                title,
                &clade.name,
                &clade.summary,
                &tags,
            )
            .await?;
        }

        for comp in &bundle.composites {
            let payload = serde_json::to_string(comp)?;
            let status = epistemic_status_label(comp.epistemic());
            insert_entity_row(
                &mut tx,
                &comp.id().0,
                "composite",
                "L2",
                comp.name(),
                comp.name_zh(),
                None,
                None,
                None,
                Some(status),
                comp.summary(),
                &payload,
            )
            .await?;

            for gid in comp.guild_ids() {
                sqlx::query(
                    "INSERT OR IGNORE INTO entity_guilds (entity_id, guild_id) VALUES (?, ?)",
                )
                .bind(&comp.id().0)
                .bind(&gid.0)
                .execute(&mut *tx)
                .await?;
            }

            let title = comp.name_zh().unwrap_or(comp.name());
            let tags = format!(
                "L2 composite {} {} {} {}",
                comp.id().0,
                composite_kind_label(comp.kind()),
                status,
                guild_tags_for(comp.guild_ids(), &guild_map)
            );
            insert_search_doc(
                &mut tx,
                &comp.id().0,
                "composite",
                title,
                comp.name(),
                comp.summary(),
                &tags,
            )
            .await?;
        }

        for agent in &bundle.agents {
            let payload = serde_json::to_string(agent)?;
            sqlx::query(
                "INSERT INTO agents (id, name, name_zh, substrate, origin_clade_id, mechanism, payload_json) VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&agent.id.0)
            .bind(&agent.name)
            .bind(agent.name_zh.as_deref())
            .bind(&agent.substrate.0)
            .bind(agent.origin_clade_id.as_ref().map(|id| id.0.as_str()))
            .bind(&agent.mechanism)
            .bind(&payload)
            .execute(&mut *tx)
            .await?;
        }

        for cond in &bundle.conditions {
            let payload = serde_json::to_string(cond)?;
            let status = epistemic_status_label(&cond.epistemic);
            insert_entity_row(
                &mut tx,
                &cond.id.0,
                "condition",
                "L2",
                &cond.name,
                cond.name_zh.as_deref(),
                None,
                None,
                None,
                Some(status),
                &cond.summary,
                &payload,
            )
            .await?;

            for gid in &cond.guild_ids {
                sqlx::query(
                    "INSERT OR IGNORE INTO entity_guilds (entity_id, guild_id) VALUES (?, ?)",
                )
                .bind(&cond.id.0)
                .bind(&gid.0)
                .execute(&mut *tx)
                .await?;
            }

            let kind_extra = match &cond.kind {
                ConditionKind::AgentInducedState {
                    causal_agent_id, ..
                } => format!("AGENT_INDUCED_STATE {}", causal_agent_id.0),
                ConditionKind::PostSomaticMorph { .. } => "POST_SOMATIC_MORPH".to_owned(),
                ConditionKind::PhenotypicPlasticity { trigger, .. } => {
                    format!("PHENOTYPIC_PLASTICITY {trigger}")
                }
            };
            let title = cond.name_zh.as_deref().unwrap_or(&cond.name);
            let tags = format!(
                "L2 condition {} {} {} {}",
                cond.id.0,
                kind_extra,
                status,
                guild_tags_for(&cond.guild_ids, &guild_map)
            );
            insert_search_doc(
                &mut tx,
                &cond.id.0,
                "condition",
                title,
                &cond.name,
                &cond.summary,
                &tags,
            )
            .await?;
        }

        for appx in &bundle.appendices {
            let payload = serde_json::to_string(appx)?;
            let status = epistemic_status_label(&appx.epistemic);
            insert_entity_row(
                &mut tx,
                &appx.id.0,
                "appendix",
                "L2",
                &appx.name,
                appx.name_zh.as_deref(),
                None,
                Some(&appx.substrate.0),
                Some(&appx.environment.0),
                Some(status),
                &appx.summary,
                &payload,
            )
            .await?;

            let title = appx.name_zh.as_deref().unwrap_or(&appx.name);
            let sub_zh = substrate_map
                .get(appx.substrate.0.as_str())
                .map_or("", |s| s.label_zh.as_str());
            let tags = format!(
                "L2 appendix {} {} {} {} {} {}",
                appx.id.0,
                appendix_category_label(appx.category),
                appx.substrate.0,
                sub_zh,
                appx.environment.0,
                status
            );
            insert_search_doc(
                &mut tx,
                &appx.id.0,
                "appendix",
                title,
                &appx.name,
                &appx.summary,
                &tags,
            )
            .await?;
        }

        for edge in &bundle.edges {
            let payload = serde_json::to_string(edge)?;
            let (source_type, source_id) = match &edge.source {
                foo_core::EdgeSource::Clade(id) => ("Clade", id.0.as_str()),
                foo_core::EdgeSource::Root(id) => ("Root", id.0.as_str()),
                foo_core::EdgeSource::Composite(id) => ("Composite", id.0.as_str()),
            };
            let edge_type_str = serde_json::to_string(&edge.edge_type)?
                .trim_matches('"')
                .to_owned();
            let status = epistemic_status_label(&edge.epistemic);
            sqlx::query(
                "INSERT INTO edges (id, source_type, source_id, target_id, edge_type, is_backbone, weight, epistemic_status, payload_json) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&edge.id.0)
            .bind(source_type)
            .bind(source_id)
            .bind(&edge.target_id.0)
            .bind(&edge_type_str)
            .bind(i32::from(edge.edge_type.is_backbone()))
            .bind(edge.weight)
            .bind(status)
            .bind(&payload)
            .execute(&mut *tx)
            .await?;
        }

        for vern in &bundle.vernaculars {
            let payload = serde_json::to_string(vern)?;
            let grade = grade_label(vern.computed_phylogenetic_grade);
            let mrca_json = serde_json::to_string(&vern.mrca_clade_ids)?;
            sqlx::query(
                "INSERT INTO vernaculars (id, term, language_or_culture, computed_grade, mrca_json, payload_json) VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(&vern.id.0)
            .bind(&vern.term)
            .bind(&vern.language_or_culture)
            .bind(grade)
            .bind(&mrca_json)
            .bind(&payload)
            .execute(&mut *tx)
            .await?;

            let mut notes = Vec::new();
            for mapping in &vern.mappings {
                let (target_type, target_id) = match &mapping.target {
                    VernacularTargetRef::Clade(id) => ("Clade", id.0.as_str()),
                    VernacularTargetRef::Composite(id) => ("Composite", id.0.as_str()),
                    VernacularTargetRef::Condition(id) => ("Condition", id.0.as_str()),
                    VernacularTargetRef::Appendix(id) => ("Appendix", id.0.as_str()),
                };
                sqlx::query(
                    "INSERT INTO vernacular_mappings (vernacular_id, target_type, target_id, start_year, end_year, era_label, confidence, notes) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(&vern.id.0)
                .bind(target_type)
                .bind(target_id)
                .bind(mapping.era_span.start_year)
                .bind(mapping.era_span.end_year)
                .bind(&mapping.era_span.label)
                .bind(mapping.confidence)
                .bind(mapping.notes.as_deref())
                .execute(&mut *tx)
                .await?;
                if let Some(note) = &mapping.notes {
                    notes.push(note.as_str());
                }
            }

            let tags = format!("L4 vernacular term {} {}", vern.id.0, grade);
            insert_search_doc(
                &mut tx,
                &vern.id.0,
                "vernacular",
                &vern.term,
                &vern.language_or_culture,
                &notes.join(" "),
                &tags,
            )
            .await?;
        }

        tx.commit().await?;
        self.stats().await
    }

    /// Returns counts for every layer table in the SQLite index.
    pub async fn stats(&self) -> Result<IndexStats, DbError> {
        let schema_version: String =
            sqlx::query_scalar("SELECT value FROM metadata WHERE key = 'schema_version'")
                .fetch_optional(&self.pool)
                .await?
                .unwrap_or_default();

        let count_query = |sql: &'static str| sqlx::query(sql).fetch_one(&self.pool);
        Ok(IndexStats {
            schema_version,
            substrates: count_u64(&count_query("SELECT COUNT(*) FROM substrates").await?)?,
            environments: count_u64(&count_query("SELECT COUNT(*) FROM environments").await?)?,
            roots: count_u64(
                &count_query("SELECT COUNT(*) FROM entities WHERE kind = 'root'").await?,
            )?,
            clades: count_u64(
                &count_query("SELECT COUNT(*) FROM entities WHERE kind = 'clade'").await?,
            )?,
            edges: count_u64(&count_query("SELECT COUNT(*) FROM edges").await?)?,
            composites: count_u64(
                &count_query("SELECT COUNT(*) FROM entities WHERE kind = 'composite'").await?,
            )?,
            agents: count_u64(&count_query("SELECT COUNT(*) FROM agents").await?)?,
            conditions: count_u64(
                &count_query("SELECT COUNT(*) FROM entities WHERE kind = 'condition'").await?,
            )?,
            appendices: count_u64(
                &count_query("SELECT COUNT(*) FROM entities WHERE kind = 'appendix'").await?,
            )?,
            guilds: count_u64(&count_query("SELECT COUNT(*) FROM guilds").await?)?,
            evidence: count_u64(&count_query("SELECT COUNT(*) FROM evidence").await?)?,
            vernaculars: count_u64(&count_query("SELECT COUNT(*) FROM vernaculars").await?)?,
            fts_documents: count_u64(&count_query("SELECT COUNT(*) FROM search_docs").await?)?,
        })
    }

    /// Loads the stored canonical [`ResolvedBundle`] snapshot from `metadata`.
    pub async fn load_bundle(&self) -> Result<ResolvedBundle, DbError> {
        let json: String =
            sqlx::query_scalar("SELECT value FROM metadata WHERE key = 'bundle_json'")
                .fetch_optional(&self.pool)
                .await?
                .ok_or_else(|| {
                    DbError::InvalidBundle("metadata.bundle_json not found".to_owned())
                })?;
        Ok(serde_json::from_str(&json)?)
    }

    /// Queries L1/L2 entities with orthogonal L0/L3/epistemic filters.
    pub async fn list_entities(
        &self,
        filter: &EntityFilter,
    ) -> Result<Vec<EntitySummary>, DbError> {
        let mut qb = QueryBuilder::<Sqlite>::new(
            "SELECT DISTINCT e.id, e.kind, e.layer, e.name, e.name_zh, e.root_id, e.substrate, e.environment, e.epistemic_status, e.summary FROM entities e",
        );
        if filter.guild_id.is_some() {
            qb.push(" INNER JOIN entity_guilds eg ON eg.entity_id = e.id");
        }
        qb.push(" WHERE 1=1");

        if let Some(kind) = filter.kind.as_deref().filter(|s| !s.is_empty()) {
            qb.push(" AND e.kind = ").push_bind(kind.to_lowercase());
        }
        if let Some(root_id) = filter.root_id.as_deref().filter(|s| !s.is_empty()) {
            qb.push(" AND e.root_id = ").push_bind(root_id);
        }
        if let Some(substrate) = filter.substrate.as_deref().filter(|s| !s.is_empty()) {
            qb.push(" AND e.substrate = ").push_bind(substrate);
        }
        if let Some(environment) = filter.environment.as_deref().filter(|s| !s.is_empty()) {
            qb.push(" AND e.environment = ").push_bind(environment);
        }
        if let Some(guild_id) = filter.guild_id.as_deref().filter(|s| !s.is_empty()) {
            qb.push(" AND eg.guild_id = ").push_bind(guild_id);
        }
        if let Some(status) = filter.epistemic_status.as_deref().filter(|s| !s.is_empty()) {
            qb.push(" AND e.epistemic_status = ")
                .push_bind(status.to_uppercase());
        }

        let limit = i64::from(filter.limit.unwrap_or(100).clamp(1, 500));
        let offset = i64::from(filter.offset.unwrap_or(0));
        qb.push(" ORDER BY e.id ASC LIMIT ")
            .push_bind(limit)
            .push(" OFFSET ")
            .push_bind(offset);

        let rows = qb.build().fetch_all(&self.pool).await?;
        let mut results = Vec::with_capacity(rows.len());
        for row in &rows {
            results.push(row_to_summary(row)?);
        }
        Ok(results)
    }

    /// Retrieves full details, incident edges, guild IDs, and reverse vernacular links for an L1/L2 entity.
    pub async fn get_entity(&self, id: &str) -> Result<Option<EntityDetail>, DbError> {
        let row = sqlx::query(
            "SELECT id, kind, layer, name, name_zh, root_id, substrate, environment, epistemic_status, summary, payload_json FROM entities WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        let summary = row_to_summary(&row)?;
        let payload_json: String = row.try_get("payload_json")?;
        let payload: serde_json::Value = serde_json::from_str(&payload_json)?;

        let guild_ids: Vec<String> = sqlx::query_scalar(
            "SELECT guild_id FROM entity_guilds WHERE entity_id = ? ORDER BY guild_id ASC",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?;

        let outgoing_raw: Vec<String> = sqlx::query_scalar(
            "SELECT payload_json FROM edges WHERE source_id = ? ORDER BY id ASC",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?;
        let mut outgoing_edges = Vec::with_capacity(outgoing_raw.len());
        for raw in outgoing_raw {
            outgoing_edges.push(serde_json::from_str(&raw)?);
        }

        let incoming_raw: Vec<String> = sqlx::query_scalar(
            "SELECT payload_json FROM edges WHERE target_id = ? ORDER BY id ASC",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?;
        let mut incoming_edges = Vec::with_capacity(incoming_raw.len());
        for raw in incoming_raw {
            incoming_edges.push(serde_json::from_str(&raw)?);
        }

        let mapped_rows = sqlx::query(
            "SELECT DISTINCT v.id, v.term, v.language_or_culture, v.computed_grade FROM vernaculars v INNER JOIN vernacular_mappings m ON m.vernacular_id = v.id WHERE m.target_id = ? ORDER BY v.id ASC",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?;
        let mut mapped_vernaculars = Vec::with_capacity(mapped_rows.len());
        for vrow in &mapped_rows {
            mapped_vernaculars.push(VernacularSummary {
                id: vrow.try_get("id")?,
                term: vrow.try_get("term")?,
                language_or_culture: vrow.try_get("language_or_culture")?,
                computed_grade: vrow.try_get("computed_grade")?,
            });
        }

        Ok(Some(EntityDetail {
            summary,
            payload,
            guild_ids,
            outgoing_edges,
            incoming_edges,
            mapped_vernaculars,
        }))
    }

    /// Lists all resolved vernacular records, optionally filtered by phylogenetic grade.
    pub async fn list_vernaculars(
        &self,
        grade: Option<&str>,
    ) -> Result<Vec<ResolvedVernacular>, DbError> {
        let payloads: Vec<String> =
            match grade.filter(|s| !s.is_empty()) {
                Some(g) => sqlx::query_scalar(
                    "SELECT payload_json FROM vernaculars WHERE computed_grade = ? ORDER BY id ASC",
                )
                .bind(g.to_uppercase())
                .fetch_all(&self.pool)
                .await?,
                None => {
                    sqlx::query_scalar("SELECT payload_json FROM vernaculars ORDER BY id ASC")
                        .fetch_all(&self.pool)
                        .await?
                }
            };
        let mut out = Vec::with_capacity(payloads.len());
        for raw in payloads {
            out.push(serde_json::from_str(&raw)?);
        }
        Ok(out)
    }

    /// Lists all L0 substrate registry entries.
    pub async fn list_substrates(&self) -> Result<Vec<SubstrateEntry>, DbError> {
        let payloads: Vec<String> =
            sqlx::query_scalar("SELECT payload_json FROM substrates ORDER BY code ASC")
                .fetch_all(&self.pool)
                .await?;
        payloads
            .into_iter()
            .map(|raw| Ok(serde_json::from_str(&raw)?))
            .collect()
    }

    /// Lists all L0 plane environment entries.
    pub async fn list_environments(&self) -> Result<Vec<PlaneEnvironmentEntry>, DbError> {
        let payloads: Vec<String> =
            sqlx::query_scalar("SELECT payload_json FROM environments ORDER BY code ASC")
                .fetch_all(&self.pool)
                .await?;
        payloads
            .into_iter()
            .map(|raw| Ok(serde_json::from_str(&raw)?))
            .collect()
    }

    /// Lists all L3 ecological guild tags.
    pub async fn list_guilds(&self) -> Result<Vec<EcologicalGuild>, DbError> {
        let payloads: Vec<String> =
            sqlx::query_scalar("SELECT payload_json FROM guilds ORDER BY id ASC")
                .fetch_all(&self.pool)
                .await?;
        payloads
            .into_iter()
            .map(|raw| Ok(serde_json::from_str(&raw)?))
            .collect()
    }

    /// Lists all L4 historical/observational evidence records.
    pub async fn list_evidence(&self) -> Result<Vec<EvidenceRecord>, DbError> {
        let payloads: Vec<String> =
            sqlx::query_scalar("SELECT payload_json FROM evidence ORDER BY id ASC")
                .fetch_all(&self.pool)
                .await?;
        payloads
            .into_iter()
            .map(|raw| Ok(serde_json::from_str(&raw)?))
            .collect()
    }

    /// Performs ranked FTS5 search (`unicode61 remove_diacritics 2`) combined with
    /// substring fallback for exact punctuated IDs and short CJK tokens.
    pub async fn search(
        &self,
        query: &str,
        kind: Option<&str>,
        limit: u32,
    ) -> Result<Vec<SearchHit>, DbError> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let max_hits = usize::try_from(limit.clamp(1, 100)).unwrap_or(20);
        let kind_filter = kind
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_lowercase);

        let mut seen = HashSet::new();
        let mut hits = Vec::new();

        // 1. Primary FTS5 BM25 search (handles diacritics and stemmed/prefix tokens).
        if let Some(fts_expr) = build_fts_query(trimmed) {
            let mut qb = QueryBuilder::<Sqlite>::new(
                "SELECT entity_id, kind, title, subtitle, body, bm25(search_fts) AS rank FROM search_fts WHERE search_fts MATCH ",
            );
            qb.push_bind(fts_expr);
            if let Some(k) = kind_filter.as_deref() {
                qb.push(" AND kind = ").push_bind(k);
            }
            qb.push(" ORDER BY rank ASC LIMIT ")
                .push_bind(i64::try_from(max_hits).unwrap_or(20));

            // Gracefully ignore FTS5 syntax errors on unusual punctuation and rely on LIKE fallback.
            if let Ok(rows) = qb.build().fetch_all(&self.pool).await {
                for row in &rows {
                    let id: String = row.try_get("entity_id")?;
                    if seen.insert(id.clone()) {
                        let body: String = row.try_get("body")?;
                        let raw_rank: f64 = row.try_get("rank")?;
                        hits.push(SearchHit {
                            id,
                            kind: row.try_get("kind")?,
                            title: row.try_get("title")?,
                            subtitle: row.try_get("subtitle")?,
                            snippet: truncate_snippet(&body, 140),
                            score: -raw_rank,
                        });
                    }
                }
            }
        }

        // 2. Substring fallback covering exact punctuated IDs and 1-2 char CJK terms.
        if hits.len() < max_hits {
            let tokens: Vec<String> = trimmed
                .split_whitespace()
                .map(str::to_lowercase)
                .filter(|t| !t.is_empty())
                .collect();
            if !tokens.is_empty() {
                let mut qb = QueryBuilder::<Sqlite>::new(
                    "SELECT entity_id, kind, title, subtitle, body FROM search_docs WHERE 1=1",
                );
                if let Some(k) = kind_filter.as_deref() {
                    qb.push(" AND kind = ").push_bind(k);
                }
                for tok in &tokens {
                    let pattern = format!("%{tok}%");
                    qb.push(
                        " AND lower(entity_id || ' ' || title || ' ' || subtitle || ' ' || body || ' ' || tags) LIKE ",
                    )
                    .push_bind(pattern);
                }
                qb.push(" ORDER BY entity_id ASC LIMIT ")
                    .push_bind(i64::try_from(max_hits * 2).unwrap_or(40));

                let rows = qb.build().fetch_all(&self.pool).await?;
                for row in &rows {
                    if hits.len() >= max_hits {
                        break;
                    }
                    let id: String = row.try_get("entity_id")?;
                    if seen.insert(id.clone()) {
                        let body: String = row.try_get("body")?;
                        let exact_bonus = if id.eq_ignore_ascii_case(trimmed) {
                            10.0
                        } else {
                            0.5
                        };
                        hits.push(SearchHit {
                            id,
                            kind: row.try_get("kind")?,
                            title: row.try_get("title")?,
                            subtitle: row.try_get("subtitle")?,
                            snippet: truncate_snippet(&body, 140),
                            score: exact_bonus,
                        });
                    }
                }
            }
        }

        Ok(hits)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use foo_core::{FooDocument, SCHEMA_VERSION};
    use foo_graph::validate_and_resolve;
    use walkdir::WalkDir;

    use super::*;

    fn load_repo_bundle() -> ResolvedBundle {
        let data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let mut files = Vec::new();
        for entry in WalkDir::new(&data_dir) {
            let entry = entry.expect("walk data/");
            if entry.file_type().is_file()
                && entry
                    .path()
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("toml"))
            {
                files.push(entry.into_path());
            }
        }
        files.sort();
        let mut merged = FooDocument::empty();
        for path in files {
            let text = fs::read_to_string(&path).expect("read toml");
            let doc: FooDocument = toml::from_str(&text).expect("parse toml");
            assert_eq!(doc.schema_version, SCHEMA_VERSION);
            merged.extend_from(doc);
        }
        validate_and_resolve(&merged).expect("validate repo corpus")
    }

    #[tokio::test]
    async fn rebuild_is_idempotent_and_supports_fts5_cjk_and_filters() {
        let bundle = load_repo_bundle();
        let db = FooDatabase::open_in_memory().await.expect("open memory db");

        let stats1 = db
            .rebuild_from_bundle(&bundle)
            .await
            .expect("first rebuild");
        let stats2 = db
            .rebuild_from_bundle(&bundle)
            .await
            .expect("second rebuild");
        assert_eq!(stats1, stats2);
        assert_eq!(stats1.roots, 8);
        assert_eq!(stats1.clades, 26);
        assert_eq!(stats1.edges, 33);
        assert_eq!(stats1.composites, 6);
        assert_eq!(stats1.agents, 2);
        assert_eq!(stats1.conditions, 5);
        assert_eq!(stats1.appendices, 7);
        assert_eq!(stats1.guilds, 11);
        assert_eq!(stats1.evidence, 17);
        assert_eq!(stats1.vernaculars, 14);

        // Diacritic-insensitive FTS5 lookup.
        let sidhe = db.search("sidhe", None, 20).await.expect("search sidhe");
        let sidhe_ids: HashSet<&str> = sidhe.iter().map(|h| h.id.as_str()).collect();
        assert!(sidhe_ids.contains("FOO-CL-000010"), "got {sidhe_ids:?}");
        assert!(sidhe_ids.contains("FOO-VN-000005"), "got {sidhe_ids:?}");

        // Short CJK queries via fallback substring search.
        for (term, expected_id) in [
            ("狐妖", "FOO-VN-000008"),
            ("龍", "FOO-VN-000001"),
            ("狼化", "FOO-CD-000003"),
        ] {
            let hits = db.search(term, None, 20).await.expect("search cjk");
            assert!(
                hits.iter().any(|h| h.id == expected_id),
                "query '{term}' missing '{expected_id}': {hits:?}"
            );
        }

        // Punctuated ID and substrate/apostrophe queries.
        for (term, expected_id) in [
            ("FOO-AP-000004", "FOO-AP-000004"),
            ("SUB:NBY.HDP", "SUB:NBY.HDP"),
            ("R'lyeh", "FOO-CL-000008"),
        ] {
            let hits = db.search(term, None, 20).await.expect("search id");
            assert!(
                hits.iter().any(|h| h.id == expected_id),
                "query '{term}' missing '{expected_id}': {hits:?}"
            );
        }

        // Orthogonal entity filters.
        let subspace_clades = db
            .list_entities(&EntityFilter {
                kind: Some("clade".to_owned()),
                substrate: Some("SUB:NBY.HDP".to_owned()),
                ..Default::default()
            })
            .await
            .expect("filter subspace clades");
        assert_eq!(subspace_clades.len(), 4);

        let guild_items = db
            .list_entities(&EntityFilter {
                guild_id: Some("FOO-GD-000007".to_owned()),
                ..Default::default()
            })
            .await
            .expect("filter by guild");
        assert!(guild_items.len() >= 4);

        // Reverse edge & vernacular resolution on hybrid clade.
        let detail = db
            .get_entity("FOO-CL-000012")
            .await
            .expect("get entity")
            .expect("exists");
        assert_eq!(detail.incoming_edges.len(), 2);
        assert!(
            detail
                .incoming_edges
                .iter()
                .all(|e| e.edge_type == foo_core::EdgeType::HybridOrigin)
        );
        let dragon_detail = db
            .get_entity("FOO-CL-000005")
            .await
            .expect("get dragon clade")
            .expect("exists");
        assert!(
            dragon_detail
                .mapped_vernaculars
                .iter()
                .any(|v| v.id == "FOO-VN-000001")
        );
    }

    #[tokio::test]
    async fn readonly_open_works_without_wal_sidecars() {
        let bundle = load_repo_bundle();
        let unique = format!(
            "foo-db-ro-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("system clock")
                .as_nanos()
        );
        let tmp_dir = std::env::temp_dir().join(unique);
        let db_path = tmp_dir.join("foo-index.sqlite");
        let wal_path = std::path::PathBuf::from(format!("{}-wal", db_path.display()));
        let shm_path = std::path::PathBuf::from(format!("{}-shm", db_path.display()));

        let writer = FooDatabase::open_file(&db_path, true)
            .await
            .expect("open writable sqlite index");
        writer
            .rebuild_from_bundle(&bundle)
            .await
            .expect("rebuild file index");
        writer.pool.close().await;

        assert!(db_path.exists());
        assert!(!wal_path.exists(), "unexpected WAL sidecar at {wal_path:?}");
        assert!(!shm_path.exists(), "unexpected SHM sidecar at {shm_path:?}");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&db_path, fs::Permissions::from_mode(0o444))
                .expect("chmod db read-only");
            fs::set_permissions(&tmp_dir, fs::Permissions::from_mode(0o555))
                .expect("chmod dir read-only");
        }

        let reader_result = async {
            let reader = FooDatabase::open_file(&db_path, false).await?;
            let stats = reader.stats().await?;
            let hits = reader.search("Quetzalcoatl", None, 10).await?;
            reader.pool.close().await;
            Ok::<_, DbError>((stats, hits))
        }
        .await;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&tmp_dir, fs::Permissions::from_mode(0o755));
            let _ = fs::set_permissions(&db_path, fs::Permissions::from_mode(0o644));
        }
        let _ = fs::remove_dir_all(&tmp_dir);

        let (stats, hits) = reader_result.expect("read-only open and search should succeed");
        assert_eq!(stats.clades, 26);
        assert!(
            hits.iter().any(|h| h.id == "FOO-CP-000006"),
            "expected FOO-CP-000006 in {hits:?}"
        );
    }
}
