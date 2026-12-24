use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ids::EvidenceId;
use crate::non_empty::NonEmpty;

/// Operational four-axis life criteria vector (`FOO-Spec` §3).
/// Each axis uses `Option<bool>` where `None` represents an unknown/unobserved axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(export)]
pub struct LifeCriteriaVector {
    pub boundary_maintenance: Option<bool>,
    pub metabolism_or_info_flux: Option<bool>,
    pub adaptive_response: Option<bool>,
    pub descent_with_modification: Option<bool>,
}

impl LifeCriteriaVector {
    pub fn has_unknown_axis(self) -> bool {
        self.boundary_maintenance.is_none()
            || self.metabolism_or_info_flux.is_none()
            || self.adaptive_response.is_none()
            || self.descent_with_modification.is_none()
    }
}

/// Epistemic status ledger enforcing `INV-EPISTEMIC-PREDICTION` at deserialization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export)]
pub enum EpistemicProfile {
    Resolved {
        confidence: f64,
        evidence_ids: Vec<EvidenceId>,
    },
    PartiallyMapped {
        confidence: f64,
        evidence_ids: Vec<EvidenceId>,
    },
    Hypothetical {
        confidence: f64,
        falsifiable_predictions: NonEmpty<String>,
        evidence_ids: Vec<EvidenceId>,
    },
    IncertaeSedis {
        confidence: f64,
        sensory_bandwidth_gap: String,
        falsifiable_predictions: NonEmpty<String>,
        evidence_ids: Vec<EvidenceId>,
    },
    SynonymDeprecated {
        reason: String,
    },
}
