use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::epistemic::{EpistemicProfile, LifeCriteriaVector};
use crate::ids::{CladeId, CompositeId, EdgeId, EnvironmentCode, GuildId, RootId, SubstrateCode};

/// Reference to an entity capable of acting as a creator (`INV-ENGINEERED-CROSSREF`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "entity_type", content = "entity_id")]
#[ts(export)]
pub enum EntityRef {
    CladeNode(CladeId),
    CompositeEntity(CompositeId),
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

/// An independent origin lineage root in L1 (e.g., `ROOT-Terra`, `ROOT-Synth-Logos`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct OriginRoot {
    pub id: RootId,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    pub origin: OriginClass,
    pub primary_substrate: SubstrateCode,
    pub native_environment: EnvironmentCode,
    /// Optional host clades sustaining memetic or dependent ecologies (RFC 0001 §1).
    #[serde(default)]
    pub host_ecology_refs: Vec<CladeId>,
    pub summary: String,
    pub epistemic: EpistemicProfile,
}

/// A rankless *`PhyloCode`*-style nested clade node in L1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct CladeNode {
    pub id: CladeId,
    pub root_id: RootId,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    pub substrate: SubstrateCode,
    pub environment: EnvironmentCode,
    pub life_criteria: LifeCriteriaVector,
    #[serde(default)]
    pub guild_ids: Vec<GuildId>,
    pub summary: String,
    pub epistemic: EpistemicProfile,
}

/// Typed source endpoint for a phylogenetic edge (excludes `AppendixId` per `INV-NO-ABIOTIC-IN-CLADE`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "source_type", content = "source_id")]
#[ts(export)]
pub enum EdgeSource {
    Clade(CladeId),
    Root(RootId),
    Composite(CompositeId),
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
    /// Returns `true` for backbone inheritance edges checked by `INV-DAG-ACYCLIC` and MRCA.
    pub fn is_backbone(self) -> bool {
        matches!(
            self,
            Self::VerticalDescent | Self::HybridOrigin | Self::MemeticBranch
        )
    }

    /// Returns `true` for edges constrained by `INV-BACKBONE-SAME-ROOT`.
    pub fn requires_same_root(self) -> bool {
        matches!(self, Self::VerticalDescent | Self::HybridOrigin)
    }
}

/// Directed L1 edge enforcing `INV-NO-ABIOTIC-IN-CLADE` (`target_id: CladeId`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct PhylogeneticEdge {
    pub id: EdgeId,
    pub source: EdgeSource,
    pub target_id: CladeId,
    pub edge_type: EdgeType,
    #[serde(default)]
    pub weight: Option<f64>,
    pub epistemic: EpistemicProfile,
}
