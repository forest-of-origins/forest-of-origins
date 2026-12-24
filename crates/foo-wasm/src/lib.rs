//! WebAssembly bindings exposing `foo-core` and `foo-graph` checks to browsers.

use std::collections::BTreeSet;

use foo_core::{
    CladeId, EdgeType, FooDocument, PhylogeneticEdge, ResolvedBundle, SCHEMA_VERSION,
    VernacularTargetRef,
};
use foo_graph::{FooGraph, GraphError, validate_and_resolve};
use serde_json::json;
use wasm_bindgen::prelude::*;

fn infer_parse_rule(message: &str) -> &'static str {
    if message.contains("INV-COMPOSITE-MIN-TWO") {
        "INV-COMPOSITE-MIN-TWO"
    } else if message.contains("computed_phylogenetic_grade") || message.contains("mrca_clade_ids")
    {
        "INV-COMPUTED-GRADE-READONLY"
    } else if message.contains("eligible_host_clade_ids") {
        "INV-POST-SOMATIC-HOST"
    } else if message.contains("falsifiable_predictions")
        || message.contains("collection must contain at least 1 element")
        || message.contains("集合至少須包含 1 個元素")
    {
        "INV-EPISTEMIC-PREDICTION"
    } else if message.contains("creator_ref") {
        "INV-ENGINEERED-CROSSREF"
    } else if message.contains("target_id") || message.contains("Appendix") {
        "INV-NO-ABIOTIC-IN-CLADE"
    } else {
        "PARSE_OR_SCHEMA"
    }
}

fn graph_error_rule(err: &GraphError) -> &'static str {
    match err {
        GraphError::DuplicateId { .. } => "DUPLICATE_ID",
        GraphError::MissingReference { .. } => "MISSING_REFERENCE",
        GraphError::BackboneCycleDetected => "INV-DAG-ACYCLIC",
        GraphError::BackboneCrossRootEdge { .. } => "INV-BACKBONE-SAME-ROOT",
        GraphError::EngineeredOriginMissingEdge { .. } => "INV-ENGINEERED-CROSSREF",
    }
}

/// Returns the supported `FOO-Spec` schema version.
#[wasm_bindgen]
pub fn spec_version() -> String {
    SCHEMA_VERSION.to_owned()
}

/// Returns whether a serialized `EdgeType` variant belongs to the DAG backbone.
#[wasm_bindgen]
pub fn is_backbone_edge(edge_type: &str) -> bool {
    let quoted = format!("\"{edge_type}\"");
    serde_json::from_str::<EdgeType>(&quoted).is_ok_and(EdgeType::is_backbone)
}

fn check_edges_acyclic_impl(edges_json: &str) -> Result<bool, String> {
    let edges: Vec<PhylogeneticEdge> =
        serde_json::from_str(edges_json).map_err(|err| format!("invalid edges JSON: {err}"))?;
    let graph = FooGraph::from_edges(&edges);
    Ok(graph.check_backbone_acyclic().is_ok())
}

/// Parses a JSON array of `PhylogeneticEdge` entries and checks `INV-DAG-ACYCLIC`.
#[wasm_bindgen]
pub fn validate_edges_acyclic_json(edges_json: &str) -> Result<bool, JsValue> {
    check_edges_acyclic_impl(edges_json).map_err(|msg| JsValue::from_str(&msg))
}

fn validate_and_resolve_document_impl(doc_json: &str) -> Result<String, String> {
    let doc: FooDocument =
        serde_json::from_str(doc_json).map_err(|err| format!("invalid document JSON: {err}"))?;
    let bundle = validate_and_resolve(&doc).map_err(|err| err.to_string())?;
    serde_json::to_string(&bundle).map_err(|err| format!("failed to serialize bundle: {err}"))
}

/// Validates a full `FooDocument` JSON string and returns a serialized `ResolvedBundle`.
#[wasm_bindgen]
pub fn validate_and_resolve_document_json(doc_json: &str) -> Result<String, JsValue> {
    validate_and_resolve_document_impl(doc_json).map_err(|msg| JsValue::from_str(&msg))
}

fn resolve_vernacular_at_year_impl(
    doc_json: &str,
    vernacular_id: &str,
    year: Option<i32>,
) -> Result<String, String> {
    let doc: FooDocument =
        serde_json::from_str(doc_json).map_err(|err| format!("invalid document JSON: {err}"))?;
    let graph = FooGraph::from_document(&doc).map_err(|err| err.to_string())?;
    let raw = doc
        .vernaculars
        .iter()
        .find(|item| item.id.0 == vernacular_id)
        .ok_or_else(|| format!("vernacular '{vernacular_id}' not found"))?;
    let resolved = graph.resolve_vernacular_at_year(raw, year);
    serde_json::to_string(&resolved).map_err(|err| format!("failed to serialize vernacular: {err}"))
}

/// Resolves a single vernacular entry's phylogenetic grade at an optional historical year.
#[wasm_bindgen]
pub fn resolve_vernacular_at_year_json(
    doc_json: &str,
    vernacular_id: &str,
    year: Option<i32>,
) -> Result<String, JsValue> {
    resolve_vernacular_at_year_impl(doc_json, vernacular_id, year)
        .map_err(|msg| JsValue::from_str(&msg))
}

/// Stateful browser-side atlas engine parsed once from `bundle.json`.
#[wasm_bindgen]
pub struct WasmAtlas {
    base_doc: FooDocument,
    graph: FooGraph,
}

impl WasmAtlas {
    fn build_from_bundle_json(bundle_json: &str) -> Result<Self, String> {
        let bundle: ResolvedBundle = serde_json::from_str(bundle_json)
            .map_err(|err| format!("invalid bundle JSON: {err}"))?;
        let base_doc = bundle.to_raw_document();
        let graph = FooGraph::from_document(&base_doc).map_err(|err| err.to_string())?;
        Ok(Self { base_doc, graph })
    }

    fn resolve_vernacular_impl(
        &self,
        vernacular_id: &str,
        year: Option<i32>,
    ) -> Result<String, String> {
        let raw = self
            .base_doc
            .vernaculars
            .iter()
            .find(|item| item.id.0 == vernacular_id)
            .ok_or_else(|| format!("vernacular '{vernacular_id}' not found"))?;

        let resolved = self.graph.resolve_vernacular_at_year(raw, year);
        let mut active_target_ids = BTreeSet::new();
        for mapping in &raw.mappings {
            if let Some(y) = year
                && !mapping.era_span.contains_year(y)
            {
                continue;
            }
            let target_id = match &mapping.target {
                VernacularTargetRef::Clade(id) => &id.0,
                VernacularTargetRef::Composite(id) => &id.0,
                VernacularTargetRef::Condition(id) => &id.0,
                VernacularTargetRef::Appendix(id) => &id.0,
            };
            active_target_ids.insert(target_id.clone());
        }

        let payload = json!({
            "resolved": resolved,
            "active_target_ids": active_target_ids.into_iter().collect::<Vec<_>>(),
        });
        serde_json::to_string(&payload).map_err(|err| format!("failed to serialize payload: {err}"))
    }

    fn backbone_ancestors_impl(&self, clade_id: &str) -> Result<String, String> {
        let ancestors: Vec<String> = self
            .graph
            .backbone_ancestors(&CladeId(clade_id.to_owned()))
            .into_iter()
            .map(|id| id.0)
            .collect();
        serde_json::to_string(&ancestors)
            .map_err(|err| format!("failed to serialize ancestors: {err}"))
    }

    fn compute_mrca_and_grade_impl(&self, clade_ids_json: &str) -> Result<String, String> {
        let ids: Vec<CladeId> = serde_json::from_str(clade_ids_json)
            .map_err(|err| format!("invalid clade IDs JSON: {err}"))?;
        let set: BTreeSet<CladeId> = ids.into_iter().collect();
        let (grade, mrca_clade_ids) = self.graph.classify_clade_set(&set);
        let payload = json!({
            "grade": grade,
            "mrca_clade_ids": mrca_clade_ids,
        });
        serde_json::to_string(&payload).map_err(|err| format!("failed to serialize MRCA: {err}"))
    }

    fn draft_summary(draft: &FooDocument) -> (serde_json::Value, BTreeSet<String>, Vec<String>) {
        let counts = json!({
            "substrates": draft.substrates.len(),
            "environments": draft.environments.len(),
            "roots": draft.roots.len(),
            "clades": draft.clades.len(),
            "edges": draft.edges.len(),
            "composites": draft.composites.len(),
            "agents": draft.agents.len(),
            "conditions": draft.conditions.len(),
            "appendices": draft.appendices.len(),
            "guilds": draft.guilds.len(),
            "evidence": draft.evidence.len(),
            "vernaculars": draft.vernaculars.len(),
        });

        let vernacular_ids: BTreeSet<String> =
            draft.vernaculars.iter().map(|v| v.id.0.clone()).collect();
        let mut entity_ids = Vec::new();
        for item in &draft.roots {
            entity_ids.push(item.id.0.clone());
        }
        for item in &draft.clades {
            entity_ids.push(item.id.0.clone());
        }
        for item in &draft.composites {
            entity_ids.push(item.id().0.clone());
        }
        for item in &draft.conditions {
            entity_ids.push(item.id.0.clone());
        }
        for item in &draft.appendices {
            entity_ids.push(item.id.0.clone());
        }
        for item in &draft.vernaculars {
            entity_ids.push(item.id.0.clone());
        }

        (counts, vernacular_ids, entity_ids)
    }

    fn validate_draft_impl(&self, source: &str, format: &str, merge_with_base: bool) -> String {
        let format_used = match format {
            "json" => "json",
            "toml" => "toml",
            _ if source.trim_start().starts_with('{') => "json",
            _ => "toml",
        };

        let parsed: Result<FooDocument, String> = if format_used == "json" {
            serde_json::from_str(source).map_err(|err| err.to_string())
        } else {
            toml::from_str(source).map_err(|err| err.to_string())
        };

        let draft = match parsed {
            Ok(doc) => doc,
            Err(message) => {
                let rule = infer_parse_rule(&message);
                return json!({
                    "ok": false,
                    "format_used": format_used,
                    "stage": "deserialization",
                    "rule": rule,
                    "message": message,
                })
                .to_string();
            }
        };

        if draft.schema_version != SCHEMA_VERSION {
            let message = format!(
                "unsupported schema_version '{}' (expected '{SCHEMA_VERSION}')",
                draft.schema_version
            );
            return json!({
                "ok": false,
                "format_used": format_used,
                "stage": "schema_version",
                "rule": "SCHEMA_VERSION",
                "message": message,
            })
            .to_string();
        }

        let (draft_counts, draft_vernacular_ids, draft_entity_ids) = Self::draft_summary(&draft);

        let target_doc = if merge_with_base {
            let mut combined = self.base_doc.clone();
            combined.extend_from(draft);
            combined
        } else {
            draft
        };

        match validate_and_resolve(&target_doc) {
            Ok(bundle) => {
                let draft_vernacular_results: Vec<_> = bundle
                    .vernaculars
                    .iter()
                    .filter(|v| draft_vernacular_ids.contains(&v.id.0))
                    .map(|v| {
                        json!({
                            "id": v.id.0,
                            "term": v.term,
                            "grade": v.computed_phylogenetic_grade,
                            "mrca_clade_ids": v.mrca_clade_ids,
                        })
                    })
                    .collect();

                json!({
                    "ok": true,
                    "format_used": format_used,
                    "merged": merge_with_base,
                    "draft_counts": draft_counts,
                    "draft_entity_ids": draft_entity_ids,
                    "draft_vernacular_results": draft_vernacular_results,
                    "bundle": bundle,
                })
                .to_string()
            }
            Err(err) => {
                let rule = graph_error_rule(&err);
                json!({
                    "ok": false,
                    "format_used": format_used,
                    "stage": "graph_invariant",
                    "rule": rule,
                    "message": err.to_string(),
                })
                .to_string()
            }
        }
    }
}

#[wasm_bindgen]
impl WasmAtlas {
    /// Parses a `ResolvedBundle` JSON string once and builds an in-memory `FooGraph`.
    #[wasm_bindgen(js_name = fromBundleJson)]
    pub fn from_bundle_json(bundle_json: &str) -> Result<Self, JsValue> {
        Self::build_from_bundle_json(bundle_json).map_err(|msg| JsValue::from_str(&msg))
    }

    /// Resolves a vernacular term at an optional year and returns `{ resolved, active_target_ids }`.
    #[wasm_bindgen(js_name = resolveVernacularAtYear)]
    pub fn resolve_vernacular_at_year(
        &self,
        vernacular_id: &str,
        year: Option<i32>,
    ) -> Result<String, JsValue> {
        self.resolve_vernacular_impl(vernacular_id, year)
            .map_err(|msg| JsValue::from_str(&msg))
    }

    /// Returns a JSON array of inclusive backbone ancestors for `clade_id`.
    #[wasm_bindgen(js_name = backboneAncestors)]
    pub fn backbone_ancestors(&self, clade_id: &str) -> Result<String, JsValue> {
        self.backbone_ancestors_impl(clade_id)
            .map_err(|msg| JsValue::from_str(&msg))
    }

    /// Computes `{ grade, mrca_clade_ids }` for a JSON array of `CladeId` strings.
    #[wasm_bindgen(js_name = computeMrcaAndGrade)]
    pub fn compute_mrca_and_grade(&self, clade_ids_json: &str) -> Result<String, JsValue> {
        self.compute_mrca_and_grade_impl(clade_ids_json)
            .map_err(|msg| JsValue::from_str(&msg))
    }

    /// Validates a TOML or JSON `FooDocument` draft against `foo-core` and `foo-graph` invariants.
    #[wasm_bindgen(js_name = validateDraft)]
    pub fn validate_draft(&self, source: &str, format: &str, merge_with_base: bool) -> String {
        self.validate_draft_impl(source, format, merge_with_base)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_helpers_validate_edge_types_and_cycles() {
        assert_eq!(spec_version(), SCHEMA_VERSION);
        assert!(is_backbone_edge("VERTICAL_DESCENT"));
        assert!(is_backbone_edge("HYBRID_ORIGIN"));
        assert!(!is_backbone_edge("HORIZONTAL_TRANSFER"));
        assert!(!is_backbone_edge("UNKNOWN_EDGE"));

        let acyclic = r#"[
            {
                "id": "e1",
                "source": { "source_type": "Root", "source_id": "FOO-RT-000001" },
                "target_id": "FOO-CL-000001",
                "edge_type": "VERTICAL_DESCENT",
                "weight": 1.0,
                "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
            }
        ]"#;
        assert_eq!(check_edges_acyclic_impl(acyclic), Ok(true));

        let cyclic = r#"[
            {
                "id": "e1",
                "source": { "source_type": "Clade", "source_id": "c1" },
                "target_id": "c2",
                "edge_type": "VERTICAL_DESCENT",
                "weight": null,
                "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
            },
            {
                "id": "e2",
                "source": { "source_type": "Clade", "source_id": "c2" },
                "target_id": "c1",
                "edge_type": "MEMETIC_BRANCH",
                "weight": null,
                "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
            }
        ]"#;
        assert_eq!(check_edges_acyclic_impl(cyclic), Ok(false));
    }

    #[test]
    fn wasm_document_resolve_and_temporal_query_work() {
        let doc = r#"{
            "schema_version": "0.1.0",
            "substrates": [
                { "code": "SUB:BAR.CARBON", "label_zh": "碳基", "description": "c", "examples": [] }
            ],
            "environments": [
                { "code": "ENV:STD_BARYON_3D", "label_zh": "3D", "description": "3d" }
            ],
            "roots": [
                {
                    "id": "r1",
                    "name": "Terra",
                    "origin": { "origin_class": "PRIMARY_ABIOGENESIS" },
                    "primary_substrate": "SUB:BAR.CARBON",
                    "native_environment": "ENV:STD_BARYON_3D",
                    "summary": "terra",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                }
            ],
            "clades": [
                {
                    "id": "c1",
                    "root_id": "r1",
                    "name": "Homo sapiens",
                    "substrate": "SUB:BAR.CARBON",
                    "environment": "ENV:STD_BARYON_3D",
                    "life_criteria": {
                        "boundary_maintenance": true,
                        "metabolism_or_info_flux": true,
                        "adaptive_response": true,
                        "descent_with_modification": true
                    },
                    "summary": "human",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                }
            ],
            "vernaculars": [
                {
                    "id": "v1",
                    "term": "Human",
                    "language_or_culture": "en",
                    "mappings": [
                        {
                            "target": { "target_type": "Clade", "target_id": "c1" },
                            "era_span": { "start_year": 1758, "end_year": null, "label": "modern" },
                            "confidence": 1.0
                        }
                    ]
                }
            ]
        }"#;

        let bundle_json = validate_and_resolve_document_impl(doc).expect("resolve bundle");
        assert!(bundle_json.contains("\"MONOPHYLETIC\""));

        let at_1800 = resolve_vernacular_at_year_impl(doc, "v1", Some(1800)).expect("at 1800");
        assert!(at_1800.contains("\"MONOPHYLETIC\""));

        let at_1000 = resolve_vernacular_at_year_impl(doc, "v1", Some(1000)).expect("at 1000");
        assert!(at_1000.contains("\"NON_PHYLOGENETIC\""));
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn wasm_atlas_supports_temporal_slicing_ancestors_and_mrca() {
        let doc = r#"{
            "schema_version": "0.1.0",
            "substrates": [
                { "code": "SUB:BAR.CARBON", "label_zh": "碳基", "description": "c", "examples": [] },
                { "code": "SUB:FLD.METEO", "label_zh": "氣象", "description": "m", "examples": [] }
            ],
            "environments": [
                { "code": "ENV:STD_BARYON_3D", "label_zh": "3D", "description": "3d" }
            ],
            "roots": [
                {
                    "id": "r1",
                    "name": "Terra",
                    "origin": { "origin_class": "PRIMARY_ABIOGENESIS" },
                    "primary_substrate": "SUB:BAR.CARBON",
                    "native_environment": "ENV:STD_BARYON_3D",
                    "summary": "terra",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                },
                {
                    "id": "r2",
                    "name": "Atmos",
                    "origin": { "origin_class": "PRIMARY_ABIOGENESIS" },
                    "primary_substrate": "SUB:FLD.METEO",
                    "native_environment": "ENV:STD_BARYON_3D",
                    "summary": "atmos",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                }
            ],
            "clades": [
                {
                    "id": "c_amniota",
                    "root_id": "r1",
                    "name": "Amniota",
                    "substrate": "SUB:BAR.CARBON",
                    "environment": "ENV:STD_BARYON_3D",
                    "life_criteria": {
                        "boundary_maintenance": true,
                        "metabolism_or_info_flux": true,
                        "adaptive_response": true,
                        "descent_with_modification": true
                    },
                    "summary": "amniota",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                },
                {
                    "id": "c_human",
                    "root_id": "r1",
                    "name": "Homo sapiens",
                    "substrate": "SUB:BAR.CARBON",
                    "environment": "ENV:STD_BARYON_3D",
                    "life_criteria": {
                        "boundary_maintenance": true,
                        "metabolism_or_info_flux": true,
                        "adaptive_response": true,
                        "descent_with_modification": true
                    },
                    "summary": "human",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                },
                {
                    "id": "c_dragon_eu",
                    "root_id": "r1",
                    "name": "Draco europaeus",
                    "substrate": "SUB:BAR.CARBON",
                    "environment": "ENV:STD_BARYON_3D",
                    "life_criteria": {
                        "boundary_maintenance": true,
                        "metabolism_or_info_flux": true,
                        "adaptive_response": true,
                        "descent_with_modification": true
                    },
                    "summary": "eu dragon",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                },
                {
                    "id": "c_lung",
                    "root_id": "r2",
                    "name": "Lung",
                    "substrate": "SUB:FLD.METEO",
                    "environment": "ENV:STD_BARYON_3D",
                    "life_criteria": {
                        "boundary_maintenance": true,
                        "metabolism_or_info_flux": true,
                        "adaptive_response": true,
                        "descent_with_modification": true
                    },
                    "summary": "lung",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                }
            ],
            "edges": [
                {
                    "id": "e1",
                    "source": { "source_type": "Clade", "source_id": "c_amniota" },
                    "target_id": "c_human",
                    "edge_type": "VERTICAL_DESCENT",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                },
                {
                    "id": "e2",
                    "source": { "source_type": "Clade", "source_id": "c_amniota" },
                    "target_id": "c_dragon_eu",
                    "edge_type": "VERTICAL_DESCENT",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                }
            ],
            "vernaculars": [
                {
                    "id": "v_dragon",
                    "term": "Dragon / 龍",
                    "language_or_culture": "mixed",
                    "mappings": [
                        {
                            "target": { "target_type": "Clade", "target_id": "c_lung" },
                            "era_span": { "start_year": 500, "end_year": null, "label": "5c-present" },
                            "confidence": 0.65
                        },
                        {
                            "target": { "target_type": "Clade", "target_id": "c_dragon_eu" },
                            "era_span": { "start_year": 1200, "end_year": 1600, "label": "12c-16c" },
                            "confidence": 0.55
                        }
                    ]
                }
            ]
        }"#;

        let bundle_json = validate_and_resolve_document_impl(doc).expect("resolve bundle");
        let atlas = WasmAtlas::build_from_bundle_json(&bundle_json).expect("build atlas");

        let all_eras: serde_json::Value =
            serde_json::from_str(&atlas.resolve_vernacular_impl("v_dragon", None).unwrap())
                .unwrap();
        assert_eq!(
            all_eras["resolved"]["computed_phylogenetic_grade"],
            "POLYPHYLETIC"
        );
        assert_eq!(
            all_eras["active_target_ids"],
            json!(["c_dragon_eu", "c_lung"])
        );

        let at_600: serde_json::Value = serde_json::from_str(
            &atlas
                .resolve_vernacular_impl("v_dragon", Some(600))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            at_600["resolved"]["computed_phylogenetic_grade"],
            "MONOPHYLETIC"
        );
        assert_eq!(at_600["active_target_ids"], json!(["c_lung"]));

        let at_1400: serde_json::Value = serde_json::from_str(
            &atlas
                .resolve_vernacular_impl("v_dragon", Some(1400))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(
            at_1400["resolved"]["computed_phylogenetic_grade"],
            "POLYPHYLETIC"
        );

        let ancestors: serde_json::Value =
            serde_json::from_str(&atlas.backbone_ancestors_impl("c_human").unwrap()).unwrap();
        assert_eq!(ancestors, json!(["c_amniota", "c_human"]));

        let mrca: serde_json::Value = serde_json::from_str(
            &atlas
                .compute_mrca_and_grade_impl(r#"["c_human","c_dragon_eu"]"#)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(mrca["grade"], "POLYPHYLETIC");
        assert_eq!(mrca["mrca_clade_ids"], json!(["c_amniota"]));
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn wasm_validate_draft_checks_toml_json_and_invariants() {
        let base_doc = r#"{
            "schema_version": "0.1.0",
            "substrates": [
                { "code": "SUB:BAR.CARBON", "label_zh": "碳基", "description": "c", "examples": [] },
                { "code": "SUB:FLD.METEO", "label_zh": "氣象", "description": "m", "examples": [] }
            ],
            "environments": [
                { "code": "ENV:STD_BARYON_3D", "label_zh": "3D", "description": "3d" }
            ],
            "roots": [
                {
                    "id": "FOO-RT-000001",
                    "name": "ROOT-Terra",
                    "origin": { "origin_class": "PRIMARY_ABIOGENESIS" },
                    "primary_substrate": "SUB:BAR.CARBON",
                    "native_environment": "ENV:STD_BARYON_3D",
                    "summary": "terra",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                },
                {
                    "id": "FOO-RT-000002",
                    "name": "ROOT-Atmos",
                    "origin": { "origin_class": "PRIMARY_ABIOGENESIS" },
                    "primary_substrate": "SUB:FLD.METEO",
                    "native_environment": "ENV:STD_BARYON_3D",
                    "summary": "atmos",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                }
            ],
            "clades": [
                {
                    "id": "FOO-CL-000001",
                    "root_id": "FOO-RT-000001",
                    "name": "Amniota",
                    "substrate": "SUB:BAR.CARBON",
                    "environment": "ENV:STD_BARYON_3D",
                    "life_criteria": {
                        "boundary_maintenance": true,
                        "metabolism_or_info_flux": true,
                        "adaptive_response": true,
                        "descent_with_modification": true
                    },
                    "summary": "amniota",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                },
                {
                    "id": "FOO-CL-000002",
                    "root_id": "FOO-RT-000001",
                    "name": "Homo sapiens",
                    "substrate": "SUB:BAR.CARBON",
                    "environment": "ENV:STD_BARYON_3D",
                    "life_criteria": {
                        "boundary_maintenance": true,
                        "metabolism_or_info_flux": true,
                        "adaptive_response": true,
                        "descent_with_modification": true
                    },
                    "summary": "human",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                },
                {
                    "id": "FOO-CL-000005",
                    "root_id": "FOO-RT-000002",
                    "name": "Lung",
                    "substrate": "SUB:FLD.METEO",
                    "environment": "ENV:STD_BARYON_3D",
                    "life_criteria": {
                        "boundary_maintenance": true,
                        "metabolism_or_info_flux": true,
                        "adaptive_response": true,
                        "descent_with_modification": true
                    },
                    "summary": "lung",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                }
            ],
            "edges": [
                {
                    "id": "FOO-ED-000002",
                    "source": { "source_type": "Clade", "source_id": "FOO-CL-000001" },
                    "target_id": "FOO-CL-000002",
                    "edge_type": "VERTICAL_DESCENT",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                }
            ],
            "appendices": [
                {
                    "id": "FOO-AP-000004",
                    "name": "Frozen Oracle",
                    "category": "AUTONOMOUS_SINGLETON_ARTIFACT",
                    "substrate": "SUB:BAR.CARBON",
                    "environment": "ENV:STD_BARYON_3D",
                    "life_criteria": {
                        "boundary_maintenance": true,
                        "metabolism_or_info_flux": true,
                        "adaptive_response": true,
                        "descent_with_modification": false
                    },
                    "summary": "oracle",
                    "epistemic": { "status": "RESOLVED", "confidence": 1.0, "evidence_ids": [] }
                }
            ]
        }"#;

        let bundle_json = validate_and_resolve_document_impl(base_doc).expect("resolve base");
        let atlas = WasmAtlas::build_from_bundle_json(&bundle_json).expect("build atlas");

        // 1. Valid TOML draft merged onto base doc.
        let valid_toml = r#"
schema_version = "0.1.0"

[[clades]]
id = "FOO-CL-900001"
root_id = "FOO-RT-000001"
name = "Yeti (hyp.)"
substrate = "SUB:BAR.CARBON"
environment = "ENV:STD_BARYON_3D"
summary = "Hypothetical highland hominid."

[clades.life_criteria]
boundary_maintenance = true
metabolism_or_info_flux = true
adaptive_response = true
descent_with_modification = true

[clades.epistemic]
status = "HYPOTHETICAL"
confidence = 0.1
falsifiable_predictions = ["Alpine eDNA surveys would recover distinct primate haplotypes."]
evidence_ids = []

[[edges]]
id = "FOO-ED-900001"
target_id = "FOO-CL-900001"
edge_type = "VERTICAL_DESCENT"

[edges.source]
source_type = "Clade"
source_id = "FOO-CL-000001"

[edges.epistemic]
status = "HYPOTHETICAL"
confidence = 0.1
falsifiable_predictions = ["Skeletal remains would nest inside Amniota."]
evidence_ids = []

[[vernaculars]]
id = "FOO-VN-900001"
term = "Yeti / 雪人"
language_or_culture = "Himalayan"

[[vernaculars.mappings]]
confidence = 0.4
[vernaculars.mappings.target]
target_type = "Clade"
target_id = "FOO-CL-900001"
[vernaculars.mappings.era_span]
start_year = 1832
label = "19c-present"
"#;
        let ok_toml: serde_json::Value =
            serde_json::from_str(&atlas.validate_draft_impl(valid_toml, "auto", true)).unwrap();
        assert_eq!(ok_toml["ok"], true);
        assert_eq!(ok_toml["format_used"], "toml");
        assert_eq!(
            ok_toml["draft_vernacular_results"][0]["grade"],
            "MONOPHYLETIC"
        );

        // 2. Valid JSON draft with 2-component composite.
        let valid_json = r#"{
            "schema_version": "0.1.0",
            "composites": [
                {
                    "id": "FOO-CP-900001",
                    "name": "Chimera",
                    "kind": "CHIMERA",
                    "components": [
                        { "entity": { "component_type": "Clade", "component_id": "FOO-CL-000002" }, "role": "host", "status": "ACTIVE" },
                        { "entity": { "component_type": "Appendix", "component_id": "FOO-AP-000004" }, "role": "oracle", "status": "ACTIVE" }
                    ],
                    "summary": "chimera",
                    "epistemic": { "status": "RESOLVED", "confidence": 0.5, "evidence_ids": [] }
                }
            ]
        }"#;
        let ok_json: serde_json::Value =
            serde_json::from_str(&atlas.validate_draft_impl(valid_json, "auto", true)).unwrap();
        assert_eq!(ok_json["ok"], true);
        assert_eq!(ok_json["format_used"], "json");

        // 3. INV-DAG-ACYCLIC cycle error.
        let cycle_toml = r#"
schema_version = "0.1.0"
[[edges]]
id = "FOO-ED-900002"
target_id = "FOO-CL-000001"
edge_type = "VERTICAL_DESCENT"
[edges.source]
source_type = "Clade"
source_id = "FOO-CL-000002"
[edges.epistemic]
status = "RESOLVED"
confidence = 1.0
evidence_ids = []
"#;
        let err_cycle: serde_json::Value =
            serde_json::from_str(&atlas.validate_draft_impl(cycle_toml, "toml", true)).unwrap();
        assert_eq!(err_cycle["ok"], false);
        assert_eq!(err_cycle["rule"], "INV-DAG-ACYCLIC");

        // 4. INV-BACKBONE-SAME-ROOT cross-root error.
        let cross_root_toml = r#"
schema_version = "0.1.0"
[[edges]]
id = "FOO-ED-900003"
target_id = "FOO-CL-000005"
edge_type = "VERTICAL_DESCENT"
[edges.source]
source_type = "Clade"
source_id = "FOO-CL-000002"
[edges.epistemic]
status = "RESOLVED"
confidence = 1.0
evidence_ids = []
"#;
        let err_cross: serde_json::Value =
            serde_json::from_str(&atlas.validate_draft_impl(cross_root_toml, "toml", true))
                .unwrap();
        assert_eq!(err_cross["ok"], false);
        assert_eq!(err_cross["rule"], "INV-BACKBONE-SAME-ROOT");

        // 5. INV-EPISTEMIC-PREDICTION empty falsifiable_predictions.
        let pred_toml = r#"
schema_version = "0.1.0"
[[clades]]
id = "FOO-CL-900002"
root_id = "FOO-RT-000001"
name = "Unfalsifiable"
substrate = "SUB:BAR.CARBON"
environment = "ENV:STD_BARYON_3D"
summary = "missing prediction"
[clades.life_criteria]
boundary_maintenance = true
metabolism_or_info_flux = true
adaptive_response = true
descent_with_modification = true
[clades.epistemic]
status = "HYPOTHETICAL"
confidence = 0.2
falsifiable_predictions = []
evidence_ids = []
"#;
        let err_pred: serde_json::Value =
            serde_json::from_str(&atlas.validate_draft_impl(pred_toml, "toml", true)).unwrap();
        assert_eq!(err_pred["ok"], false);
        assert_eq!(err_pred["rule"], "INV-EPISTEMIC-PREDICTION");

        // 6. INV-COMPUTED-GRADE-READONLY forbidden field on RawVernacularInput.
        let readonly_json = r#"{
            "schema_version": "0.1.0",
            "vernaculars": [
                {
                    "id": "FOO-VN-900002",
                    "term": "Spoof",
                    "language_or_culture": "test",
                    "computed_phylogenetic_grade": "MONOPHYLETIC",
                    "mappings": [
                        {
                            "target": { "target_type": "Clade", "target_id": "FOO-CL-000002" },
                            "era_span": { "label": "modern" },
                            "confidence": 1.0
                        }
                    ]
                }
            ]
        }"#;
        let err_ro: serde_json::Value =
            serde_json::from_str(&atlas.validate_draft_impl(readonly_json, "json", true)).unwrap();
        assert_eq!(err_ro["ok"], false);
        assert_eq!(err_ro["rule"], "INV-COMPUTED-GRADE-READONLY");

        // 7. INV-COMPOSITE-MIN-TWO single-component composite.
        let min_two_json = r#"{
            "schema_version": "0.1.0",
            "composites": [
                {
                    "id": "FOO-CP-900002",
                    "name": "Solo",
                    "kind": "CHIMERA",
                    "components": [
                        { "entity": { "component_type": "Clade", "component_id": "FOO-CL-000002" }, "role": "only", "status": "ACTIVE" }
                    ],
                    "summary": "too few",
                    "epistemic": { "status": "RESOLVED", "confidence": 0.5, "evidence_ids": [] }
                }
            ]
        }"#;
        let err_comp: serde_json::Value =
            serde_json::from_str(&atlas.validate_draft_impl(min_two_json, "json", true)).unwrap();
        assert_eq!(err_comp["ok"], false);
        assert_eq!(err_comp["rule"], "INV-COMPOSITE-MIN-TWO");
    }
}
