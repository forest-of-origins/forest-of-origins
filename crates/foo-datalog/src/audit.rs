//! Deterministic 4-engine `SHA-256` projection audit and tamper-evident
//! append-only `NomenclaturalEvent` ledger (`JSONL`).

use std::collections::BTreeMap;

use foo_core::ResolvedBundle;
use foo_graph::FooGraph;
use foo_rdf::{FooRdfStore, RdfExportFormat, serialize_bundle, serialize_tbox};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::DatalogError;
use crate::engine::FooDatalogEngine;

/// Returns the lowercase hexadecimal `SHA-256` digest of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    hex::encode(digest)
}

/// Computes the canonical `SHA-256` digest of a [`ResolvedBundle`].
pub fn canonical_bundle_sha256(bundle: &ResolvedBundle) -> Result<String, DatalogError> {
    let mut json = serde_json::to_string_pretty(bundle)?;
    json.push('\n');
    Ok(sha256_hex(json.as_bytes()))
}

/// Canonical `SHA-256` digests spanning all `FOO-Spec` projections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectionDigests {
    pub canonical_bundle_sha256: String,
    pub tbox_ontology_sha256: String,
    pub rdf_ntriples_sha256: String,
    pub datalog_closure_sha256: String,
}

/// Verification result for a single projection engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineParityCheck {
    pub engine: String,
    pub passed: bool,
    pub detail: String,
}

/// Event kind recorded in the append-only [`NomenclaturalLedger`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum NomenclaturalEventKind {
    CorpusProjectionVerified,
    ProjectionAuditPassed,
}

/// Tamper-evident `SHA-256` hash-chained ledger entry (`RFC 0002` §3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NomenclaturalEvent {
    pub seq: u64,
    pub prev_event_hash: String,
    pub event_kind: NomenclaturalEventKind,
    pub schema_version: String,
    pub bundle_sha256: String,
    pub rdf_sha256: String,
    pub datalog_sha256: String,
    pub summary: String,
    pub event_hash: String,
}

impl NomenclaturalEvent {
    /// Constructs a new event and computes its canonical `event_hash`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        seq: u64,
        prev_event_hash: String,
        event_kind: NomenclaturalEventKind,
        schema_version: String,
        bundle_sha256: String,
        rdf_sha256: String,
        datalog_sha256: String,
        summary: String,
    ) -> Result<Self, DatalogError> {
        let mut event = Self {
            seq,
            prev_event_hash,
            event_kind,
            schema_version,
            bundle_sha256,
            rdf_sha256,
            datalog_sha256,
            summary,
            event_hash: String::new(),
        };
        event.event_hash = event.compute_hash()?;
        Ok(event)
    }

    fn compute_hash(&self) -> Result<String, DatalogError> {
        #[derive(Serialize)]
        struct CanonicalPayload<'a> {
            seq: u64,
            prev_event_hash: &'a str,
            event_kind: NomenclaturalEventKind,
            schema_version: &'a str,
            bundle_sha256: &'a str,
            rdf_sha256: &'a str,
            datalog_sha256: &'a str,
            summary: &'a str,
        }

        let payload = CanonicalPayload {
            seq: self.seq,
            prev_event_hash: &self.prev_event_hash,
            event_kind: self.event_kind,
            schema_version: &self.schema_version,
            bundle_sha256: &self.bundle_sha256,
            rdf_sha256: &self.rdf_sha256,
            datalog_sha256: &self.datalog_sha256,
            summary: &self.summary,
        };
        let bytes = serde_json::to_vec(&payload)?;
        Ok(sha256_hex(&bytes))
    }

    /// Verifies that `event_hash` matches the recomputed canonical digest.
    pub fn verify_hash(&self) -> Result<(), DatalogError> {
        let expected = self.compute_hash()?;
        if self.event_hash != expected {
            return Err(DatalogError::LedgerIntegrity {
                seq: self.seq,
                detail: format!(
                    "event_hash mismatch: expected '{expected}', found '{}'",
                    self.event_hash
                ),
            });
        }
        Ok(())
    }
}

/// Append-only, hash-chained `JSONL` ledger of [`NomenclaturalEvent`] records.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NomenclaturalLedger {
    pub events: Vec<NomenclaturalEvent>,
}

impl NomenclaturalLedger {
    /// Parses a ledger from `JSONL` text (ignoring blank lines) and verifies chain integrity.
    pub fn from_jsonl(content: &str) -> Result<Self, DatalogError> {
        let mut events = Vec::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let event: NomenclaturalEvent = serde_json::from_str(trimmed)?;
            events.push(event);
        }
        let ledger = Self { events };
        ledger.verify_chain()?;
        Ok(ledger)
    }

    /// Serializes all events as newline-delimited JSON (`JSONL`).
    pub fn to_jsonl(&self) -> Result<String, DatalogError> {
        let mut out = String::new();
        for event in &self.events {
            out.push_str(&serde_json::to_string(event)?);
            out.push('\n');
        }
        Ok(out)
    }

    /// Appends a new hash-chained event derived from `digests` and verifies the chain.
    pub fn append_event(
        &mut self,
        event_kind: NomenclaturalEventKind,
        schema_version: &str,
        digests: &ProjectionDigests,
        summary: String,
    ) -> Result<&NomenclaturalEvent, DatalogError> {
        let (seq, prev_hash) = match self.events.last() {
            Some(prev) => (prev.seq + 1, prev.event_hash.clone()),
            None => (1, "GENESIS".to_owned()),
        };
        let event = NomenclaturalEvent::new(
            seq,
            prev_hash,
            event_kind,
            schema_version.to_owned(),
            digests.canonical_bundle_sha256.clone(),
            digests.rdf_ntriples_sha256.clone(),
            digests.datalog_closure_sha256.clone(),
            summary,
        )?;
        self.events.push(event);
        self.verify_chain()?;
        self.events
            .last()
            .ok_or_else(|| DatalogError::LedgerIntegrity {
                seq,
                detail: "ledger unexpectedly empty after append".to_owned(),
            })
    }

    /// Verifies monotonic 1-based sequence numbers, `GENESIS` anchor, hash linkage, and digests.
    pub fn verify_chain(&self) -> Result<(), DatalogError> {
        let mut expected_prev = "GENESIS";
        for (idx, event) in self.events.iter().enumerate() {
            let expected_seq = u64::try_from(idx + 1).unwrap_or(u64::MAX);
            if event.seq != expected_seq {
                return Err(DatalogError::LedgerIntegrity {
                    seq: event.seq,
                    detail: format!("expected sequence {expected_seq}, found {}", event.seq),
                });
            }
            if event.prev_event_hash != expected_prev {
                return Err(DatalogError::LedgerIntegrity {
                    seq: event.seq,
                    detail: format!(
                        "broken prev_event_hash link: expected '{expected_prev}', found '{}'",
                        event.prev_event_hash
                    ),
                });
            }
            event.verify_hash()?;
            expected_prev = &event.event_hash;
        }
        Ok(())
    }
}

/// Complete 4-engine projection audit report anchored by a genesis [`NomenclaturalEvent`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectionAuditReport {
    pub schema_version: String,
    pub digests: ProjectionDigests,
    pub entity_counts: BTreeMap<String, usize>,
    pub rdf_triples: usize,
    pub rdf_invariants_passed: usize,
    pub datalog_invariants_passed: usize,
    pub engine_checks: Vec<EngineParityCheck>,
    pub audit_event: NomenclaturalEvent,
}

/// Audits consistency across `petgraph` (`foo-graph`), optional `SQLite` (`foo-db`),
/// `Oxigraph` RDF (`foo-rdf`), and `Ascent` `Datalog` (`foo-datalog`).
pub fn run_projection_audit(
    bundle: &ResolvedBundle,
    graph: &FooGraph,
    rdf: &FooRdfStore,
    datalog: &FooDatalogEngine,
    sqlite_bundle_sha256: Option<&str>,
) -> Result<ProjectionAuditReport, DatalogError> {
    let canonical_bundle_sha = canonical_bundle_sha256(bundle)?;
    let tbox_ttl = serialize_tbox(RdfExportFormat::Turtle)?;
    let tbox_ontology_sha = sha256_hex(tbox_ttl.as_bytes());
    let nt = serialize_bundle(bundle, RdfExportFormat::NTriples, true)?;
    let rdf_ntriples_sha = sha256_hex(nt.as_bytes());
    let datalog_json = datalog.canonical_closure_json()?;
    let datalog_closure_sha = sha256_hex(datalog_json.as_bytes());

    let rdf_report = rdf.verify_ontology_invariants(bundle)?;
    datalog.verify_graph_parity(graph)?;

    let mut engine_checks = vec![
        EngineParityCheck {
            engine: "foo-graph (petgraph) <-> foo-datalog (Ascent)".to_owned(),
            passed: true,
            detail: format!(
                "100% backbone ancestor parity across {} clades",
                bundle.clades.len()
            ),
        },
        EngineParityCheck {
            engine: "foo-rdf (Oxigraph SPARQL)".to_owned(),
            passed: true,
            detail: format!(
                "{} triples, {} declarative SPARQL invariants passed",
                rdf_report.triple_count, rdf_report.checks_passed
            ),
        },
        EngineParityCheck {
            engine: "foo-datalog (Ascent Datalog)".to_owned(),
            passed: true,
            detail: format!(
                "{} declarative Datalog invariants passed ({} reticulate pairs)",
                datalog.report().invariants.checks_passed,
                datalog.report().invariants.reticulate_pairs
            ),
        },
    ];

    if let Some(sqlite_sha) = sqlite_bundle_sha256 {
        if sqlite_sha != canonical_bundle_sha {
            return Err(DatalogError::AuditParityMismatch {
                engine: "foo-db (SQLite FTS5)".to_owned(),
                expected: canonical_bundle_sha,
                found: sqlite_sha.to_owned(),
            });
        }
        engine_checks.push(EngineParityCheck {
            engine: "foo-db (SQLite FTS5)".to_owned(),
            passed: true,
            detail: "round-tripped ResolvedBundle SHA-256 matches SSOT".to_owned(),
        });
    }

    let mut entity_counts = BTreeMap::new();
    entity_counts.insert("agents".to_owned(), bundle.agents.len());
    entity_counts.insert("appendices".to_owned(), bundle.appendices.len());
    entity_counts.insert("clades".to_owned(), bundle.clades.len());
    entity_counts.insert("composites".to_owned(), bundle.composites.len());
    entity_counts.insert("conditions".to_owned(), bundle.conditions.len());
    entity_counts.insert("edges".to_owned(), bundle.edges.len());
    entity_counts.insert("environments".to_owned(), bundle.environments.len());
    entity_counts.insert("evidence".to_owned(), bundle.evidence.len());
    entity_counts.insert("guilds".to_owned(), bundle.guilds.len());
    entity_counts.insert("roots".to_owned(), bundle.roots.len());
    entity_counts.insert("substrates".to_owned(), bundle.substrates.len());
    entity_counts.insert("vernaculars".to_owned(), bundle.vernaculars.len());

    let digests = ProjectionDigests {
        canonical_bundle_sha256: canonical_bundle_sha,
        tbox_ontology_sha256: tbox_ontology_sha,
        rdf_ntriples_sha256: rdf_ntriples_sha,
        datalog_closure_sha256: datalog_closure_sha,
    };

    let summary = format!(
        "Verified {} roots, {} clades, {} edges, {} triples across {} engine checks",
        bundle.roots.len(),
        bundle.clades.len(),
        bundle.edges.len(),
        rdf_report.triple_count,
        engine_checks.len()
    );
    let audit_event = NomenclaturalEvent::new(
        1,
        "GENESIS".to_owned(),
        NomenclaturalEventKind::ProjectionAuditPassed,
        bundle.schema_version.clone(),
        digests.canonical_bundle_sha256.clone(),
        digests.rdf_ntriples_sha256.clone(),
        digests.datalog_closure_sha256.clone(),
        summary,
    )?;

    Ok(ProjectionAuditReport {
        schema_version: bundle.schema_version.clone(),
        digests,
        entity_counts,
        rdf_triples: rdf_report.triple_count,
        rdf_invariants_passed: rdf_report.checks_passed,
        datalog_invariants_passed: datalog.report().invariants.checks_passed,
        engine_checks,
        audit_event,
    })
}
