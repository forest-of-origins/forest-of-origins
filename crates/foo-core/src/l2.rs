use std::borrow::Cow;
use std::collections::HashSet;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Serialize, Serializer};
use thiserror::Error;
use ts_rs::TS;

use crate::epistemic::{EpistemicProfile, LifeCriteriaVector};
use crate::ids::{
    AgentId, AppendixId, CladeId, CompositeId, ConditionId, EnvironmentCode, GuildId, SubstrateCode,
};
use crate::non_empty::NonEmpty;

/// Lifecycle status of a component within a `CompositeEntity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export)]
pub enum ComponentStatus {
    Active,
    Dormant,
    Deprecated,
}

/// Multi-origin assembly category in L2 (`FOO-Spec` §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export)]
pub enum CompositeKind {
    SymbiontHolobiont,
    Chimera,
    EmbodiedVessel,
}

/// Typed reference to an entity participating in a `CompositeEntity`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "component_type", content = "component_id")]
#[ts(export)]
pub enum ComponentRef {
    Clade(CladeId),
    Appendix(AppendixId),
}

/// Single constituent entry inside a `CompositeEntity`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct CompositeComponent {
    pub entity: ComponentRef,
    pub role: String,
    pub status: ComponentStatus,
}

/// Errors returned by the `CompositeEntity::try_new` smart constructor (`INV-COMPOSITE-MIN-TWO`).
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CompositeError {
    #[error("INV-COMPOSITE-MIN-TWO violated: composite requires at least 2 components, found {0}")]
    TooFewComponents(usize),
    #[error("INV-COMPOSITE-MIN-TWO violated: component {0:?} must have status ACTIVE")]
    InactiveComponent(ComponentRef),
    #[error("INV-COMPOSITE-MIN-TWO violated: duplicate component source {0:?}")]
    DuplicateComponentSource(ComponentRef),
}

/// Wire-level representation of `CompositeEntity` prior to invariant validation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
struct RawCompositeEntity {
    id: CompositeId,
    name: String,
    #[serde(default)]
    name_zh: Option<String>,
    kind: CompositeKind,
    components: Vec<CompositeComponent>,
    #[serde(default)]
    guild_ids: Vec<GuildId>,
    summary: String,
    epistemic: EpistemicProfile,
}

/// Validated L2 composite entity enforcing `INV-COMPOSITE-MIN-TWO` via smart constructor.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(try_from = "RawCompositeEntity")]
#[ts(export)]
pub struct CompositeEntity {
    id: CompositeId,
    name: String,
    name_zh: Option<String>,
    kind: CompositeKind,
    components: Vec<CompositeComponent>,
    guild_ids: Vec<GuildId>,
    summary: String,
    epistemic: EpistemicProfile,
}

impl CompositeEntity {
    /// Constructs a validated `CompositeEntity`:
    /// - at least 2 components,
    /// - every component has status `ComponentStatus::Active`,
    /// - all component entity references are distinct.
    #[allow(clippy::too_many_arguments)]
    pub fn try_new(
        id: CompositeId,
        name: String,
        name_zh: Option<String>,
        kind: CompositeKind,
        components: Vec<CompositeComponent>,
        guild_ids: Vec<GuildId>,
        summary: String,
        epistemic: EpistemicProfile,
    ) -> Result<Self, CompositeError> {
        if components.len() < 2 {
            return Err(CompositeError::TooFewComponents(components.len()));
        }

        let mut seen = HashSet::with_capacity(components.len());
        for component in &components {
            if component.status != ComponentStatus::Active {
                return Err(CompositeError::InactiveComponent(component.entity.clone()));
            }
            if !seen.insert(component.entity.clone()) {
                return Err(CompositeError::DuplicateComponentSource(
                    component.entity.clone(),
                ));
            }
        }

        Ok(Self {
            id,
            name,
            name_zh,
            kind,
            components,
            guild_ids,
            summary,
            epistemic,
        })
    }

    pub fn id(&self) -> &CompositeId {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn name_zh(&self) -> Option<&str> {
        self.name_zh.as_deref()
    }

    pub fn kind(&self) -> CompositeKind {
        self.kind
    }

    pub fn components(&self) -> &[CompositeComponent] {
        &self.components
    }

    pub fn guild_ids(&self) -> &[GuildId] {
        &self.guild_ids
    }

    pub fn summary(&self) -> &str {
        &self.summary
    }

    pub fn epistemic(&self) -> &EpistemicProfile {
        &self.epistemic
    }
}

impl TryFrom<RawCompositeEntity> for CompositeEntity {
    type Error = CompositeError;

    fn try_from(raw: RawCompositeEntity) -> Result<Self, Self::Error> {
        Self::try_new(
            raw.id,
            raw.name,
            raw.name_zh,
            raw.kind,
            raw.components,
            raw.guild_ids,
            raw.summary,
            raw.epistemic,
        )
    }
}

impl Serialize for CompositeEntity {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct RefView<'a> {
            id: &'a CompositeId,
            name: &'a str,
            #[serde(skip_serializing_if = "Option::is_none")]
            name_zh: Option<&'a str>,
            kind: CompositeKind,
            components: &'a [CompositeComponent],
            guild_ids: &'a [GuildId],
            summary: &'a str,
            epistemic: &'a EpistemicProfile,
        }

        RefView {
            id: &self.id,
            name: &self.name,
            name_zh: self.name_zh.as_deref(),
            kind: self.kind,
            components: &self.components,
            guild_ids: &self.guild_ids,
            summary: &self.summary,
            epistemic: &self.epistemic,
        }
        .serialize(serializer)
    }
}

impl JsonSchema for CompositeEntity {
    fn schema_name() -> Cow<'static, str> {
        Cow::Borrowed("CompositeEntity")
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let mut schema = RawCompositeEntity::json_schema(generator);
        if let Some(properties) = schema
            .ensure_object()
            .get_mut("properties")
            .and_then(serde_json::Value::as_object_mut)
            && let Some(components) = properties
                .get_mut("components")
                .and_then(serde_json::Value::as_object_mut)
        {
            components.insert("minItems".into(), 2.into());
        }
        schema
    }
}

/// External agent driving an `AGENT_INDUCED_STATE` condition overlay.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct CausalAgent {
    pub id: AgentId,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    pub substrate: SubstrateCode,
    #[serde(default)]
    pub origin_clade_id: Option<CladeId>,
    pub mechanism: String,
    pub epistemic: EpistemicProfile,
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

/// L2 state overlay stripped from host clade species nodes (`AX-05`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct ConditionOverlay {
    pub id: ConditionId,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    pub kind: ConditionKind,
    #[serde(default)]
    pub guild_ids: Vec<GuildId>,
    pub summary: String,
    pub epistemic: EpistemicProfile,
}

/// Non-life or non-evolving appendix classification (`AX-06`, `FOO-Spec` §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export)]
pub enum AppendixCategory {
    AbioticPhenomenon,
    FieldEcho,
    StaticArtifactOrAutomaton,
    AutonomousSingletonArtifact,
}

/// L2 appendix entry excluded from L1 phylogenetic descent (`INV-NO-ABIOTIC-IN-CLADE`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct AppendixRecord {
    pub id: AppendixId,
    pub name: String,
    #[serde(default)]
    pub name_zh: Option<String>,
    pub category: AppendixCategory,
    pub substrate: SubstrateCode,
    pub environment: EnvironmentCode,
    #[serde(default)]
    pub derived_from_clade_id: Option<CladeId>,
    pub life_criteria: LifeCriteriaVector,
    pub summary: String,
    pub epistemic: EpistemicProfile,
}
