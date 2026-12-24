//! WebAssembly bindings exposing `foo-core` and `foo-graph` checks to browsers.

use foo_core::{EdgeType, FooDocument, PhylogeneticEdge, SCHEMA_VERSION};
use foo_graph::{FooGraph, validate_and_resolve};
use wasm_bindgen::prelude::*;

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
}
