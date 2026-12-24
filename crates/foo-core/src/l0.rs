use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ids::{EnvironmentCode, SubstrateCode};

/// An L0 physical substrate registry record (media attribute, not an ancestor).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct SubstrateEntry {
    pub code: SubstrateCode,
    pub label_zh: String,
    pub description: String,
    #[serde(default)]
    pub examples: Vec<String>,
}

/// An L0 plane or physical environment parameter record (habitat, not a clade).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct PlaneEnvironmentEntry {
    pub code: EnvironmentCode,
    pub label_zh: String,
    pub description: String,
}
