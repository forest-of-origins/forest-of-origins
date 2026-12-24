use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ids::{AppendixId, CladeId, CompositeId, ConditionId, EvidenceId, VernacularId};
use crate::non_empty::NonEmpty;

/// L4 historical record, folklore text, or observational evidence source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct EvidenceRecord {
    pub id: EvidenceId,
    pub title: String,
    pub source_kind: String,
    #[serde(default)]
    pub culture_or_region: Option<String>,
    #[serde(default)]
    pub citation: Option<String>,
    pub summary: String,
}

/// Structured historical era range for vernacular mapping drift (RFC 0001 §4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct EraSpan {
    #[serde(default)]
    pub start_year: Option<i32>,
    #[serde(default)]
    pub end_year: Option<i32>,
    pub label: String,
}

impl EraSpan {
    /// Returns `true` if `year` falls inclusively within `[start_year, end_year]`.
    pub fn contains_year(&self, year: i32) -> bool {
        let after_start = self.start_year.is_none_or(|start| year >= start);
        let before_end = self.end_year.is_none_or(|end| year <= end);
        after_start && before_end
    }
}

/// Typed L1/L2 target referenced by a vernacular mapping.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "target_type", content = "target_id")]
#[ts(export)]
pub enum VernacularTargetRef {
    Clade(CladeId),
    Composite(CompositeId),
    Condition(ConditionId),
    Appendix(AppendixId),
}

/// Single time-scoped mapping from a cultural vernacular term to an L1/L2 target.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct VernacularMapping {
    pub target: VernacularTargetRef,
    pub era_span: EraSpan,
    pub confidence: f64,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub evidence_ids: Vec<EvidenceId>,
}

/// Computed phylogenetic grade derived exclusively by `foo-graph` (`INV-COMPUTED-GRADE-READONLY`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export)]
pub enum PhylogeneticGrade {
    Monophyletic,
    Paraphyletic,
    Polyphyletic,
    NonPhylogenetic,
}

/// Input-only L4 vernacular record omitting computed grade fields (`INV-COMPUTED-GRADE-READONLY`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct RawVernacularInput {
    pub id: VernacularId,
    pub term: String,
    pub language_or_culture: String,
    pub mappings: NonEmpty<VernacularMapping>,
}

/// Resolved L4 vernacular record produced exclusively by `foo-graph`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct ResolvedVernacular {
    pub id: VernacularId,
    pub term: String,
    pub language_or_culture: String,
    pub mappings: NonEmpty<VernacularMapping>,
    pub computed_phylogenetic_grade: PhylogeneticGrade,
    pub mrca_clade_ids: Vec<CladeId>,
}
