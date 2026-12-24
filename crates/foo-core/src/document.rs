use schemars::{JsonSchema, Schema, schema_for};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::l0::{PlaneEnvironmentEntry, SubstrateEntry};
use crate::l1::{CladeNode, OriginRoot, PhylogeneticEdge};
use crate::l2::{AppendixRecord, CausalAgent, CompositeEntity, ConditionOverlay};
use crate::l3::EcologicalGuild;
use crate::l4::{EvidenceRecord, RawVernacularInput, ResolvedVernacular};

/// Current schema version emitted by `foo-core` and validated across `data/**/*.toml`.
pub const SCHEMA_VERSION: &str = "0.1.0";

/// Top-level `GitOps` TOML/JSON document for the `FOO-Spec` corpus.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct FooDocument {
    pub schema_version: String,
    #[serde(default)]
    pub substrates: Vec<SubstrateEntry>,
    #[serde(default)]
    pub environments: Vec<PlaneEnvironmentEntry>,
    #[serde(default)]
    pub roots: Vec<OriginRoot>,
    #[serde(default)]
    pub clades: Vec<CladeNode>,
    #[serde(default)]
    pub edges: Vec<PhylogeneticEdge>,
    #[serde(default)]
    pub composites: Vec<CompositeEntity>,
    #[serde(default)]
    pub agents: Vec<CausalAgent>,
    #[serde(default)]
    pub conditions: Vec<ConditionOverlay>,
    #[serde(default)]
    pub appendices: Vec<AppendixRecord>,
    #[serde(default)]
    pub guilds: Vec<EcologicalGuild>,
    #[serde(default)]
    pub evidence: Vec<EvidenceRecord>,
    #[serde(default)]
    pub vernaculars: Vec<RawVernacularInput>,
}

impl FooDocument {
    pub fn empty() -> Self {
        Self {
            schema_version: SCHEMA_VERSION.to_owned(),
            substrates: Vec::new(),
            environments: Vec::new(),
            roots: Vec::new(),
            clades: Vec::new(),
            edges: Vec::new(),
            composites: Vec::new(),
            agents: Vec::new(),
            conditions: Vec::new(),
            appendices: Vec::new(),
            guilds: Vec::new(),
            evidence: Vec::new(),
            vernaculars: Vec::new(),
        }
    }

    /// Appends all layer collections from `other` into `self`.
    pub fn extend_from(&mut self, other: Self) {
        self.substrates.extend(other.substrates);
        self.environments.extend(other.environments);
        self.roots.extend(other.roots);
        self.clades.extend(other.clades);
        self.edges.extend(other.edges);
        self.composites.extend(other.composites);
        self.agents.extend(other.agents);
        self.conditions.extend(other.conditions);
        self.appendices.extend(other.appendices);
        self.guilds.extend(other.guilds);
        self.evidence.extend(other.evidence);
        self.vernaculars.extend(other.vernaculars);
    }
}

/// Validated, read-only output bundle emitted by `foo-graph` and `foo-cli build-bundle`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct ResolvedBundle {
    pub schema_version: String,
    pub substrates: Vec<SubstrateEntry>,
    pub environments: Vec<PlaneEnvironmentEntry>,
    pub roots: Vec<OriginRoot>,
    pub clades: Vec<CladeNode>,
    pub edges: Vec<PhylogeneticEdge>,
    pub composites: Vec<CompositeEntity>,
    pub agents: Vec<CausalAgent>,
    pub conditions: Vec<ConditionOverlay>,
    pub appendices: Vec<AppendixRecord>,
    pub guilds: Vec<EcologicalGuild>,
    pub evidence: Vec<EvidenceRecord>,
    pub vernaculars: Vec<ResolvedVernacular>,
}

impl ResolvedBundle {
    /// Converts this resolved bundle back into a raw [`FooDocument`] so `foo-graph`
    /// and `foo-wasm` can reconstruct the graph directly from `bundle.json`.
    pub fn to_raw_document(&self) -> FooDocument {
        FooDocument {
            schema_version: self.schema_version.clone(),
            substrates: self.substrates.clone(),
            environments: self.environments.clone(),
            roots: self.roots.clone(),
            clades: self.clades.clone(),
            edges: self.edges.clone(),
            composites: self.composites.clone(),
            agents: self.agents.clone(),
            conditions: self.conditions.clone(),
            appendices: self.appendices.clone(),
            guilds: self.guilds.clone(),
            evidence: self.evidence.clone(),
            vernaculars: self
                .vernaculars
                .iter()
                .map(|item| RawVernacularInput {
                    id: item.id.clone(),
                    term: item.term.clone(),
                    language_or_culture: item.language_or_culture.clone(),
                    mappings: item.mappings.clone(),
                })
                .collect(),
        }
    }
}

/// Generates the canonical JSON Schema for [`FooDocument`].
pub fn document_json_schema() -> Schema {
    schema_for!(FooDocument)
}
