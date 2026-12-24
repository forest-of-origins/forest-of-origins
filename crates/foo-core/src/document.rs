use schemars::{JsonSchema, Schema, schema_for};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::l0::{PlaneEnvironmentEntry, SubstrateEntry};
use crate::phylo::PhylogeneticEdge;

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
    pub edges: Vec<PhylogeneticEdge>,
}

impl FooDocument {
    pub fn empty() -> Self {
        Self {
            schema_version: SCHEMA_VERSION.to_owned(),
            substrates: Vec::new(),
            environments: Vec::new(),
            edges: Vec::new(),
        }
    }
}

/// Generates the canonical JSON Schema for [`FooDocument`].
pub fn document_json_schema() -> Schema {
    schema_for!(FooDocument)
}
