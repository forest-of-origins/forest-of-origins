//! Core L0–L4 domain types and compile-time invariants for Forest of Origins (`FOO-Spec`).

pub mod document;
pub mod epistemic;
pub mod ids;
pub mod l0;
pub mod non_empty;
pub mod phylo;

pub use document::{FooDocument, SCHEMA_VERSION, document_json_schema};
pub use epistemic::{EpistemicProfile, LifeCriteriaVector};
pub use ids::{
    AgentId, AppendixId, CladeId, EnvironmentCode, EvidenceId, GuildId, RootId, SubstrateCode,
    VernacularId,
};
pub use l0::{PlaneEnvironmentEntry, SubstrateEntry};
pub use non_empty::NonEmpty;
pub use phylo::{ConditionKind, EdgeSource, EdgeType, EntityRef, OriginClass, PhylogeneticEdge};

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_edge() -> PhylogeneticEdge {
        PhylogeneticEdge {
            id: "FOO-EDGE-000001".into(),
            source: EdgeSource::Root(RootId("FOO-RT-000001".into())),
            target_id: CladeId("FOO-CL-000001".into()),
            edge_type: EdgeType::VerticalDescent,
            weight: Some(1.0),
            epistemic: EpistemicProfile::IncertaeSedis {
                confidence: 0.4,
                sensory_bandwidth_gap: "EM band above 10^15 Hz".into(),
                falsifiable_predictions: NonEmpty::try_from(vec!["Detects ion trail".into()])
                    .expect("non-empty predictions"),
                evidence_ids: vec![EvidenceId("FOO-EV-000001".into())],
            },
        }
    }

    #[test]
    fn backbone_classification_matches_spec() {
        assert!(EdgeType::VerticalDescent.is_backbone());
        assert!(EdgeType::HybridOrigin.is_backbone());
        assert!(EdgeType::MemeticBranch.is_backbone());
        assert!(!EdgeType::HorizontalTransfer.is_backbone());
        assert!(!EdgeType::EngineeredBy.is_backbone());
    }

    #[test]
    fn nonempty_rejects_empty_epistemic_and_post_somatic_collections() {
        let empty_epistemic = r#"{
            "status": "INCERTAE_SEDIS",
            "confidence": 0.2,
            "sensory_bandwidth_gap": "unknown",
            "falsifiable_predictions": [],
            "evidence_ids": []
        }"#;
        assert!(serde_json::from_str::<EpistemicProfile>(empty_epistemic).is_err());

        let empty_host = r#"{
            "condition_type": "POST_SOMATIC_MORPH",
            "eligible_host_clade_ids": []
        }"#;
        assert!(serde_json::from_str::<ConditionKind>(empty_host).is_err());
    }

    #[test]
    fn document_roundtrips_json_and_toml() {
        let doc = FooDocument {
            schema_version: SCHEMA_VERSION.into(),
            substrates: vec![SubstrateEntry {
                code: SubstrateCode("SUB:BAR.CARBON".into()),
                label_zh: "重子碳基化學".into(),
                description: "碳鏈高分子＋水溶劑（地球型標準生命）".into(),
                examples: vec!["人類".into()],
            }],
            environments: vec![PlaneEnvironmentEntry {
                code: EnvironmentCode("ENV:STD_BARYON_3D".into()),
                label_zh: "常規三維重子宇宙".into(),
                description: "常規三維重子宇宙，地球所在環境".into(),
            }],
            edges: vec![sample_edge()],
        };

        let json = serde_json::to_string_pretty(&doc).expect("serialize json");
        let parsed_json: FooDocument = serde_json::from_str(&json).expect("deserialize json");
        assert_eq!(parsed_json, doc);

        let toml_text = toml::to_string_pretty(&doc).expect("serialize toml");
        let parsed_toml: FooDocument = toml::from_str(&toml_text).expect("deserialize toml");
        assert_eq!(parsed_toml, doc);
    }

    #[test]
    fn generated_schema_contains_min_items_for_non_empty() {
        let schema = document_json_schema();
        let value = serde_json::to_value(schema).expect("schema to json");
        let encoded = serde_json::to_string(&value).expect("serialize schema");
        assert!(encoded.contains("\"minItems\":1"));
    }

    #[test]
    fn life_criteria_detects_unknown_axis() {
        let unknown = LifeCriteriaVector {
            boundary_maintenance: Some(true),
            metabolism_or_info_flux: Some(true),
            adaptive_response: None,
            descent_with_modification: Some(true),
        };
        assert!(unknown.has_unknown_axis());

        let known = LifeCriteriaVector {
            boundary_maintenance: Some(true),
            metabolism_or_info_flux: Some(true),
            adaptive_response: Some(true),
            descent_with_modification: Some(false),
        };
        assert!(!known.has_unknown_axis());
    }
}
