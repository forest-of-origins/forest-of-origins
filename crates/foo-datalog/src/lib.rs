//! Pure-Rust `Ascent` `Datalog` reticulate reasoning engine and 4-engine `SHA-256`
//! projection audit for `FOO-Spec` (`RFC 0002`).

mod audit;
mod engine;
mod rules;

use thiserror::Error;

pub use audit::{
    EngineParityCheck, NomenclaturalEvent, NomenclaturalEventKind, NomenclaturalLedger,
    ProjectionAuditReport, ProjectionDigests, canonical_bundle_sha256, run_projection_audit,
    sha256_hex,
};
pub use engine::{
    BackboneAncestor, DatalogInferenceReport, DatalogInvariantReport, DependencyClosure,
    FooDatalogEngine, HybridParent, ReticulateAncestor, ReticulateAncestryProfile,
    ReticulatePathSummary, RootContribution, RootInfluenceSummary,
};

/// Errors raised by `foo-datalog` inference, parity checks, or audit verification.
#[derive(Debug, Error)]
pub enum DatalogError {
    #[error("symbol table exceeded u32 capacity: {0}")]
    SymbolOverflow(usize),
    #[error("Datalog invariant violation [{rule}]: {detail}")]
    InvariantViolation { rule: String, detail: String },
    #[error(
        "backbone parity mismatch on clade '{clade_id}': datalog={datalog_count}, graph={graph_count}"
    )]
    ParityMismatch {
        clade_id: String,
        datalog_count: usize,
        graph_count: usize,
    },
    #[error("projection audit mismatch for {engine}: expected '{expected}', found '{found}'")]
    AuditParityMismatch {
        engine: String,
        expected: String,
        found: String,
    },
    #[error("nomenclatural ledger integrity error at seq {seq}: {detail}")]
    LedgerIntegrity { seq: u64, detail: String },
    #[error("RDF projection error during audit: {0}")]
    Rdf(#[from] foo_rdf::RdfError),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use foo_core::{
        CladeId, EdgeId, EdgeSource, EdgeType, EpistemicProfile, FooDocument, PhylogeneticEdge,
        ResolvedBundle, SCHEMA_VERSION,
    };
    use foo_db::FooDatabase;
    use foo_graph::{FooGraph, validate_and_resolve};
    use foo_rdf::FooRdfStore;
    use walkdir::WalkDir;

    use super::*;

    fn load_corpus() -> (FooDocument, ResolvedBundle) {
        let data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let mut files = Vec::new();
        for entry in WalkDir::new(&data_dir) {
            let entry = entry.expect("walk data dir");
            if entry.file_type().is_file()
                && entry
                    .path()
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("toml"))
            {
                files.push(entry.into_path());
            }
        }
        files.sort();
        let mut merged = FooDocument::empty();
        for path in files {
            let content = fs::read_to_string(&path).expect("read TOML");
            let doc: FooDocument = toml::from_str(&content).expect("parse TOML");
            assert_eq!(doc.schema_version, SCHEMA_VERSION);
            merged.extend_from(doc);
        }
        let bundle = validate_and_resolve(&merged).expect("validate corpus");
        (merged, bundle)
    }

    #[test]
    fn multi_hop_reticulate_hybrid_and_dependency_reasoning() {
        let (doc, bundle) = load_corpus();
        let graph = FooGraph::from_document(&doc).expect("build FooGraph");
        let engine = FooDatalogEngine::from_bundle(&bundle).expect("run Ascent Datalog");
        engine
            .verify_graph_parity(&graph)
            .expect("100% backbone parity with petgraph");

        // FOO-CL-000015 (Kitsune memetic archetype):
        //   shortest from FOO-CL-000001 is 2 hops via FOO-CL-000014 (strength 0.45)
        //   strongest from FOO-CL-000001 is 3 hops via FOO-CL-000002 -> FOO-CL-000007 (strength 0.56)
        let kitsune = engine
            .clade_ancestry("FOO-CL-000015")
            .expect("FOO-CL-000015 profile");
        let from_terra_stem = kitsune
            .reticulate_ancestors
            .iter()
            .find(|a| a.source_clade_id == "FOO-CL-000001")
            .expect("multi-hop ancestor FOO-CL-000001");
        assert_eq!(from_terra_stem.min_hops, 2);
        assert!((from_terra_stem.max_strength - 0.56).abs() < 1e-6);
        assert!(from_terra_stem.cross_root);

        let root_sum: f64 = kitsune
            .contributing_roots
            .iter()
            .map(|r| r.normalized_weight)
            .sum();
        assert!((root_sum - 1.0).abs() < 1e-5);

        // Diamond hybrid clade FOO-CL-000012
        let hybrid = engine
            .clade_ancestry("FOO-CL-000012")
            .expect("FOO-CL-000012 profile");
        assert_eq!(hybrid.hybrid_parents.len(), 2);
        for parent in &hybrid.hybrid_parents {
            assert!((parent.normalized_weight - 0.5).abs() < 1e-6);
        }
        assert!(
            engine
                .report()
                .hybrid_clades
                .contains(&"FOO-CL-000012".to_owned())
        );
        assert!(
            engine
                .report()
                .hybrid_clades
                .contains(&"FOO-CL-000026".to_owned())
        );
        let monsoon_hybrid = engine
            .clade_ancestry("FOO-CL-000026")
            .expect("FOO-CL-000026 profile");
        assert_eq!(monsoon_hybrid.hybrid_parents.len(), 2);
        for parent in &monsoon_hybrid.hybrid_parents {
            assert!((parent.normalized_weight - 0.5).abs() < 1e-6);
        }

        // Cross-origin composite dependencies
        let find_dep = |id: &str| {
            engine
                .dependencies()
                .iter()
                .find(|d| d.entity_id == id)
                .unwrap_or_else(|| panic!("missing dep {id}"))
        };
        let cp1 = find_dep("FOO-CP-000001");
        assert!(cp1.has_appendix_component);
        let cp2 = find_dep("FOO-CP-000002");
        assert!(cp2.is_cross_origin);
        assert!(cp2.reticulate_coupled);
        let cp3 = find_dep("FOO-CP-000003");
        assert!(cp3.has_appendix_component);
        let cp4 = find_dep("FOO-CP-000004");
        assert!(cp4.is_cross_origin);
        assert!(cp4.reticulate_coupled);
        let cp6 = find_dep("FOO-CP-000006");
        assert!(cp6.is_cross_origin);
        assert!(cp6.reticulate_coupled);
    }

    #[test]
    fn mutual_hgt_cycle_terminates_monotonically() {
        let (_, mut bundle) = load_corpus();
        let resolved = EpistemicProfile::Resolved {
            confidence: 0.8,
            evidence_ids: Vec::new(),
        };
        // Inject a synthetic mutual HGT cycle: FOO-CL-000006 <-> FOO-CL-000002 (weight 0.8)
        bundle.edges.push(PhylogeneticEdge {
            id: EdgeId("FOO-ED-999999".to_owned()),
            source: EdgeSource::Clade(CladeId("FOO-CL-000006".to_owned())),
            target_id: CladeId("FOO-CL-000002".to_owned()),
            edge_type: EdgeType::HorizontalTransfer,
            weight: Some(0.8),
            epistemic: resolved,
        });
        let engine = FooDatalogEngine::from_bundle(&bundle).expect("terminates under HGT cycle");
        let human = engine
            .clade_ancestry("FOO-CL-000002")
            .expect("FOO-CL-000002 profile");
        let agi = human
            .reticulate_ancestors
            .iter()
            .find(|a| a.source_clade_id == "FOO-CL-000006")
            .expect("AGI reticulate ancestor");
        assert_eq!(agi.min_hops, 1);
        assert!((agi.max_strength - 0.8).abs() < 1e-6);
    }

    #[tokio::test]
    async fn four_engine_audit_and_tamper_evident_ledger() {
        let (doc, bundle) = load_corpus();
        let graph = FooGraph::from_document(&doc).expect("build graph");
        let rdf = FooRdfStore::from_bundle(&bundle).expect("build rdf store");
        let datalog = FooDatalogEngine::from_bundle(&bundle).expect("build datalog");

        let db = FooDatabase::open_in_memory().await.expect("open sqlite");
        db.rebuild_from_bundle(&bundle).await.expect("index bundle");
        let roundtripped = db.load_bundle().await.expect("reload bundle");
        let sqlite_sha = canonical_bundle_sha256(&roundtripped).expect("sqlite sha");

        let report_a = run_projection_audit(&bundle, &graph, &rdf, &datalog, Some(&sqlite_sha))
            .expect("audit a");
        let report_b = run_projection_audit(&bundle, &graph, &rdf, &datalog, Some(&sqlite_sha))
            .expect("audit b");
        assert_eq!(report_a, report_b);
        assert_eq!(report_a.engine_checks.len(), 4);
        assert!(report_a.engine_checks.iter().all(|c| c.passed));

        let mut ledger = NomenclaturalLedger::default();
        ledger
            .append_event(
                NomenclaturalEventKind::CorpusProjectionVerified,
                &bundle.schema_version,
                &report_a.digests,
                "initial".to_owned(),
            )
            .expect("append event 1");
        ledger
            .append_event(
                NomenclaturalEventKind::ProjectionAuditPassed,
                &bundle.schema_version,
                &report_a.digests,
                "follow-up".to_owned(),
            )
            .expect("append event 2");
        let jsonl = ledger.to_jsonl().expect("serialize jsonl");
        let reloaded = NomenclaturalLedger::from_jsonl(&jsonl).expect("verify jsonl");
        assert_eq!(reloaded.events.len(), 2);

        // Tamper with summary in event 1 and confirm integrity check fails
        let mut tampered = reloaded;
        tampered.events[0].summary.push('!');
        assert!(tampered.verify_chain().is_err());
    }
}
