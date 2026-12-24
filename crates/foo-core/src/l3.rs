use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ids::GuildId;

/// L3 cross-tree, non-phylogenetic ecological niche or functional tag (`AX-07`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct EcologicalGuild {
    pub id: GuildId,
    pub label: String,
    #[serde(default)]
    pub label_zh: Option<String>,
    pub description: String,
}
