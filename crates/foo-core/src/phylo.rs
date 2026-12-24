use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::epistemic::EpistemicProfile;
use crate::ids::{AgentId, CladeId, RootId};
use crate::non_empty::NonEmpty;

/// Reference to an entity capable of acting as a creator (`INV-ENGINEERED-CROSSREF`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "entity_type", content = "entity_id")]
#[ts(export)]
pub enum EntityRef {
    CladeNode(CladeId),
    CompositeEntity(String),
}

/// Origin category for an `OriginRoot`, enforcing `creator_ref` on engineered origins.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "origin_class", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export)]
pub enum OriginClass {
    PrimaryAbiogenesis,
    SecondaryEngineeredOrigin { creator_ref: EntityRef },
    MemeticEmergence,
    UnknownExternal,
}

/// Transformed or post-somatic overlay enforcing `INV-POST-SOMATIC-HOST`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "condition_type", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export)]
pub enum ConditionKind {
    AgentInducedState {
        causal_agent_id: AgentId,
        eligible_host_clade_ids: NonEmpty<CladeId>,
    },
    PostSomaticMorph {
        eligible_host_clade_ids: NonEmpty<CladeId>,
    },
    PhenotypicPlasticity {
        eligible_host_clade_ids: NonEmpty<CladeId>,
        trigger: String,
    },
}

/// Typed source endpoint for a phylogenetic edge.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "source_type", content = "source_id")]
#[ts(export)]
pub enum EdgeSource {
    Clade(CladeId),
    Root(RootId),
}

/// Relationship type between nodes in the L1 phylogenetic DAG.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export)]
pub enum EdgeType {
    VerticalDescent,
    HybridOrigin,
    HorizontalTransfer,
    MemeticBranch,
    EngineeredBy,
}

impl EdgeType {
    /// Returns `true` for backbone inheritance edges checked by `INV-DAG-ACYCLIC`.
    pub fn is_backbone(self) -> bool {
        matches!(
            self,
            Self::VerticalDescent | Self::HybridOrigin | Self::MemeticBranch
        )
    }
}

/// Directed L1 edge enforcing `INV-NO-ABIOTIC-IN-CLADE` (`target_id: CladeId`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct PhylogeneticEdge {
    pub id: String,
    pub source: EdgeSource,
    pub target_id: CladeId,
    pub edge_type: EdgeType,
    pub weight: Option<f64>,
    pub epistemic: EpistemicProfile,
}
