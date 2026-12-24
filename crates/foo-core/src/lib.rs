//! Core L0–L4 domain types and compile-time invariants for Forest of Origins (`FOO-Spec`).
//!
//! # Compile-Time Invariant Doctests
//!
//! `INV-NO-ABIOTIC-IN-CLADE`: `AppendixId` cannot be passed as `PhylogeneticEdge.target_id`:
//! ```compile_fail,E0308
//! use foo_core::{
//!     AppendixId, EdgeId, EdgeSource, EdgeType, EpistemicProfile, PhylogeneticEdge, RootId,
//! };
//! let _edge = PhylogeneticEdge {
//!     id: EdgeId("FOO-ED-000001".into()),
//!     source: EdgeSource::Root(RootId("FOO-RT-000001".into())),
//!     target_id: AppendixId("FOO-AP-000001".into()),
//!     edge_type: EdgeType::VerticalDescent,
//!     weight: None,
//!     epistemic: EpistemicProfile::Resolved {
//!         confidence: 1.0,
//!         evidence_ids: vec![],
//!     },
//! };
//! ```
//!
//! `INV-POST-SOMATIC-HOST`: `ConditionKind::PostSomaticMorph` requires `NonEmpty<CladeId>`, not `Vec<CladeId>`:
//! ```compile_fail,E0308
//! use foo_core::{CladeId, ConditionKind};
//! let _kind = ConditionKind::PostSomaticMorph {
//!     eligible_host_clade_ids: Vec::<CladeId>::new(),
//! };
//! ```
//!
//! `INV-ENGINEERED-CROSSREF`: `OriginClass::SecondaryEngineeredOrigin` requires `creator_ref`:
//! ```compile_fail,E0063
//! use foo_core::OriginClass;
//! let _origin = OriginClass::SecondaryEngineeredOrigin {};
//! ```
//!
//! `INV-COMPUTED-GRADE-READONLY`: `RawVernacularInput` cannot carry `computed_phylogenetic_grade`:
//! ```compile_fail,E0560
//! use foo_core::{
//!     EraSpan, NonEmpty, PhylogeneticGrade, RawVernacularInput, VernacularId, VernacularMapping,
//!     VernacularTargetRef, CladeId,
//! };
//! let mapping = VernacularMapping {
//!     target: VernacularTargetRef::Clade(CladeId("FOO-CL-000001".into())),
//!     era_span: EraSpan { start_year: None, end_year: None, label: "all".into() },
//!     confidence: 1.0,
//!     notes: None,
//!     evidence_ids: vec![],
//! };
//! let _raw = RawVernacularInput {
//!     id: VernacularId("FOO-VN-000001".into()),
//!     term: "test".into(),
//!     language_or_culture: "en".into(),
//!     mappings: NonEmpty::try_from(vec![mapping]).unwrap(),
//!     computed_phylogenetic_grade: PhylogeneticGrade::Monophyletic,
//! };
//! ```

pub mod document;
pub mod epistemic;
pub mod ids;
pub mod l0;
pub mod l1;
pub mod l2;
pub mod l3;
pub mod l4;
pub mod non_empty;

pub use document::{FooDocument, ResolvedBundle, SCHEMA_VERSION, document_json_schema};
pub use epistemic::{EpistemicProfile, LifeCriteriaVector};
pub use ids::{
    AgentId, AppendixId, CladeId, CompositeId, ConditionId, EdgeId, EnvironmentCode, EvidenceId,
    GuildId, RootId, SubstrateCode, VernacularId,
};
pub use l0::{PlaneEnvironmentEntry, SubstrateEntry};
pub use l1::{
    CladeNode, EdgeSource, EdgeType, EntityRef, OriginClass, OriginRoot, PhylogeneticEdge,
};
pub use l2::{
    AppendixCategory, AppendixRecord, CausalAgent, ComponentRef, ComponentStatus,
    CompositeComponent, CompositeEntity, CompositeError, CompositeKind, ConditionKind,
    ConditionOverlay,
};
pub use l3::EcologicalGuild;
pub use l4::{
    EraSpan, EvidenceRecord, PhylogeneticGrade, RawVernacularInput, ResolvedVernacular,
    VernacularMapping, VernacularTargetRef,
};
pub use non_empty::NonEmpty;

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_epistemic() -> EpistemicProfile {
        EpistemicProfile::IncertaeSedis {
            confidence: 0.4,
            sensory_bandwidth_gap: "EM band above 10^15 Hz".into(),
            falsifiable_predictions: NonEmpty::try_from(vec!["Detects ion trail".into()])
                .expect("non-empty predictions"),
            evidence_ids: vec![EvidenceId("FOO-EV-000001".into())],
        }
    }

    fn sample_edge() -> PhylogeneticEdge {
        PhylogeneticEdge {
            id: EdgeId("FOO-ED-000001".into()),
            source: EdgeSource::Root(RootId("FOO-RT-000001".into())),
            target_id: CladeId("FOO-CL-000001".into()),
            edge_type: EdgeType::VerticalDescent,
            weight: Some(1.0),
            epistemic: sample_epistemic(),
        }
    }

    fn active_component(entity: ComponentRef, role: &str) -> CompositeComponent {
        CompositeComponent {
            entity,
            role: role.into(),
            status: ComponentStatus::Active,
        }
    }

    #[test]
    fn edge_classification_matches_spec() {
        assert!(EdgeType::VerticalDescent.is_backbone());
        assert!(EdgeType::HybridOrigin.is_backbone());
        assert!(EdgeType::MemeticBranch.is_backbone());
        assert!(!EdgeType::HorizontalTransfer.is_backbone());
        assert!(!EdgeType::EngineeredBy.is_backbone());

        assert!(EdgeType::VerticalDescent.requires_same_root());
        assert!(EdgeType::HybridOrigin.requires_same_root());
        assert!(!EdgeType::MemeticBranch.requires_same_root());
        assert!(!EdgeType::HorizontalTransfer.requires_same_root());
        assert!(!EdgeType::EngineeredBy.requires_same_root());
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
    fn composite_smart_constructor_enforces_inv_composite_min_two() {
        let c1 = ComponentRef::Clade(CladeId("FOO-CL-000001".into()));
        let a1 = ComponentRef::Appendix(AppendixId("FOO-AP-000001".into()));

        assert_eq!(
            CompositeEntity::try_new(
                CompositeId("FOO-CP-000001".into()),
                "Too Few".into(),
                None,
                CompositeKind::EmbodiedVessel,
                vec![active_component(c1.clone(), "mind")],
                vec![],
                "invalid".into(),
                sample_epistemic(),
            ),
            Err(CompositeError::TooFewComponents(1))
        );

        let dormant = CompositeComponent {
            entity: a1.clone(),
            role: "vessel".into(),
            status: ComponentStatus::Dormant,
        };
        assert_eq!(
            CompositeEntity::try_new(
                CompositeId("FOO-CP-000001".into()),
                "Inactive".into(),
                None,
                CompositeKind::EmbodiedVessel,
                vec![active_component(c1.clone(), "mind"), dormant],
                vec![],
                "invalid".into(),
                sample_epistemic(),
            ),
            Err(CompositeError::InactiveComponent(a1.clone()))
        );

        assert_eq!(
            CompositeEntity::try_new(
                CompositeId("FOO-CP-000001".into()),
                "Duplicate".into(),
                None,
                CompositeKind::EmbodiedVessel,
                vec![
                    active_component(c1.clone(), "mind"),
                    active_component(c1.clone(), "host"),
                ],
                vec![],
                "invalid".into(),
                sample_epistemic(),
            ),
            Err(CompositeError::DuplicateComponentSource(c1.clone()))
        );

        let valid = CompositeEntity::try_new(
            CompositeId("FOO-CP-000001".into()),
            "Embodied Guardian".into(),
            Some("棲宿守護載體".into()),
            CompositeKind::EmbodiedVessel,
            vec![
                active_component(c1, "inhabiting intelligence"),
                active_component(a1, "clay vessel"),
            ],
            vec![GuildId("FOO-GD-000001".into())],
            "valid".into(),
            sample_epistemic(),
        )
        .expect("valid composite");
        assert_eq!(valid.components().len(), 2);

        let json = serde_json::to_string(&valid).expect("serialize composite");
        let parsed: CompositeEntity = serde_json::from_str(&json).expect("deserialize composite");
        assert_eq!(parsed, valid);
    }

    #[test]
    fn raw_vernacular_rejects_computed_grade_field() {
        let json = r#"{
            "id": "FOO-VN-000001",
            "term": "Dragon",
            "language_or_culture": "en",
            "computed_phylogenetic_grade": "POLYPHYLETIC",
            "mappings": [{
                "target": { "target_type": "Clade", "target_id": "FOO-CL-000001" },
                "era_span": { "start_year": 1200, "end_year": 1600, "label": "12c-16c" },
                "confidence": 0.6,
                "evidence_ids": []
            }]
        }"#;
        assert!(serde_json::from_str::<RawVernacularInput>(json).is_err());

        let toml_text = r#"
id = "FOO-VN-000001"
term = "Dragon"
language_or_culture = "en"
computed_phylogenetic_grade = "POLYPHYLETIC"

[[mappings]]
era_span = { start_year = 1200, end_year = 1600, label = "12c-16c" }
confidence = 0.6

[mappings.target]
target_type = "Clade"
target_id = "FOO-CL-000001"
"#;
        assert!(toml::from_str::<RawVernacularInput>(toml_text).is_err());
    }

    #[test]
    fn era_span_contains_year_handles_open_and_closed_bounds() {
        let closed = EraSpan {
            start_year: Some(1200),
            end_year: Some(1600),
            label: "12c-16c".into(),
        };
        assert!(!closed.contains_year(1199));
        assert!(closed.contains_year(1200));
        assert!(closed.contains_year(1600));
        assert!(!closed.contains_year(1601));

        let open_end = EraSpan {
            start_year: Some(500),
            end_year: None,
            label: "5c-present".into(),
        };
        assert!(!open_end.contains_year(499));
        assert!(open_end.contains_year(500));
        assert!(open_end.contains_year(2026));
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
            roots: vec![],
            clades: vec![],
            edges: vec![sample_edge()],
            composites: vec![],
            agents: vec![],
            conditions: vec![],
            appendices: vec![],
            guilds: vec![],
            evidence: vec![],
            vernaculars: vec![],
        };

        let json = serde_json::to_string_pretty(&doc).expect("serialize json");
        let parsed_json: FooDocument = serde_json::from_str(&json).expect("deserialize json");
        assert_eq!(parsed_json, doc);

        let toml_text = toml::to_string_pretty(&doc).expect("serialize toml");
        let parsed_toml: FooDocument = toml::from_str(&toml_text).expect("deserialize toml");
        assert_eq!(parsed_toml, doc);
    }

    #[test]
    fn generated_schema_contains_min_items_constraints() {
        let schema = document_json_schema();
        let value = serde_json::to_value(schema).expect("schema to json");
        let encoded = serde_json::to_string(&value).expect("serialize schema");
        assert!(encoded.contains("\"minItems\":1"));
        assert!(encoded.contains("\"minItems\":2"));
    }
}
