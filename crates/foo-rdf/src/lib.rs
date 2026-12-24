//! Semantic Web `RDF` / `Turtle` / `N-Triples` / `JSON-LD` ontology projection and
//! embedded pure-Rust `Oxigraph` `SPARQL` 1.1 query engine for `FOO-Spec`.

mod project;
mod store;
mod vocab;

use thiserror::Error;

pub use project::{RdfExportFormat, project_bundle_triples, serialize_bundle, serialize_tbox};
pub use store::{
    FooRdfStore, InvariantReport, SparqlQueryOutput, SparqlResultFormat, SparqlResultKind,
};
pub use vocab::{FOO_NS, FOO_ONTOLOGY_IRI, FOO_RES_NS, STANDARD_PREFIXES, emit_tbox_triples};

/// Errors returned by `foo-rdf` serialization, parsing, `SPARQL`, and invariant checks.
#[derive(Debug, Error)]
pub enum RdfError {
    #[error("unsupported RDF export format '{0}' (expected turtle, ntriples, or jsonld)")]
    UnsupportedRdfFormat(String),
    #[error("unsupported SPARQL result format '{0}'")]
    UnsupportedResultFormat(String),
    #[error("RDF serialization error: {0}")]
    Serialize(String),
    #[error("RDF parse error: {0}")]
    Parse(String),
    #[error("Oxigraph store error: {0}")]
    Store(String),
    #[error("SPARQL syntax error: {0}")]
    SparqlSyntax(String),
    #[error("SPARQL evaluation error: {0}")]
    SparqlEval(String),
    #[error("JSON-LD formatting error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("ontology invariant violation [{rule}]: {detail}")]
    InvariantViolation { rule: String, detail: String },
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    use foo_core::{CladeId, FooDocument, ResolvedBundle, SCHEMA_VERSION};
    use foo_graph::{FooGraph, validate_and_resolve};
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
        let bundle = validate_and_resolve(&merged).expect("validate bundle");
        (merged, bundle)
    }

    #[test]
    fn tbox_and_bundle_exports_are_deterministic_and_round_trip() {
        let (_, bundle) = load_corpus();
        let memory_store = FooRdfStore::from_bundle(&bundle).expect("load bundle store");

        for format in [
            RdfExportFormat::Turtle,
            RdfExportFormat::NTriples,
            RdfExportFormat::JsonLd,
        ] {
            let tbox_a = serialize_tbox(format).expect("serialize tbox a");
            let tbox_b = serialize_tbox(format).expect("serialize tbox b");
            assert_eq!(tbox_a, tbox_b, "non-deterministic TBox for {format:?}");

            let full_a = serialize_bundle(&bundle, format, true).expect("serialize full a");
            let full_b = serialize_bundle(&bundle, format, true).expect("serialize full b");
            assert_eq!(full_a, full_b, "non-deterministic bundle for {format:?}");
            assert!(!full_a.contains("_:"), "blank node detected in {format:?}");

            let parsed = FooRdfStore::from_rdf_str(&full_a, format).expect("round-trip parse");
            assert_eq!(
                parsed.triple_count(),
                memory_store.triple_count(),
                "triple count mismatch after {format:?} round-trip"
            );
        }
    }

    #[test]
    fn ontology_invariants_pass_via_sparql() {
        let (_, bundle) = load_corpus();
        let store = FooRdfStore::from_bundle(&bundle).expect("load store");
        let report = store
            .verify_ontology_invariants(&bundle)
            .expect("verify invariants");
        assert_eq!(report.checks_passed, 9);
        assert!(report.triple_count > 500);
    }

    #[test]
    fn sparql_transitive_ancestors_match_foo_graph() {
        let (doc, bundle) = load_corpus();
        let graph = FooGraph::from_document(&doc).expect("build FooGraph");
        let store = FooRdfStore::from_bundle(&bundle).expect("load store");

        let query = r"
            SELECT DISTINCT ?ancId WHERE {
                foor:FOO-CL-000012 foo:backboneParent+ ?anc .
                ?anc a foo:CladeNode ;
                     dcterms:identifier ?ancId .
            } ORDER BY ?ancId
        ";
        let output = store
            .query(query, SparqlResultFormat::Json)
            .expect("run ancestor query");
        assert_eq!(output.kind, SparqlResultKind::Solutions);
        let json: serde_json::Value = serde_json::from_str(&output.body).expect("parse JSON");
        let sparql_anc: BTreeSet<String> = json["results"]["bindings"]
            .as_array()
            .expect("bindings array")
            .iter()
            .map(|row| row["ancId"]["value"].as_str().expect("ancId").to_owned())
            .collect();

        let mut graph_anc: BTreeSet<String> = graph
            .backbone_ancestors(&CladeId("FOO-CL-000012".to_owned()))
            .into_iter()
            .map(|id| id.0)
            .collect();
        graph_anc.remove("FOO-CL-000012");

        assert_eq!(sparql_anc, graph_anc);
        assert!(!sparql_anc.is_empty());
    }

    #[test]
    fn sparql_reticulate_vernacular_ask_construct_and_formats() {
        let (_, bundle) = load_corpus();
        let store = FooRdfStore::from_bundle(&bundle).expect("load store");

        // Reticulate cross-root transfers / engineered links
        let reticulate_csv = store
            .query(
                "SELECT ?targetId ?srcId WHERE { ?t a foo:CladeNode ; dcterms:identifier ?targetId ; foo:reticulateSource ?s . ?s dcterms:identifier ?srcId . } ORDER BY ?targetId ?srcId",
                SparqlResultFormat::Csv,
            )
            .expect("reticulate csv");
        assert!(reticulate_csv.body.contains("targetId,srcId"));
        assert!(reticulate_csv.body.lines().count() >= 3);

        // Vernacular join with grade, MRCA, era span, and evidence
        let vn_tsv = store
            .query(
                "SELECT ?term ?grade ?start ?evId WHERE {
                    ?v a foo:VernacularTerm ;
                       skos:prefLabel ?term ;
                       foo:computedPhylogeneticGrade ?grade ;
                       foo:hasMapping ?m .
                    OPTIONAL { ?m foo:eraStartYear ?start . }
                    ?m foo:supportedBy ?ev .
                    ?ev dcterms:identifier ?evId .
                } ORDER BY ?term ?evId",
                SparqlResultFormat::Tsv,
            )
            .expect("vernacular tsv");
        assert!(vn_tsv.body.contains("?term\t?grade\t?start\t?evId"));
        assert!(vn_tsv.body.contains("Polyphyletic"));

        // SELECT XML
        let xml_out = store
            .query(
                "SELECT ?id WHERE { ?r a foo:OriginRoot ; dcterms:identifier ?id } LIMIT 2",
                SparqlResultFormat::Xml,
            )
            .expect("select xml");
        assert!(xml_out.body.contains("<sparql"));

        // ASK JSON & XML
        let ask_json = store
            .query(
                "ASK { foor:FOO-CL-000012 a foo:CladeNode }",
                SparqlResultFormat::Json,
            )
            .expect("ask json");
        assert_eq!(ask_json.kind, SparqlResultKind::Boolean);
        let ask_val: serde_json::Value = serde_json::from_str(&ask_json.body).expect("ask json");
        assert_eq!(ask_val["boolean"], true);

        let ask_xml = store
            .query(
                "ASK { foor:FOO-AP-000001 a foo:CladeNode }",
                SparqlResultFormat::Xml,
            )
            .expect("ask xml");
        assert!(ask_xml.body.contains("<boolean>false</boolean>"));

        // Reject CSV for ASK
        assert!(
            store
                .query(
                    "ASK { foor:FOO-CL-000012 a foo:CladeNode }",
                    SparqlResultFormat::Csv
                )
                .is_err()
        );

        // CONSTRUCT Turtle
        let construct_ttl = store
            .query(
                "CONSTRUCT { ?v foo:computedPhylogeneticGrade ?g } WHERE { ?v a foo:VernacularTerm ; foo:computedPhylogeneticGrade ?g }",
                SparqlResultFormat::Turtle,
            )
            .expect("construct turtle");
        assert_eq!(construct_ttl.kind, SparqlResultKind::Graph);
        assert!(construct_ttl.body.contains("foo:computedPhylogeneticGrade"));

        // Reject SPARQL UPDATE and syntax errors
        assert!(
            store
                .query(
                    "INSERT DATA { foor:X a foo:CladeNode }",
                    SparqlResultFormat::Json
                )
                .is_err()
        );
        assert!(
            store
                .query("SELECT ?x WHERE {{{", SparqlResultFormat::Json)
                .is_err()
        );
    }
}
