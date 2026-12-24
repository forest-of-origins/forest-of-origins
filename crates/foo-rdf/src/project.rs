//! Deterministic projection of `ResolvedBundle` (L0–L4) into RDF triples and
//! `Turtle` / `N-Triples` / `JSON-LD` serializations.

use foo_core::{
    AppendixCategory, AppendixRecord, CausalAgent, CladeNode, ComponentRef, ComponentStatus,
    CompositeEntity, CompositeKind, ConditionKind, ConditionOverlay, EcologicalGuild, EdgeSource,
    EdgeType, EntityRef, EpistemicProfile, EvidenceRecord, LifeCriteriaVector, OriginClass,
    OriginRoot, PhylogeneticEdge, PhylogeneticGrade, PlaneEnvironmentEntry, ResolvedBundle,
    ResolvedVernacular, SubstrateEntry, VernacularTargetRef,
};
use oxigraph::io::{JsonLdProfileSet, RdfFormat, RdfSerializer};
use oxigraph::model::{Literal, NamedNode, Triple};

use crate::RdfError;
use crate::vocab::{
    DCTERMS_NS, RDFS_NS, SKOS_NS, STANDARD_PREFIXES, XSD_NS, component_node, emit_tbox_triples,
    epistemic_node, foo_term, life_criteria_node, mapping_node, ns_node, rdf_type, resource_node,
    triple_lit, triple_node,
};

/// Supported RDF serialization formats for `foo-rdf` export and HTTP negotiation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RdfExportFormat {
    Turtle,
    NTriples,
    JsonLd,
}

impl RdfExportFormat {
    /// Parses a format alias (`turtle`/`ttl`, `ntriples`/`nt`, `jsonld`/`json-ld`).
    pub fn parse_name(raw: &str) -> Result<Self, RdfError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "turtle" | "ttl" => Ok(Self::Turtle),
            "ntriples" | "n-triples" | "nt" => Ok(Self::NTriples),
            "jsonld" | "json-ld" | "json" => Ok(Self::JsonLd),
            other => Err(RdfError::UnsupportedRdfFormat(other.to_owned())),
        }
    }

    /// Returns the canonical HTTP `Content-Type` header value for this format.
    pub const fn content_type(self) -> &'static str {
        match self {
            Self::Turtle => "text/turtle; charset=utf-8",
            Self::NTriples => "application/n-triples; charset=utf-8",
            Self::JsonLd => "application/ld+json; charset=utf-8",
        }
    }

    /// Returns the standard file extension (without leading dot).
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Turtle => "ttl",
            Self::NTriples => "nt",
            Self::JsonLd => "jsonld",
        }
    }

    pub(crate) fn oxigraph_format(self) -> RdfFormat {
        match self {
            Self::Turtle => RdfFormat::Turtle,
            Self::NTriples => RdfFormat::NTriples,
            Self::JsonLd => RdfFormat::JsonLd {
                profile: JsonLdProfileSet::empty(),
            },
        }
    }
}

fn simple_lit(value: &str) -> Literal {
    Literal::new_simple_literal(value)
}

fn zh_lit(value: &str) -> Literal {
    Literal::new_language_tagged_literal_unchecked(value, "zh-Hant")
}

fn bool_lit(value: bool) -> Literal {
    Literal::new_typed_literal(
        if value { "true" } else { "false" },
        ns_node(XSD_NS, "boolean"),
    )
}

fn int_lit(value: i32) -> Literal {
    Literal::new_typed_literal(value.to_string(), ns_node(XSD_NS, "integer"))
}

fn double_lit(value: f64) -> Literal {
    Literal::new_typed_literal(value.to_string(), ns_node(XSD_NS, "double"))
}

fn entity_ref_node(reference: &EntityRef) -> NamedNode {
    match reference {
        EntityRef::CladeNode(id) => resource_node(&id.0),
        EntityRef::CompositeEntity(id) => resource_node(&id.0),
    }
}

fn edge_source_node(source: &EdgeSource) -> NamedNode {
    match source {
        EdgeSource::Clade(id) => resource_node(&id.0),
        EdgeSource::Root(id) => resource_node(&id.0),
        EdgeSource::Composite(id) => resource_node(&id.0),
    }
}

fn component_ref_node(reference: &ComponentRef) -> NamedNode {
    match reference {
        ComponentRef::Clade(id) => resource_node(&id.0),
        ComponentRef::Appendix(id) => resource_node(&id.0),
    }
}

fn vernacular_target_node(target: &VernacularTargetRef) -> NamedNode {
    match target {
        VernacularTargetRef::Clade(id) => resource_node(&id.0),
        VernacularTargetRef::Composite(id) => resource_node(&id.0),
        VernacularTargetRef::Condition(id) => resource_node(&id.0),
        VernacularTargetRef::Appendix(id) => resource_node(&id.0),
    }
}

fn edge_type_node(edge_type: EdgeType) -> NamedNode {
    match edge_type {
        EdgeType::VerticalDescent => foo_term("VerticalDescent"),
        EdgeType::HybridOrigin => foo_term("HybridOrigin"),
        EdgeType::HorizontalTransfer => foo_term("HorizontalTransfer"),
        EdgeType::MemeticBranch => foo_term("MemeticBranch"),
        EdgeType::EngineeredBy => foo_term("EngineeredBy"),
    }
}

fn composite_kind_node(kind: CompositeKind) -> NamedNode {
    match kind {
        CompositeKind::SymbiontHolobiont => foo_term("SymbiontHolobiont"),
        CompositeKind::Chimera => foo_term("Chimera"),
        CompositeKind::EmbodiedVessel => foo_term("EmbodiedVessel"),
    }
}

fn component_status_node(status: ComponentStatus) -> NamedNode {
    match status {
        ComponentStatus::Active => foo_term("ComponentActive"),
        ComponentStatus::Dormant => foo_term("ComponentDormant"),
        ComponentStatus::Deprecated => foo_term("ComponentDeprecated"),
    }
}

fn appendix_category_node(category: AppendixCategory) -> NamedNode {
    match category {
        AppendixCategory::AbioticPhenomenon => foo_term("AbioticPhenomenon"),
        AppendixCategory::FieldEcho => foo_term("FieldEcho"),
        AppendixCategory::StaticArtifactOrAutomaton => foo_term("StaticArtifactOrAutomaton"),
        AppendixCategory::AutonomousSingletonArtifact => foo_term("AutonomousSingletonArtifact"),
    }
}

fn grade_node(grade: PhylogeneticGrade) -> NamedNode {
    match grade {
        PhylogeneticGrade::Monophyletic => foo_term("Monophyletic"),
        PhylogeneticGrade::Paraphyletic => foo_term("Paraphyletic"),
        PhylogeneticGrade::Polyphyletic => foo_term("Polyphyletic"),
        PhylogeneticGrade::NonPhylogenetic => foo_term("NonPhylogenetic"),
    }
}

fn add_bilingual_name(out: &mut Vec<Triple>, node: &NamedNode, name: &str, name_zh: Option<&str>) {
    let label = ns_node(RDFS_NS, "label");
    out.push(triple_lit(node, &label, simple_lit(name)));
    if let Some(zh) = name_zh {
        out.push(triple_lit(node, &label, zh_lit(zh)));
    }
}

#[allow(clippy::too_many_lines)]
fn emit_epistemic(
    out: &mut Vec<Triple>,
    owner_id: &str,
    owner: &NamedNode,
    profile: &EpistemicProfile,
) {
    let ep_node = epistemic_node(owner_id);
    out.push(triple_node(
        owner,
        &foo_term("hasEpistemicProfile"),
        &ep_node,
    ));
    out.push(rdf_type(&ep_node, &foo_term("EpistemicProfile")));

    let status_prop = foo_term("hasEpistemicStatus");
    let conf_prop = foo_term("confidence");
    let pred_prop = foo_term("falsifiablePrediction");
    let ev_prop = foo_term("supportedBy");

    match profile {
        EpistemicProfile::Resolved {
            confidence,
            evidence_ids,
        } => {
            out.push(triple_node(
                &ep_node,
                &status_prop,
                &foo_term("EpistemicResolved"),
            ));
            out.push(triple_lit(&ep_node, &conf_prop, double_lit(*confidence)));
            let mut sorted: Vec<&str> = evidence_ids.iter().map(|e| e.0.as_str()).collect();
            sorted.sort_unstable();
            for ev in sorted {
                out.push(triple_node(&ep_node, &ev_prop, &resource_node(ev)));
            }
        }
        EpistemicProfile::PartiallyMapped {
            confidence,
            evidence_ids,
        } => {
            out.push(triple_node(
                &ep_node,
                &status_prop,
                &foo_term("EpistemicPartiallyMapped"),
            ));
            out.push(triple_lit(&ep_node, &conf_prop, double_lit(*confidence)));
            let mut sorted: Vec<&str> = evidence_ids.iter().map(|e| e.0.as_str()).collect();
            sorted.sort_unstable();
            for ev in sorted {
                out.push(triple_node(&ep_node, &ev_prop, &resource_node(ev)));
            }
        }
        EpistemicProfile::Hypothetical {
            confidence,
            falsifiable_predictions,
            evidence_ids,
        } => {
            out.push(triple_node(
                &ep_node,
                &status_prop,
                &foo_term("EpistemicHypothetical"),
            ));
            out.push(triple_lit(&ep_node, &conf_prop, double_lit(*confidence)));
            for pred in falsifiable_predictions.as_slice() {
                out.push(triple_lit(&ep_node, &pred_prop, simple_lit(pred)));
            }
            let mut sorted: Vec<&str> = evidence_ids.iter().map(|e| e.0.as_str()).collect();
            sorted.sort_unstable();
            for ev in sorted {
                out.push(triple_node(&ep_node, &ev_prop, &resource_node(ev)));
            }
        }
        EpistemicProfile::IncertaeSedis {
            confidence,
            sensory_bandwidth_gap,
            falsifiable_predictions,
            evidence_ids,
        } => {
            out.push(triple_node(
                &ep_node,
                &status_prop,
                &foo_term("EpistemicIncertaeSedis"),
            ));
            out.push(triple_lit(&ep_node, &conf_prop, double_lit(*confidence)));
            out.push(triple_lit(
                &ep_node,
                &foo_term("sensoryBandwidthGap"),
                simple_lit(sensory_bandwidth_gap),
            ));
            for pred in falsifiable_predictions.as_slice() {
                out.push(triple_lit(&ep_node, &pred_prop, simple_lit(pred)));
            }
            let mut sorted: Vec<&str> = evidence_ids.iter().map(|e| e.0.as_str()).collect();
            sorted.sort_unstable();
            for ev in sorted {
                out.push(triple_node(&ep_node, &ev_prop, &resource_node(ev)));
            }
        }
        EpistemicProfile::SynonymDeprecated { reason } => {
            out.push(triple_node(
                &ep_node,
                &status_prop,
                &foo_term("EpistemicSynonymDeprecated"),
            ));
            out.push(triple_lit(
                &ep_node,
                &foo_term("deprecationReason"),
                simple_lit(reason),
            ));
        }
    }
}

fn emit_life_criteria(
    out: &mut Vec<Triple>,
    owner_id: &str,
    owner: &NamedNode,
    criteria: LifeCriteriaVector,
) {
    let lc_node = life_criteria_node(owner_id);
    out.push(triple_node(owner, &foo_term("hasLifeCriteria"), &lc_node));
    out.push(rdf_type(&lc_node, &foo_term("LifeCriteriaVector")));
    if let Some(val) = criteria.boundary_maintenance {
        out.push(triple_lit(
            &lc_node,
            &foo_term("boundaryMaintenance"),
            bool_lit(val),
        ));
    }
    if let Some(val) = criteria.metabolism_or_info_flux {
        out.push(triple_lit(
            &lc_node,
            &foo_term("metabolismOrInfoFlux"),
            bool_lit(val),
        ));
    }
    if let Some(val) = criteria.adaptive_response {
        out.push(triple_lit(
            &lc_node,
            &foo_term("adaptiveResponse"),
            bool_lit(val),
        ));
    }
    if let Some(val) = criteria.descent_with_modification {
        out.push(triple_lit(
            &lc_node,
            &foo_term("descentWithModification"),
            bool_lit(val),
        ));
    }
}

fn emit_l0(
    out: &mut Vec<Triple>,
    substrates: &[SubstrateEntry],
    environments: &[PlaneEnvironmentEntry],
) {
    let skos_concept = ns_node(SKOS_NS, "Concept");
    let skos_pref = ns_node(SKOS_NS, "prefLabel");
    let rdfs_label = ns_node(RDFS_NS, "label");
    let dc_id = ns_node(DCTERMS_NS, "identifier");
    let dc_desc = ns_node(DCTERMS_NS, "description");
    let code_prop = foo_term("code");

    let mut sorted_subs: Vec<&SubstrateEntry> = substrates.iter().collect();
    sorted_subs.sort_by(|a, b| a.code.cmp(&b.code));
    for sub in sorted_subs {
        let node = resource_node(&sub.code.0);
        out.push(rdf_type(&node, &foo_term("Substrate")));
        out.push(rdf_type(&node, &skos_concept));
        out.push(triple_lit(&node, &code_prop, simple_lit(&sub.code.0)));
        out.push(triple_lit(&node, &dc_id, simple_lit(&sub.code.0)));
        out.push(triple_lit(&node, &skos_pref, zh_lit(&sub.label_zh)));
        out.push(triple_lit(&node, &rdfs_label, zh_lit(&sub.label_zh)));
        out.push(triple_lit(&node, &dc_desc, simple_lit(&sub.description)));
        for ex in &sub.examples {
            out.push(triple_lit(&node, &foo_term("example"), simple_lit(ex)));
        }
    }

    let mut sorted_envs: Vec<&PlaneEnvironmentEntry> = environments.iter().collect();
    sorted_envs.sort_by(|a, b| a.code.cmp(&b.code));
    for env in sorted_envs {
        let node = resource_node(&env.code.0);
        out.push(rdf_type(&node, &foo_term("PlaneEnvironment")));
        out.push(rdf_type(&node, &skos_concept));
        out.push(triple_lit(&node, &code_prop, simple_lit(&env.code.0)));
        out.push(triple_lit(&node, &dc_id, simple_lit(&env.code.0)));
        out.push(triple_lit(&node, &skos_pref, zh_lit(&env.label_zh)));
        out.push(triple_lit(&node, &rdfs_label, zh_lit(&env.label_zh)));
        out.push(triple_lit(&node, &dc_desc, simple_lit(&env.description)));
    }
}

#[allow(clippy::too_many_lines)]
fn emit_l1(
    out: &mut Vec<Triple>,
    roots: &[OriginRoot],
    clades: &[CladeNode],
    edges: &[PhylogeneticEdge],
) {
    let dc_id = ns_node(DCTERMS_NS, "identifier");
    let dc_desc = ns_node(DCTERMS_NS, "description");
    let sub_prop = foo_term("hasSubstrate");
    let env_prop = foo_term("hasEnvironment");
    let guild_prop = foo_term("exhibitsGuild");

    let mut sorted_roots: Vec<&OriginRoot> = roots.iter().collect();
    sorted_roots.sort_by(|a, b| a.id.cmp(&b.id));
    for root in sorted_roots {
        let node = resource_node(&root.id.0);
        out.push(rdf_type(&node, &foo_term("OriginRoot")));
        out.push(triple_lit(&node, &dc_id, simple_lit(&root.id.0)));
        add_bilingual_name(out, &node, &root.name, root.name_zh.as_deref());
        let origin_ind = match &root.origin {
            OriginClass::PrimaryAbiogenesis => foo_term("PrimaryAbiogenesis"),
            OriginClass::SecondaryEngineeredOrigin { creator_ref } => {
                out.push(triple_node(
                    &node,
                    &foo_term("createdBy"),
                    &entity_ref_node(creator_ref),
                ));
                foo_term("SecondaryEngineeredOrigin")
            }
            OriginClass::MemeticEmergence => foo_term("MemeticEmergence"),
            OriginClass::UnknownExternal => foo_term("UnknownExternal"),
        };
        out.push(triple_node(&node, &foo_term("hasOriginClass"), &origin_ind));
        out.push(triple_node(
            &node,
            &sub_prop,
            &resource_node(&root.primary_substrate.0),
        ));
        out.push(triple_node(
            &node,
            &env_prop,
            &resource_node(&root.native_environment.0),
        ));
        let mut hosts: Vec<&str> = root
            .host_ecology_refs
            .iter()
            .map(|h| h.0.as_str())
            .collect();
        hosts.sort_unstable();
        for host_id in hosts {
            out.push(triple_node(
                &node,
                &foo_term("hostEcology"),
                &resource_node(host_id),
            ));
        }
        out.push(triple_lit(&node, &dc_desc, simple_lit(&root.summary)));
        emit_epistemic(out, &root.id.0, &node, &root.epistemic);
    }

    let mut sorted_clades: Vec<&CladeNode> = clades.iter().collect();
    sorted_clades.sort_by(|a, b| a.id.cmp(&b.id));
    for clade in sorted_clades {
        let node = resource_node(&clade.id.0);
        out.push(rdf_type(&node, &foo_term("CladeNode")));
        out.push(triple_lit(&node, &dc_id, simple_lit(&clade.id.0)));
        add_bilingual_name(out, &node, &clade.name, clade.name_zh.as_deref());
        out.push(triple_node(
            &node,
            &foo_term("inRoot"),
            &resource_node(&clade.root_id.0),
        ));
        out.push(triple_node(
            &node,
            &sub_prop,
            &resource_node(&clade.substrate.0),
        ));
        out.push(triple_node(
            &node,
            &env_prop,
            &resource_node(&clade.environment.0),
        ));
        emit_life_criteria(out, &clade.id.0, &node, clade.life_criteria);
        let mut guilds: Vec<&str> = clade.guild_ids.iter().map(|g| g.0.as_str()).collect();
        guilds.sort_unstable();
        for gid in guilds {
            out.push(triple_node(&node, &guild_prop, &resource_node(gid)));
        }
        out.push(triple_lit(&node, &dc_desc, simple_lit(&clade.summary)));
        emit_epistemic(out, &clade.id.0, &node, &clade.epistemic);
    }

    let mut sorted_edges: Vec<&PhylogeneticEdge> = edges.iter().collect();
    sorted_edges.sort_by(|a, b| a.id.cmp(&b.id));
    for edge in sorted_edges {
        let node = resource_node(&edge.id.0);
        let source_node = edge_source_node(&edge.source);
        let target_node = resource_node(&edge.target_id.0);
        out.push(rdf_type(&node, &foo_term("PhylogeneticEdge")));
        out.push(triple_lit(&node, &dc_id, simple_lit(&edge.id.0)));
        out.push(triple_node(&node, &foo_term("edgeSource"), &source_node));
        out.push(triple_node(&node, &foo_term("edgeTarget"), &target_node));
        out.push(triple_node(
            &node,
            &foo_term("hasEdgeType"),
            &edge_type_node(edge.edge_type),
        ));
        if let Some(weight) = edge.weight {
            out.push(triple_lit(
                &node,
                &foo_term("edgeWeight"),
                double_lit(weight),
            ));
        }
        let shortcut = if edge.edge_type.is_backbone() {
            foo_term("backboneParent")
        } else {
            foo_term("reticulateSource")
        };
        out.push(triple_node(&target_node, &shortcut, &source_node));
        emit_epistemic(out, &edge.id.0, &node, &edge.epistemic);
    }
}

#[allow(clippy::too_many_lines)]
fn emit_l2(
    out: &mut Vec<Triple>,
    composites: &[CompositeEntity],
    agents: &[CausalAgent],
    conditions: &[ConditionOverlay],
    appendices: &[AppendixRecord],
) {
    let dc_id = ns_node(DCTERMS_NS, "identifier");
    let dc_desc = ns_node(DCTERMS_NS, "description");
    let sub_prop = foo_term("hasSubstrate");
    let env_prop = foo_term("hasEnvironment");
    let guild_prop = foo_term("exhibitsGuild");

    let mut sorted_composites: Vec<&CompositeEntity> = composites.iter().collect();
    sorted_composites.sort_by(|a, b| a.id().cmp(b.id()));
    for comp in sorted_composites {
        let node = resource_node(&comp.id().0);
        out.push(rdf_type(&node, &foo_term("CompositeEntity")));
        out.push(triple_lit(&node, &dc_id, simple_lit(&comp.id().0)));
        add_bilingual_name(out, &node, comp.name(), comp.name_zh());
        out.push(triple_node(
            &node,
            &foo_term("hasCompositeKind"),
            &composite_kind_node(comp.kind()),
        ));
        for (idx, part) in comp.components().iter().enumerate() {
            let part_node = component_node(&comp.id().0, idx + 1);
            out.push(triple_node(&node, &foo_term("hasComponent"), &part_node));
            out.push(rdf_type(&part_node, &foo_term("CompositeComponent")));
            out.push(triple_node(
                &part_node,
                &foo_term("componentEntity"),
                &component_ref_node(&part.entity),
            ));
            out.push(triple_lit(
                &part_node,
                &foo_term("componentRole"),
                simple_lit(&part.role),
            ));
            out.push(triple_node(
                &part_node,
                &foo_term("componentStatus"),
                &component_status_node(part.status),
            ));
        }
        let mut guilds: Vec<&str> = comp.guild_ids().iter().map(|g| g.0.as_str()).collect();
        guilds.sort_unstable();
        for gid in guilds {
            out.push(triple_node(&node, &guild_prop, &resource_node(gid)));
        }
        out.push(triple_lit(&node, &dc_desc, simple_lit(comp.summary())));
        emit_epistemic(out, &comp.id().0, &node, comp.epistemic());
    }

    let mut sorted_agents: Vec<&CausalAgent> = agents.iter().collect();
    sorted_agents.sort_by(|a, b| a.id.cmp(&b.id));
    for agent in sorted_agents {
        let node = resource_node(&agent.id.0);
        out.push(rdf_type(&node, &foo_term("CausalAgent")));
        out.push(triple_lit(&node, &dc_id, simple_lit(&agent.id.0)));
        add_bilingual_name(out, &node, &agent.name, agent.name_zh.as_deref());
        out.push(triple_node(
            &node,
            &sub_prop,
            &resource_node(&agent.substrate.0),
        ));
        if let Some(origin) = &agent.origin_clade_id {
            out.push(triple_node(
                &node,
                &foo_term("originClade"),
                &resource_node(&origin.0),
            ));
        }
        out.push(triple_lit(
            &node,
            &foo_term("mechanism"),
            simple_lit(&agent.mechanism),
        ));
        emit_epistemic(out, &agent.id.0, &node, &agent.epistemic);
    }

    let mut sorted_conditions: Vec<&ConditionOverlay> = conditions.iter().collect();
    sorted_conditions.sort_by(|a, b| a.id.cmp(&b.id));
    for cond in sorted_conditions {
        let node = resource_node(&cond.id.0);
        out.push(rdf_type(&node, &foo_term("ConditionOverlay")));
        out.push(triple_lit(&node, &dc_id, simple_lit(&cond.id.0)));
        add_bilingual_name(out, &node, &cond.name, cond.name_zh.as_deref());
        let (cond_type, hosts) = match &cond.kind {
            ConditionKind::AgentInducedState {
                causal_agent_id,
                eligible_host_clade_ids,
            } => {
                out.push(triple_node(
                    &node,
                    &foo_term("causalAgent"),
                    &resource_node(&causal_agent_id.0),
                ));
                (
                    foo_term("AgentInducedState"),
                    eligible_host_clade_ids.as_slice(),
                )
            }
            ConditionKind::PostSomaticMorph {
                eligible_host_clade_ids,
            } => (
                foo_term("PostSomaticMorph"),
                eligible_host_clade_ids.as_slice(),
            ),
            ConditionKind::PhenotypicPlasticity {
                eligible_host_clade_ids,
                trigger,
            } => {
                out.push(triple_lit(
                    &node,
                    &foo_term("plasticityTrigger"),
                    simple_lit(trigger),
                ));
                (
                    foo_term("PhenotypicPlasticity"),
                    eligible_host_clade_ids.as_slice(),
                )
            }
        };
        out.push(triple_node(
            &node,
            &foo_term("hasConditionType"),
            &cond_type,
        ));
        let mut sorted_hosts: Vec<&str> = hosts.iter().map(|h| h.0.as_str()).collect();
        sorted_hosts.sort_unstable();
        for host_id in sorted_hosts {
            out.push(triple_node(
                &node,
                &foo_term("eligibleHost"),
                &resource_node(host_id),
            ));
        }
        let mut guilds: Vec<&str> = cond.guild_ids.iter().map(|g| g.0.as_str()).collect();
        guilds.sort_unstable();
        for gid in guilds {
            out.push(triple_node(&node, &guild_prop, &resource_node(gid)));
        }
        out.push(triple_lit(&node, &dc_desc, simple_lit(&cond.summary)));
        emit_epistemic(out, &cond.id.0, &node, &cond.epistemic);
    }

    let mut sorted_appendices: Vec<&AppendixRecord> = appendices.iter().collect();
    sorted_appendices.sort_by(|a, b| a.id.cmp(&b.id));
    for app in sorted_appendices {
        let node = resource_node(&app.id.0);
        out.push(rdf_type(&node, &foo_term("AppendixRecord")));
        out.push(triple_lit(&node, &dc_id, simple_lit(&app.id.0)));
        add_bilingual_name(out, &node, &app.name, app.name_zh.as_deref());
        out.push(triple_node(
            &node,
            &foo_term("hasAppendixCategory"),
            &appendix_category_node(app.category),
        ));
        out.push(triple_node(
            &node,
            &sub_prop,
            &resource_node(&app.substrate.0),
        ));
        out.push(triple_node(
            &node,
            &env_prop,
            &resource_node(&app.environment.0),
        ));
        if let Some(derived) = &app.derived_from_clade_id {
            out.push(triple_node(
                &node,
                &foo_term("derivedFromClade"),
                &resource_node(&derived.0),
            ));
        }
        emit_life_criteria(out, &app.id.0, &node, app.life_criteria);
        out.push(triple_lit(&node, &dc_desc, simple_lit(&app.summary)));
        emit_epistemic(out, &app.id.0, &node, &app.epistemic);
    }
}

fn emit_l3(out: &mut Vec<Triple>, guilds: &[EcologicalGuild]) {
    let skos_concept = ns_node(SKOS_NS, "Concept");
    let skos_pref = ns_node(SKOS_NS, "prefLabel");
    let dc_id = ns_node(DCTERMS_NS, "identifier");
    let dc_desc = ns_node(DCTERMS_NS, "description");

    let mut sorted: Vec<&EcologicalGuild> = guilds.iter().collect();
    sorted.sort_by(|a, b| a.id.cmp(&b.id));
    for guild in sorted {
        let node = resource_node(&guild.id.0);
        out.push(rdf_type(&node, &foo_term("EcologicalGuild")));
        out.push(rdf_type(&node, &skos_concept));
        out.push(triple_lit(&node, &dc_id, simple_lit(&guild.id.0)));
        add_bilingual_name(out, &node, &guild.label, guild.label_zh.as_deref());
        out.push(triple_lit(&node, &skos_pref, simple_lit(&guild.label)));
        out.push(triple_lit(&node, &dc_desc, simple_lit(&guild.description)));
    }
}

#[allow(clippy::too_many_lines)]
fn emit_l4(out: &mut Vec<Triple>, evidence: &[EvidenceRecord], vernaculars: &[ResolvedVernacular]) {
    let skos_concept = ns_node(SKOS_NS, "Concept");
    let skos_pref = ns_node(SKOS_NS, "prefLabel");
    let rdfs_label = ns_node(RDFS_NS, "label");
    let dc_id = ns_node(DCTERMS_NS, "identifier");
    let dc_title = ns_node(DCTERMS_NS, "title");
    let dc_desc = ns_node(DCTERMS_NS, "description");

    let mut sorted_ev: Vec<&EvidenceRecord> = evidence.iter().collect();
    sorted_ev.sort_by(|a, b| a.id.cmp(&b.id));
    for ev in sorted_ev {
        let node = resource_node(&ev.id.0);
        out.push(rdf_type(&node, &foo_term("EvidenceRecord")));
        out.push(triple_lit(&node, &dc_id, simple_lit(&ev.id.0)));
        out.push(triple_lit(&node, &dc_title, simple_lit(&ev.title)));
        out.push(triple_lit(&node, &rdfs_label, simple_lit(&ev.title)));
        out.push(triple_lit(
            &node,
            &foo_term("sourceKind"),
            simple_lit(&ev.source_kind),
        ));
        if let Some(culture) = &ev.culture_or_region {
            out.push(triple_lit(
                &node,
                &foo_term("cultureOrRegion"),
                simple_lit(culture),
            ));
        }
        if let Some(citation) = &ev.citation {
            out.push(triple_lit(
                &node,
                &foo_term("citation"),
                simple_lit(citation),
            ));
        }
        out.push(triple_lit(&node, &dc_desc, simple_lit(&ev.summary)));
    }

    let mut sorted_vn: Vec<&ResolvedVernacular> = vernaculars.iter().collect();
    sorted_vn.sort_by(|a, b| a.id.cmp(&b.id));
    for vn in sorted_vn {
        let node = resource_node(&vn.id.0);
        out.push(rdf_type(&node, &foo_term("VernacularTerm")));
        out.push(rdf_type(&node, &skos_concept));
        out.push(triple_lit(&node, &dc_id, simple_lit(&vn.id.0)));
        out.push(triple_lit(&node, &skos_pref, simple_lit(&vn.term)));
        out.push(triple_lit(&node, &rdfs_label, simple_lit(&vn.term)));
        out.push(triple_lit(
            &node,
            &foo_term("languageOrCulture"),
            simple_lit(&vn.language_or_culture),
        ));
        out.push(triple_node(
            &node,
            &foo_term("computedPhylogeneticGrade"),
            &grade_node(vn.computed_phylogenetic_grade),
        ));
        let mut sorted_mrca: Vec<&str> = vn.mrca_clade_ids.iter().map(|c| c.0.as_str()).collect();
        sorted_mrca.sort_unstable();
        for mrca_id in sorted_mrca {
            out.push(triple_node(
                &node,
                &foo_term("mrcaClade"),
                &resource_node(mrca_id),
            ));
        }
        for (idx, mapping) in vn.mappings.as_slice().iter().enumerate() {
            let map_node = mapping_node(&vn.id.0, idx + 1);
            out.push(triple_node(&node, &foo_term("hasMapping"), &map_node));
            out.push(rdf_type(&map_node, &foo_term("VernacularMapping")));
            out.push(triple_node(
                &map_node,
                &foo_term("mapsTo"),
                &vernacular_target_node(&mapping.target),
            ));
            out.push(triple_lit(
                &map_node,
                &foo_term("eraLabel"),
                simple_lit(&mapping.era_span.label),
            ));
            if let Some(start) = mapping.era_span.start_year {
                out.push(triple_lit(
                    &map_node,
                    &foo_term("eraStartYear"),
                    int_lit(start),
                ));
            }
            if let Some(end) = mapping.era_span.end_year {
                out.push(triple_lit(&map_node, &foo_term("eraEndYear"), int_lit(end)));
            }
            out.push(triple_lit(
                &map_node,
                &foo_term("confidence"),
                double_lit(mapping.confidence),
            ));
            if let Some(notes) = &mapping.notes {
                out.push(triple_lit(
                    &map_node,
                    &foo_term("mappingNotes"),
                    simple_lit(notes),
                ));
            }
            let mut ev_ids: Vec<&str> = mapping.evidence_ids.iter().map(|e| e.0.as_str()).collect();
            ev_ids.sort_unstable();
            for ev_id in ev_ids {
                out.push(triple_node(
                    &map_node,
                    &foo_term("supportedBy"),
                    &resource_node(ev_id),
                ));
            }
        }
    }
}

/// Projects all L0–L4 entities in a [`ResolvedBundle`] deterministically into RDF triples.
pub fn project_bundle_triples(bundle: &ResolvedBundle) -> Vec<Triple> {
    let mut out = Vec::with_capacity(2048);
    emit_l0(&mut out, &bundle.substrates, &bundle.environments);
    emit_l1(&mut out, &bundle.roots, &bundle.clades, &bundle.edges);
    emit_l2(
        &mut out,
        &bundle.composites,
        &bundle.agents,
        &bundle.conditions,
        &bundle.appendices,
    );
    emit_l3(&mut out, &bundle.guilds);
    emit_l4(&mut out, &bundle.evidence, &bundle.vernaculars);
    out
}

/// Serializes an ordered slice of RDF triples into `Turtle`, `N-Triples`, or pretty `JSON-LD`.
pub(crate) fn serialize_triples(
    triples: &[Triple],
    format: RdfExportFormat,
) -> Result<String, RdfError> {
    let mut serializer = RdfSerializer::from_format(format.oxigraph_format());
    if format == RdfExportFormat::Turtle {
        for (prefix, iri) in STANDARD_PREFIXES {
            serializer = serializer
                .with_prefix(*prefix, *iri)
                .map_err(|err| RdfError::Serialize(err.to_string()))?;
        }
    }

    let mut writer = serializer.for_writer(Vec::new());
    for triple in triples {
        writer
            .serialize_triple(triple)
            .map_err(|err| RdfError::Serialize(err.to_string()))?;
    }
    let bytes = writer
        .finish()
        .map_err(|err| RdfError::Serialize(err.to_string()))?;

    let mut text = if format == RdfExportFormat::JsonLd {
        let value: serde_json::Value = serde_json::from_slice(&bytes)?;
        serde_json::to_string_pretty(&value)?
    } else {
        String::from_utf8(bytes).map_err(|err| RdfError::Serialize(err.to_string()))?
    };

    if !text.ends_with('\n') {
        text.push('\n');
    }
    Ok(text)
}

/// Serializes the canonical `FOO-Spec` OWL/RDFS/SKOS/PROV `TBox` ontology.
pub fn serialize_tbox(format: RdfExportFormat) -> Result<String, RdfError> {
    let triples = emit_tbox_triples();
    serialize_triples(&triples, format)
}

/// Serializes a validated [`ResolvedBundle`] (optionally preceded by the `TBox` ontology).
pub fn serialize_bundle(
    bundle: &ResolvedBundle,
    format: RdfExportFormat,
    include_tbox: bool,
) -> Result<String, RdfError> {
    let mut triples = if include_tbox {
        emit_tbox_triples()
    } else {
        Vec::new()
    };
    triples.extend(project_bundle_triples(bundle));
    serialize_triples(&triples, format)
}
