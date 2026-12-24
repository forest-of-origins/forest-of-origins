//! WebAssembly bindings exposing `foo-core` and `foo-graph` checks to browsers.

use foo_core::{EdgeType, PhylogeneticEdge, SCHEMA_VERSION};
use foo_graph::FooGraph;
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
}
