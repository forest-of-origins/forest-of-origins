//! Embedded pure-Rust `Oxigraph` in-memory store, read-only `SPARQL` 1.1 evaluator,
//! and declarative `SPARQL` ontology invariant verification.

use foo_core::ResolvedBundle;
use oxigraph::io::{RdfParser, RdfSerializer};
use oxigraph::model::{GraphName, Literal, Quad, Term};
use oxigraph::sparql::results::{QueryResultsFormat, QueryResultsSerializer};
use oxigraph::sparql::{QueryResults, SparqlEvaluator};
use oxigraph::store::Store;

use crate::RdfError;
use crate::project::{RdfExportFormat, project_bundle_triples};
use crate::vocab::{STANDARD_PREFIXES, emit_tbox_triples};

/// Supported output formats for `SPARQL` 1.1 queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SparqlResultFormat {
    Json,
    Csv,
    Tsv,
    Xml,
    Turtle,
    NTriples,
}

impl SparqlResultFormat {
    /// Parses a result format alias (`json`, `csv`, `tsv`, `xml`, `turtle`/`ttl`, `ntriples`/`nt`).
    pub fn parse_name(raw: &str) -> Result<Self, RdfError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "json" | "sparql-results+json" | "application/sparql-results+json" => Ok(Self::Json),
            "csv" | "text/csv" => Ok(Self::Csv),
            "tsv" | "text/tab-separated-values" => Ok(Self::Tsv),
            "xml" | "sparql-results+xml" | "application/sparql-results+xml" => Ok(Self::Xml),
            "turtle" | "ttl" | "text/turtle" => Ok(Self::Turtle),
            "ntriples" | "n-triples" | "nt" | "application/n-triples" => Ok(Self::NTriples),
            other => Err(RdfError::UnsupportedResultFormat(other.to_owned())),
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Csv => "csv",
            Self::Tsv => "tsv",
            Self::Xml => "xml",
            Self::Turtle => "turtle",
            Self::NTriples => "ntriples",
        }
    }
}

/// Kind of `SPARQL` 1.1 result payload returned by [`FooRdfStore::query`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SparqlResultKind {
    Solutions,
    Boolean,
    Graph,
}

/// Serialized result returned by [`FooRdfStore::query`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SparqlQueryOutput {
    pub content_type: &'static str,
    pub body: String,
    pub kind: SparqlResultKind,
}

/// Summary of declarative `SPARQL` invariant checks over an embedded `Oxigraph` store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvariantReport {
    pub checks_passed: usize,
    pub triple_count: usize,
}

/// Embedded pure-Rust in-memory `Oxigraph` RDF store holding the `FOO-Spec` `TBox` + `ABox` graph.
#[derive(Clone)]
pub struct FooRdfStore {
    store: Store,
    triple_count: usize,
}

impl FooRdfStore {
    /// Builds an in-memory `Oxigraph` store from a validated [`ResolvedBundle`] (`TBox` + `ABox`).
    pub fn from_bundle(bundle: &ResolvedBundle) -> Result<Self, RdfError> {
        let store = Store::new().map_err(|err| RdfError::Store(err.to_string()))?;
        let mut triples = emit_tbox_triples();
        triples.extend(project_bundle_triples(bundle));
        let triple_count = triples.len();
        let quads = triples
            .into_iter()
            .map(|t| Quad::new(t.subject, t.predicate, t.object, GraphName::DefaultGraph));
        store
            .extend(quads)
            .map_err(|err| RdfError::Store(err.to_string()))?;
        Ok(Self {
            store,
            triple_count,
        })
    }

    /// Parses serialized RDF (`Turtle`, `N-Triples`, or `JSON-LD`) into a fresh in-memory store.
    pub fn from_rdf_str(content: &str, format: RdfExportFormat) -> Result<Self, RdfError> {
        let store = Store::new().map_err(|err| RdfError::Store(err.to_string()))?;
        store
            .load_from_reader(
                RdfParser::from_format(format.oxigraph_format()),
                content.as_bytes(),
            )
            .map_err(|err| RdfError::Parse(err.to_string()))?;
        let triple_count = store
            .len()
            .map_err(|err| RdfError::Store(err.to_string()))?;
        Ok(Self {
            store,
            triple_count,
        })
    }

    /// Returns the number of quads/triples stored in this graph.
    pub const fn triple_count(&self) -> usize {
        self.triple_count
    }

    fn evaluator() -> Result<SparqlEvaluator, RdfError> {
        let mut eval = SparqlEvaluator::new();
        for (prefix, iri) in STANDARD_PREFIXES {
            eval = eval
                .with_prefix(*prefix, *iri)
                .map_err(|err| RdfError::SparqlSyntax(err.to_string()))?;
        }
        Ok(eval)
    }

    /// Executes a read-only `SPARQL` 1.1 query (`SELECT`, `ASK`, `CONSTRUCT`, `DESCRIBE`).
    ///
    /// `SPARQL` UPDATE statements are rejected by `parse_query`.
    #[allow(clippy::too_many_lines)]
    pub fn query(
        &self,
        sparql: &str,
        format: SparqlResultFormat,
    ) -> Result<SparqlQueryOutput, RdfError> {
        let prepared = Self::evaluator()?
            .parse_query(sparql)
            .map_err(|err| RdfError::SparqlSyntax(err.to_string()))?;
        let results = prepared
            .on_store(&self.store)
            .execute()
            .map_err(|err| RdfError::SparqlEval(err.to_string()))?;

        match results {
            QueryResults::Solutions(solutions) => {
                let (qr_format, content_type) = match format {
                    SparqlResultFormat::Json => (
                        QueryResultsFormat::Json,
                        "application/sparql-results+json; charset=utf-8",
                    ),
                    SparqlResultFormat::Csv => (QueryResultsFormat::Csv, "text/csv; charset=utf-8"),
                    SparqlResultFormat::Tsv => (
                        QueryResultsFormat::Tsv,
                        "text/tab-separated-values; charset=utf-8",
                    ),
                    SparqlResultFormat::Xml => (
                        QueryResultsFormat::Xml,
                        "application/sparql-results+xml; charset=utf-8",
                    ),
                    SparqlResultFormat::Turtle | SparqlResultFormat::NTriples => {
                        return Err(RdfError::UnsupportedResultFormat(format!(
                            "{} (not valid for SELECT solutions)",
                            format.as_str()
                        )));
                    }
                };
                let mut writer = QueryResultsSerializer::from_format(qr_format)
                    .serialize_solutions_to_writer(Vec::new(), solutions.variables().to_vec())
                    .map_err(|err| RdfError::Serialize(err.to_string()))?;
                for solution in solutions {
                    let row = solution.map_err(|err| RdfError::SparqlEval(err.to_string()))?;
                    writer
                        .serialize(&row)
                        .map_err(|err| RdfError::Serialize(err.to_string()))?;
                }
                let bytes = writer
                    .finish()
                    .map_err(|err| RdfError::Serialize(err.to_string()))?;
                let mut body =
                    String::from_utf8(bytes).map_err(|err| RdfError::Serialize(err.to_string()))?;
                if !body.ends_with('\n') {
                    body.push('\n');
                }
                Ok(SparqlQueryOutput {
                    content_type,
                    body,
                    kind: SparqlResultKind::Solutions,
                })
            }
            QueryResults::Boolean(flag) => {
                let (qr_format, content_type) = match format {
                    SparqlResultFormat::Json => (
                        QueryResultsFormat::Json,
                        "application/sparql-results+json; charset=utf-8",
                    ),
                    SparqlResultFormat::Xml => (
                        QueryResultsFormat::Xml,
                        "application/sparql-results+xml; charset=utf-8",
                    ),
                    other => {
                        return Err(RdfError::UnsupportedResultFormat(format!(
                            "{} (ASK boolean queries only support json or xml)",
                            other.as_str()
                        )));
                    }
                };
                let bytes = QueryResultsSerializer::from_format(qr_format)
                    .serialize_boolean_to_writer(Vec::new(), flag)
                    .map_err(|err| RdfError::Serialize(err.to_string()))?;
                let mut body =
                    String::from_utf8(bytes).map_err(|err| RdfError::Serialize(err.to_string()))?;
                if !body.ends_with('\n') {
                    body.push('\n');
                }
                Ok(SparqlQueryOutput {
                    content_type,
                    body,
                    kind: SparqlResultKind::Boolean,
                })
            }
            QueryResults::Graph(triples_iter) => {
                let rdf_format = match format {
                    SparqlResultFormat::Turtle => RdfExportFormat::Turtle,
                    SparqlResultFormat::NTriples => RdfExportFormat::NTriples,
                    SparqlResultFormat::Json => RdfExportFormat::JsonLd,
                    other => {
                        return Err(RdfError::UnsupportedResultFormat(format!(
                            "{} (graph queries support turtle, ntriples, or json/jsonld)",
                            other.as_str()
                        )));
                    }
                };
                let mut serializer = RdfSerializer::from_format(rdf_format.oxigraph_format());
                if rdf_format == RdfExportFormat::Turtle {
                    for (prefix, iri) in STANDARD_PREFIXES {
                        serializer = serializer
                            .with_prefix(*prefix, *iri)
                            .map_err(|err| RdfError::Serialize(err.to_string()))?;
                    }
                }
                let mut writer = serializer.for_writer(Vec::new());
                for triple_res in triples_iter {
                    let triple = triple_res.map_err(|err| RdfError::SparqlEval(err.to_string()))?;
                    writer
                        .serialize_triple(&triple)
                        .map_err(|err| RdfError::Serialize(err.to_string()))?;
                }
                let bytes = writer
                    .finish()
                    .map_err(|err| RdfError::Serialize(err.to_string()))?;
                let mut body = if rdf_format == RdfExportFormat::JsonLd {
                    let value: serde_json::Value = serde_json::from_slice(&bytes)?;
                    serde_json::to_string_pretty(&value)?
                } else {
                    String::from_utf8(bytes).map_err(|err| RdfError::Serialize(err.to_string()))?
                };
                if !body.ends_with('\n') {
                    body.push('\n');
                }
                Ok(SparqlQueryOutput {
                    content_type: rdf_format.content_type(),
                    body,
                    kind: SparqlResultKind::Graph,
                })
            }
        }
    }

    fn ask_bool(&self, sparql: &str) -> Result<bool, RdfError> {
        let prepared = Self::evaluator()?
            .parse_query(sparql)
            .map_err(|err| RdfError::SparqlSyntax(err.to_string()))?;
        match prepared
            .on_store(&self.store)
            .execute()
            .map_err(|err| RdfError::SparqlEval(err.to_string()))?
        {
            QueryResults::Boolean(flag) => Ok(flag),
            _ => Err(RdfError::SparqlEval(
                "expected ASK boolean result".to_owned(),
            )),
        }
    }

    fn count_class(&self, class_local: &str) -> Result<usize, RdfError> {
        let sparql =
            format!("SELECT (COUNT(DISTINCT ?x) AS ?n) WHERE {{ ?x a foo:{class_local} }}");
        let prepared = Self::evaluator()?
            .parse_query(&sparql)
            .map_err(|err| RdfError::SparqlSyntax(err.to_string()))?;
        match prepared
            .on_store(&self.store)
            .execute()
            .map_err(|err| RdfError::SparqlEval(err.to_string()))?
        {
            QueryResults::Solutions(mut solutions) => {
                let row = solutions
                    .next()
                    .transpose()
                    .map_err(|err| RdfError::SparqlEval(err.to_string()))?
                    .ok_or_else(|| RdfError::SparqlEval("empty COUNT result".to_owned()))?;
                let term = row
                    .get("n")
                    .ok_or_else(|| RdfError::SparqlEval("missing ?n binding".to_owned()))?;
                if let Term::Literal(lit) = term {
                    parse_integer_literal(lit)
                } else {
                    Err(RdfError::SparqlEval(
                        "COUNT result was not a literal".to_owned(),
                    ))
                }
            }
            _ => Err(RdfError::SparqlEval(
                "expected SELECT solutions for COUNT".to_owned(),
            )),
        }
    }

    /// Runs 9 declarative `SPARQL` 1.1 integrity assertions matching `FOO-Spec` §7 invariants
    /// and verifies exact L0–L4 entity count parity against `bundle`.
    #[allow(clippy::too_many_lines)]
    pub fn verify_ontology_invariants(
        &self,
        bundle: &ResolvedBundle,
    ) -> Result<InvariantReport, RdfError> {
        let checks: [(&str, &str); 8] = [
            (
                "INV-NO-ABIOTIC-IN-CLADE (disjointness)",
                "ASK { ?x a foo:CladeNode ; a foo:AppendixRecord . }",
            ),
            (
                "INV-NO-ABIOTIC-IN-CLADE (edge targets)",
                "ASK { ?e a foo:PhylogeneticEdge ; foo:edgeTarget ?t . ?t a foo:AppendixRecord . }",
            ),
            (
                "INV-BACKBONE-SAME-ROOT",
                "ASK {
                    ?e a foo:PhylogeneticEdge ;
                       foo:hasEdgeType ?t ;
                       foo:edgeSource ?s ;
                       foo:edgeTarget ?target .
                    FILTER (?t IN (foo:VerticalDescent, foo:HybridOrigin))
                    ?target foo:inRoot ?targetRoot .
                    OPTIONAL { ?s foo:inRoot ?srcCladeRoot . }
                    BIND(IF(BOUND(?srcCladeRoot), ?srcCladeRoot, ?s) AS ?srcRoot)
                    FILTER (?srcRoot != ?targetRoot)
                }",
            ),
            (
                "INV-DAG-ACYCLIC",
                "ASK { ?c a foo:CladeNode ; foo:backboneParent+ ?c . }",
            ),
            (
                "INV-ENGINEERED-CROSSREF",
                "ASK {
                    ?r a foo:OriginRoot ;
                       foo:hasOriginClass foo:SecondaryEngineeredOrigin .
                    FILTER NOT EXISTS { ?r foo:createdBy ?creator . }
                }",
            ),
            (
                "INV-EPISTEMIC-PREDICTION",
                "ASK {
                    ?ep a foo:EpistemicProfile ;
                        foo:hasEpistemicStatus ?st .
                    FILTER (?st IN (foo:EpistemicHypothetical, foo:EpistemicIncertaeSedis))
                    FILTER NOT EXISTS { ?ep foo:falsifiablePrediction ?p . }
                }",
            ),
            (
                "INV-COMPOSITE-MIN-TWO",
                "ASK {
                    ?cp a foo:CompositeEntity .
                    {
                        SELECT ?cp (COUNT(?part) AS ?cnt) WHERE {
                            ?cp a foo:CompositeEntity ; foo:hasComponent ?part .
                        } GROUP BY ?cp
                    }
                    FILTER (?cnt < 2)
                }",
            ),
            (
                "INV-POST-SOMATIC-HOST",
                "ASK {
                    ?cd a foo:ConditionOverlay ;
                        foo:hasConditionType foo:PostSomaticMorph .
                    FILTER NOT EXISTS { ?cd foo:eligibleHost ?h . }
                }",
            ),
        ];

        for (rule, sparql) in checks {
            if self.ask_bool(sparql)? {
                return Err(RdfError::InvariantViolation {
                    rule: rule.to_owned(),
                    detail: "SPARQL violation probe returned true".to_owned(),
                });
            }
        }

        let expected_counts: [(&str, usize); 12] = [
            ("Substrate", bundle.substrates.len()),
            ("PlaneEnvironment", bundle.environments.len()),
            ("OriginRoot", bundle.roots.len()),
            ("CladeNode", bundle.clades.len()),
            ("PhylogeneticEdge", bundle.edges.len()),
            ("CompositeEntity", bundle.composites.len()),
            ("CausalAgent", bundle.agents.len()),
            ("ConditionOverlay", bundle.conditions.len()),
            ("AppendixRecord", bundle.appendices.len()),
            ("EcologicalGuild", bundle.guilds.len()),
            ("EvidenceRecord", bundle.evidence.len()),
            ("VernacularTerm", bundle.vernaculars.len()),
        ];

        for (class_local, expected) in expected_counts {
            let found = self.count_class(class_local)?;
            if found != expected {
                return Err(RdfError::InvariantViolation {
                    rule: "ENTITY-COUNT-PARITY".to_owned(),
                    detail: format!(
                        "foo:{class_local} count mismatch: expected {expected}, found {found}"
                    ),
                });
            }
        }

        Ok(InvariantReport {
            checks_passed: 9,
            triple_count: self.triple_count,
        })
    }
}

fn parse_integer_literal(lit: &Literal) -> Result<usize, RdfError> {
    lit.value().parse::<usize>().map_err(|err| {
        RdfError::SparqlEval(format!("invalid integer literal '{}': {err}", lit.value()))
    })
}
