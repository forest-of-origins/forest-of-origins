//! `petgraph`-backed DAG engine, `INV-*` validators, and MRCA/grade resolver for `FOO-Spec`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use foo_core::{
    CladeId, ComponentRef, ConditionKind, EdgeSource, EdgeType, EntityRef, EpistemicProfile,
    FooDocument, OriginClass, PhylogeneticEdge, PhylogeneticGrade, RawVernacularInput,
    ResolvedBundle, ResolvedVernacular, RootId, VernacularTargetRef,
};
use petgraph::algo::is_cyclic_directed;
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::EdgeFiltered;
use thiserror::Error;

/// Errors raised by graph invariant verification rules (`INV-*`).
#[derive(Debug, Error, PartialEq, Eq)]
pub enum GraphError {
    #[error("duplicate {kind} ID '{id}'")]
    DuplicateId { kind: &'static str, id: String },
    #[error("missing reference in {owner}.{field}: {target_kind} '{target_id}' does not exist")]
    MissingReference {
        owner: String,
        field: &'static str,
        target_kind: &'static str,
        target_id: String,
    },
    #[error("INV-DAG-ACYCLIC violated: directed cycle detected in phylogenetic backbone")]
    BackboneCycleDetected,
    #[error(
        "INV-BACKBONE-SAME-ROOT violated on edge '{edge_id}': source root {source_root:?} != target root '{target_root}'"
    )]
    BackboneCrossRootEdge {
        edge_id: String,
        source_root: Option<String>,
        target_root: String,
    },
    #[error(
        "INV-ENGINEERED-CROSSREF violated on root '{root_id}': missing matching ENGINEERED_BY edge to a clade in this root"
    )]
    EngineeredOriginMissingEdge { root_id: String },
}

/// Directed phylogenetic graph built from validated L1 edges.
#[derive(Debug, Default)]
pub struct FooGraph {
    graph: DiGraph<CladeId, EdgeType>,
    node_indices: BTreeMap<CladeId, NodeIndex>,
    clade_roots: BTreeMap<CladeId, RootId>,
    backbone_parents: BTreeMap<CladeId, BTreeSet<CladeId>>,
    backbone_children: BTreeMap<CladeId, BTreeSet<CladeId>>,
    edges: Vec<PhylogeneticEdge>,
}

impl FooGraph {
    pub fn from_edges(edges: &[PhylogeneticEdge]) -> Self {
        let mut this = Self::default();
        for edge in edges {
            this.insert_edge(edge.clone());
        }
        this
    }

    pub fn from_document(doc: &FooDocument) -> Result<Self, GraphError> {
        let registries = validate_document_integrity(doc)?;

        let mut this = Self::default();
        for clade in &doc.clades {
            this.ensure_node(&clade.id);
            this.clade_roots
                .insert(clade.id.clone(), clade.root_id.clone());
        }
        for edge in &doc.edges {
            this.insert_edge(edge.clone());
        }

        this.check_backbone_acyclic()?;
        check_backbone_same_root(&doc.edges, &this.clade_roots)?;
        check_engineered_crossrefs(doc, &registries, &this.clade_roots)?;

        Ok(this)
    }

    fn insert_edge(&mut self, edge: PhylogeneticEdge) {
        let target_idx = self.ensure_node(&edge.target_id);
        if let EdgeSource::Clade(source_id) = &edge.source {
            let source_idx = self.ensure_node(source_id);
            self.graph.add_edge(source_idx, target_idx, edge.edge_type);
            if edge.edge_type.is_backbone() {
                self.backbone_parents
                    .entry(edge.target_id.clone())
                    .or_default()
                    .insert(source_id.clone());
                self.backbone_children
                    .entry(source_id.clone())
                    .or_default()
                    .insert(edge.target_id.clone());
            }
        }
        self.edges.push(edge);
    }

    fn ensure_node(&mut self, id: &CladeId) -> NodeIndex {
        if let Some(&idx) = self.node_indices.get(id) {
            idx
        } else {
            let idx = self.graph.add_node(id.clone());
            self.node_indices.insert(id.clone(), idx);
            idx
        }
    }

    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }

    pub fn edge_count(&self) -> usize {
        self.graph.edge_count()
    }

    /// Returns non-backbone reticulate edges (`HORIZONTAL_TRANSFER` and `ENGINEERED_BY`).
    pub fn reticulate_edges(&self) -> Vec<&PhylogeneticEdge> {
        self.edges
            .iter()
            .filter(|edge| !edge.edge_type.is_backbone())
            .collect()
    }

    /// Enforces `INV-DAG-ACYCLIC` on the backbone inheritance subgraph
    /// (`VerticalDescent`, `HybridOrigin`, and `MemeticBranch`).
    pub fn check_backbone_acyclic(&self) -> Result<(), GraphError> {
        let backbone =
            EdgeFiltered::from_fn(&self.graph, |edge_ref| edge_ref.weight().is_backbone());
        if is_cyclic_directed(&backbone) {
            Err(GraphError::BackboneCycleDetected)
        } else {
            Ok(())
        }
    }

    /// Computes inclusive backbone ancestors for `clade_id`.
    pub fn backbone_ancestors(&self, clade_id: &CladeId) -> BTreeSet<CladeId> {
        let mut visited = BTreeSet::new();
        let mut queue = VecDeque::new();
        visited.insert(clade_id.clone());
        queue.push_back(clade_id.clone());

        while let Some(current) = queue.pop_front() {
            if let Some(parents) = self.backbone_parents.get(&current) {
                for parent in parents {
                    if visited.insert(parent.clone()) {
                        queue.push_back(parent.clone());
                    }
                }
            }
        }
        visited
    }

    /// Computes inclusive backbone descendants for a starting set of clades.
    pub fn backbone_descendants(&self, roots: &BTreeSet<CladeId>) -> BTreeSet<CladeId> {
        let mut visited = BTreeSet::new();
        let mut queue = VecDeque::new();
        for root in roots {
            if visited.insert(root.clone()) {
                queue.push_back(root.clone());
            }
        }

        while let Some(current) = queue.pop_front() {
            if let Some(children) = self.backbone_children.get(&current) {
                for child in children {
                    if visited.insert(child.clone()) {
                        queue.push_back(child.clone());
                    }
                }
            }
        }
        visited
    }

    /// Computes the DAG MRCA set and `PhylogeneticGrade` for a vernacular input,
    /// optionally filtered to mappings active during `at_year`.
    pub fn resolve_vernacular_at_year(
        &self,
        input: &RawVernacularInput,
        at_year: Option<i32>,
    ) -> ResolvedVernacular {
        let mut clade_targets = BTreeSet::new();
        let mut has_non_clade = false;

        for mapping in &input.mappings {
            if let Some(year) = at_year
                && !mapping.era_span.contains_year(year)
            {
                continue;
            }
            match &mapping.target {
                VernacularTargetRef::Clade(id) => {
                    clade_targets.insert(id.clone());
                }
                VernacularTargetRef::Composite(_)
                | VernacularTargetRef::Condition(_)
                | VernacularTargetRef::Appendix(_) => {
                    has_non_clade = true;
                }
            }
        }

        let (grade, mrca) = self.classify_targets(&clade_targets, has_non_clade);
        ResolvedVernacular {
            id: input.id.clone(),
            term: input.term.clone(),
            language_or_culture: input.language_or_culture.clone(),
            mappings: input.mappings.clone(),
            computed_phylogenetic_grade: grade,
            mrca_clade_ids: mrca,
        }
    }

    /// Computes the DAG MRCA set and `PhylogeneticGrade` for an arbitrary set of clade IDs.
    pub fn classify_clade_set(
        &self,
        clade_ids: &BTreeSet<CladeId>,
    ) -> (PhylogeneticGrade, Vec<CladeId>) {
        self.classify_targets(clade_ids, false)
    }

    fn classify_targets(
        &self,
        clade_targets: &BTreeSet<CladeId>,
        has_non_clade: bool,
    ) -> (PhylogeneticGrade, Vec<CladeId>) {
        if clade_targets.is_empty() {
            return (PhylogeneticGrade::NonPhylogenetic, Vec::new());
        }
        if has_non_clade {
            return (PhylogeneticGrade::Polyphyletic, Vec::new());
        }
        if clade_targets.len() == 1 {
            let only = clade_targets.iter().cloned().collect();
            return (PhylogeneticGrade::Monophyletic, only);
        }

        let distinct_roots: BTreeSet<_> = clade_targets
            .iter()
            .filter_map(|id| self.clade_roots.get(id))
            .collect();
        if distinct_roots.len() > 1 {
            return (PhylogeneticGrade::Polyphyletic, Vec::new());
        }

        let ancestor_sets: BTreeMap<CladeId, BTreeSet<CladeId>> = clade_targets
            .iter()
            .map(|id| (id.clone(), self.backbone_ancestors(id)))
            .collect();

        let mut iter = ancestor_sets.values();
        let Some(first) = iter.next() else {
            return (PhylogeneticGrade::NonPhylogenetic, Vec::new());
        };
        let mut common = first.clone();
        for set in iter {
            common.retain(|id| set.contains(id));
        }

        if common.is_empty() {
            return (PhylogeneticGrade::Polyphyletic, Vec::new());
        }

        // Cache ancestor sets of common candidates to keep only minimal (most-recent) ones.
        let common_ancestors: BTreeMap<CladeId, BTreeSet<CladeId>> = common
            .iter()
            .map(|id| (id.clone(), self.backbone_ancestors(id)))
            .collect();

        let mrca: BTreeSet<CladeId> = common
            .iter()
            .filter(|candidate| {
                !common.iter().any(|other| {
                    other != *candidate
                        && common_ancestors
                            .get(other)
                            .is_some_and(|anc| anc.contains(*candidate))
                })
            })
            .cloned()
            .collect();

        let mrca_vec: Vec<CladeId> = mrca.iter().cloned().collect();
        if !mrca.iter().all(|id| clade_targets.contains(id)) {
            return (PhylogeneticGrade::Polyphyletic, mrca_vec);
        }

        let descendants = self.backbone_descendants(&mrca);
        if descendants.iter().all(|id| clade_targets.contains(id)) {
            (PhylogeneticGrade::Monophyletic, mrca_vec)
        } else {
            (PhylogeneticGrade::Paraphyletic, mrca_vec)
        }
    }
}

/// Validates all L0–L4 integrity rules and graph invariants, returning a deterministic `ResolvedBundle`.
pub fn validate_and_resolve(doc: &FooDocument) -> Result<ResolvedBundle, GraphError> {
    let graph = FooGraph::from_document(doc)?;

    let mut substrates = doc.substrates.clone();
    substrates.sort_by(|a, b| a.code.cmp(&b.code));
    let mut environments = doc.environments.clone();
    environments.sort_by(|a, b| a.code.cmp(&b.code));
    let mut roots = doc.roots.clone();
    roots.sort_by(|a, b| a.id.cmp(&b.id));
    let mut clades = doc.clades.clone();
    clades.sort_by(|a, b| a.id.cmp(&b.id));
    let mut edges = doc.edges.clone();
    edges.sort_by(|a, b| a.id.cmp(&b.id));
    let mut composites = doc.composites.clone();
    composites.sort_by(|a, b| a.id().cmp(b.id()));
    let mut agents = doc.agents.clone();
    agents.sort_by(|a, b| a.id.cmp(&b.id));
    let mut conditions = doc.conditions.clone();
    conditions.sort_by(|a, b| a.id.cmp(&b.id));
    let mut appendices = doc.appendices.clone();
    appendices.sort_by(|a, b| a.id.cmp(&b.id));
    let mut guilds = doc.guilds.clone();
    guilds.sort_by(|a, b| a.id.cmp(&b.id));
    let mut evidence = doc.evidence.clone();
    evidence.sort_by(|a, b| a.id.cmp(&b.id));

    let mut vernaculars: Vec<ResolvedVernacular> = doc
        .vernaculars
        .iter()
        .map(|raw| graph.resolve_vernacular_at_year(raw, None))
        .collect();
    vernaculars.sort_by(|a, b| a.id.cmp(&b.id));

    Ok(ResolvedBundle {
        schema_version: doc.schema_version.clone(),
        substrates,
        environments,
        roots,
        clades,
        edges,
        composites,
        agents,
        conditions,
        appendices,
        guilds,
        evidence,
        vernaculars,
    })
}

struct Registries {
    substrates: BTreeSet<String>,
    environments: BTreeSet<String>,
    roots: BTreeSet<String>,
    clades: BTreeSet<String>,
    edges: BTreeSet<String>,
    composites: BTreeSet<String>,
    agents: BTreeSet<String>,
    conditions: BTreeSet<String>,
    appendices: BTreeSet<String>,
    guilds: BTreeSet<String>,
    evidence: BTreeSet<String>,
    vernaculars: BTreeSet<String>,
}

fn ensure_unique(
    set: &mut BTreeSet<String>,
    kind: &'static str,
    id: &str,
) -> Result<(), GraphError> {
    if !set.insert(id.to_owned()) {
        return Err(GraphError::DuplicateId {
            kind,
            id: id.to_owned(),
        });
    }
    Ok(())
}

fn require_exists(
    set: &BTreeSet<String>,
    owner: &str,
    field: &'static str,
    target_kind: &'static str,
    target_id: &str,
) -> Result<(), GraphError> {
    if !set.contains(target_id) {
        return Err(GraphError::MissingReference {
            owner: owner.to_owned(),
            field,
            target_kind,
            target_id: target_id.to_owned(),
        });
    }
    Ok(())
}

fn check_epistemic_evidence(
    epistemic: &EpistemicProfile,
    evidence: &BTreeSet<String>,
    owner: &str,
) -> Result<(), GraphError> {
    let ids = match epistemic {
        EpistemicProfile::Resolved { evidence_ids, .. }
        | EpistemicProfile::PartiallyMapped { evidence_ids, .. }
        | EpistemicProfile::Hypothetical { evidence_ids, .. }
        | EpistemicProfile::IncertaeSedis { evidence_ids, .. } => evidence_ids.as_slice(),
        EpistemicProfile::SynonymDeprecated { .. } => &[],
    };
    for id in ids {
        require_exists(evidence, owner, "epistemic.evidence_ids", "evidence", &id.0)?;
    }
    Ok(())
}

fn collect_registries(doc: &FooDocument) -> Result<Registries, GraphError> {
    let mut reg = Registries {
        substrates: BTreeSet::new(),
        environments: BTreeSet::new(),
        roots: BTreeSet::new(),
        clades: BTreeSet::new(),
        edges: BTreeSet::new(),
        composites: BTreeSet::new(),
        agents: BTreeSet::new(),
        conditions: BTreeSet::new(),
        appendices: BTreeSet::new(),
        guilds: BTreeSet::new(),
        evidence: BTreeSet::new(),
        vernaculars: BTreeSet::new(),
    };

    for item in &doc.substrates {
        ensure_unique(&mut reg.substrates, "substrate", &item.code.0)?;
    }
    for item in &doc.environments {
        ensure_unique(&mut reg.environments, "environment", &item.code.0)?;
    }
    for item in &doc.roots {
        ensure_unique(&mut reg.roots, "root", &item.id.0)?;
    }
    for item in &doc.clades {
        ensure_unique(&mut reg.clades, "clade", &item.id.0)?;
    }
    for item in &doc.edges {
        ensure_unique(&mut reg.edges, "edge", &item.id.0)?;
    }
    for item in &doc.composites {
        ensure_unique(&mut reg.composites, "composite", &item.id().0)?;
    }
    for item in &doc.agents {
        ensure_unique(&mut reg.agents, "agent", &item.id.0)?;
    }
    for item in &doc.conditions {
        ensure_unique(&mut reg.conditions, "condition", &item.id.0)?;
    }
    for item in &doc.appendices {
        ensure_unique(&mut reg.appendices, "appendix", &item.id.0)?;
    }
    for item in &doc.guilds {
        ensure_unique(&mut reg.guilds, "guild", &item.id.0)?;
    }
    for item in &doc.evidence {
        ensure_unique(&mut reg.evidence, "evidence", &item.id.0)?;
    }
    for item in &doc.vernaculars {
        ensure_unique(&mut reg.vernaculars, "vernacular", &item.id.0)?;
    }
    Ok(reg)
}

#[allow(clippy::too_many_lines)]
fn validate_document_integrity(doc: &FooDocument) -> Result<Registries, GraphError> {
    let reg = collect_registries(doc)?;

    for root in &doc.roots {
        require_exists(
            &reg.substrates,
            &root.id.0,
            "primary_substrate",
            "substrate",
            &root.primary_substrate.0,
        )?;
        require_exists(
            &reg.environments,
            &root.id.0,
            "native_environment",
            "environment",
            &root.native_environment.0,
        )?;
        for host_id in &root.host_ecology_refs {
            require_exists(
                &reg.clades,
                &root.id.0,
                "host_ecology_refs",
                "clade",
                &host_id.0,
            )?;
        }
        if let OriginClass::SecondaryEngineeredOrigin { creator_ref } = &root.origin {
            match creator_ref {
                EntityRef::CladeNode(id) => {
                    require_exists(
                        &reg.clades,
                        &root.id.0,
                        "origin.creator_ref",
                        "clade",
                        &id.0,
                    )?;
                }
                EntityRef::CompositeEntity(id) => {
                    require_exists(
                        &reg.composites,
                        &root.id.0,
                        "origin.creator_ref",
                        "composite",
                        &id.0,
                    )?;
                }
            }
        }
        check_epistemic_evidence(&root.epistemic, &reg.evidence, &root.id.0)?;
    }

    for clade in &doc.clades {
        require_exists(&reg.roots, &clade.id.0, "root_id", "root", &clade.root_id.0)?;
        require_exists(
            &reg.substrates,
            &clade.id.0,
            "substrate",
            "substrate",
            &clade.substrate.0,
        )?;
        require_exists(
            &reg.environments,
            &clade.id.0,
            "environment",
            "environment",
            &clade.environment.0,
        )?;
        for guild_id in &clade.guild_ids {
            require_exists(&reg.guilds, &clade.id.0, "guild_ids", "guild", &guild_id.0)?;
        }
        check_epistemic_evidence(&clade.epistemic, &reg.evidence, &clade.id.0)?;
    }

    for edge in &doc.edges {
        match &edge.source {
            EdgeSource::Clade(id) => {
                require_exists(&reg.clades, &edge.id.0, "source", "clade", &id.0)?;
            }
            EdgeSource::Root(id) => {
                require_exists(&reg.roots, &edge.id.0, "source", "root", &id.0)?;
            }
            EdgeSource::Composite(id) => {
                require_exists(&reg.composites, &edge.id.0, "source", "composite", &id.0)?;
            }
        }
        require_exists(
            &reg.clades,
            &edge.id.0,
            "target_id",
            "clade",
            &edge.target_id.0,
        )?;
        check_epistemic_evidence(&edge.epistemic, &reg.evidence, &edge.id.0)?;
    }

    for composite in &doc.composites {
        let owner = &composite.id().0;
        for component in composite.components() {
            match &component.entity {
                ComponentRef::Clade(id) => {
                    require_exists(&reg.clades, owner, "components.entity", "clade", &id.0)?;
                }
                ComponentRef::Appendix(id) => {
                    require_exists(
                        &reg.appendices,
                        owner,
                        "components.entity",
                        "appendix",
                        &id.0,
                    )?;
                }
            }
        }
        for guild_id in composite.guild_ids() {
            require_exists(&reg.guilds, owner, "guild_ids", "guild", &guild_id.0)?;
        }
        check_epistemic_evidence(composite.epistemic(), &reg.evidence, owner)?;
    }

    for agent in &doc.agents {
        require_exists(
            &reg.substrates,
            &agent.id.0,
            "substrate",
            "substrate",
            &agent.substrate.0,
        )?;
        if let Some(clade_id) = &agent.origin_clade_id {
            require_exists(
                &reg.clades,
                &agent.id.0,
                "origin_clade_id",
                "clade",
                &clade_id.0,
            )?;
        }
        check_epistemic_evidence(&agent.epistemic, &reg.evidence, &agent.id.0)?;
    }

    for condition in &doc.conditions {
        let host_ids = match &condition.kind {
            ConditionKind::AgentInducedState {
                causal_agent_id,
                eligible_host_clade_ids,
            } => {
                require_exists(
                    &reg.agents,
                    &condition.id.0,
                    "kind.causal_agent_id",
                    "agent",
                    &causal_agent_id.0,
                )?;
                eligible_host_clade_ids
            }
            ConditionKind::PostSomaticMorph {
                eligible_host_clade_ids,
            }
            | ConditionKind::PhenotypicPlasticity {
                eligible_host_clade_ids,
                ..
            } => eligible_host_clade_ids,
        };
        for host_id in host_ids {
            require_exists(
                &reg.clades,
                &condition.id.0,
                "kind.eligible_host_clade_ids",
                "clade",
                &host_id.0,
            )?;
        }
        for guild_id in &condition.guild_ids {
            require_exists(
                &reg.guilds,
                &condition.id.0,
                "guild_ids",
                "guild",
                &guild_id.0,
            )?;
        }
        check_epistemic_evidence(&condition.epistemic, &reg.evidence, &condition.id.0)?;
    }

    for appendix in &doc.appendices {
        require_exists(
            &reg.substrates,
            &appendix.id.0,
            "substrate",
            "substrate",
            &appendix.substrate.0,
        )?;
        require_exists(
            &reg.environments,
            &appendix.id.0,
            "environment",
            "environment",
            &appendix.environment.0,
        )?;
        if let Some(clade_id) = &appendix.derived_from_clade_id {
            require_exists(
                &reg.clades,
                &appendix.id.0,
                "derived_from_clade_id",
                "clade",
                &clade_id.0,
            )?;
        }
        check_epistemic_evidence(&appendix.epistemic, &reg.evidence, &appendix.id.0)?;
    }

    for vernacular in &doc.vernaculars {
        for mapping in &vernacular.mappings {
            match &mapping.target {
                VernacularTargetRef::Clade(id) => {
                    require_exists(
                        &reg.clades,
                        &vernacular.id.0,
                        "mappings.target",
                        "clade",
                        &id.0,
                    )?;
                }
                VernacularTargetRef::Composite(id) => {
                    require_exists(
                        &reg.composites,
                        &vernacular.id.0,
                        "mappings.target",
                        "composite",
                        &id.0,
                    )?;
                }
                VernacularTargetRef::Condition(id) => {
                    require_exists(
                        &reg.conditions,
                        &vernacular.id.0,
                        "mappings.target",
                        "condition",
                        &id.0,
                    )?;
                }
                VernacularTargetRef::Appendix(id) => {
                    require_exists(
                        &reg.appendices,
                        &vernacular.id.0,
                        "mappings.target",
                        "appendix",
                        &id.0,
                    )?;
                }
            }
            for ev_id in &mapping.evidence_ids {
                require_exists(
                    &reg.evidence,
                    &vernacular.id.0,
                    "mappings.evidence_ids",
                    "evidence",
                    &ev_id.0,
                )?;
            }
        }
    }

    Ok(reg)
}

fn check_backbone_same_root(
    edges: &[PhylogeneticEdge],
    clade_roots: &BTreeMap<CladeId, RootId>,
) -> Result<(), GraphError> {
    for edge in edges {
        if !edge.edge_type.requires_same_root() {
            continue;
        }
        let target_root = clade_roots.get(&edge.target_id);
        let source_root = match &edge.source {
            EdgeSource::Root(root_id) => Some(root_id),
            EdgeSource::Clade(clade_id) => clade_roots.get(clade_id),
            EdgeSource::Composite(_) => None,
        };
        if let Some(target_root) = target_root
            && source_root != Some(target_root)
        {
            return Err(GraphError::BackboneCrossRootEdge {
                edge_id: edge.id.0.clone(),
                source_root: source_root.map(|r| r.0.clone()),
                target_root: target_root.0.clone(),
            });
        }
    }
    Ok(())
}

fn check_engineered_crossrefs(
    doc: &FooDocument,
    _reg: &Registries,
    clade_roots: &BTreeMap<CladeId, RootId>,
) -> Result<(), GraphError> {
    for root in &doc.roots {
        let OriginClass::SecondaryEngineeredOrigin { creator_ref } = &root.origin else {
            continue;
        };
        let expected_source = match creator_ref {
            EntityRef::CladeNode(id) => EdgeSource::Clade(id.clone()),
            EntityRef::CompositeEntity(id) => EdgeSource::Composite(id.clone()),
        };
        let has_matching_edge = doc.edges.iter().any(|edge| {
            edge.edge_type == EdgeType::EngineeredBy
                && edge.source == expected_source
                && clade_roots.get(&edge.target_id) == Some(&root.id)
        });
        if !has_matching_edge {
            return Err(GraphError::EngineeredOriginMissingEdge {
                root_id: root.id.0.clone(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use foo_core::{
        AppendixCategory, AppendixId, AppendixRecord, CladeNode, EdgeId, EnvironmentCode, EraSpan,
        LifeCriteriaVector, NonEmpty, OriginRoot, PlaneEnvironmentEntry, SCHEMA_VERSION,
        SubstrateCode, SubstrateEntry, VernacularId, VernacularMapping,
    };

    fn resolved() -> EpistemicProfile {
        EpistemicProfile::Resolved {
            confidence: 1.0,
            evidence_ids: Vec::new(),
        }
    }

    fn life_all_true() -> LifeCriteriaVector {
        LifeCriteriaVector {
            boundary_maintenance: Some(true),
            metabolism_or_info_flux: Some(true),
            adaptive_response: Some(true),
            descent_with_modification: Some(true),
        }
    }

    fn simple_edge(
        id: &str,
        source: EdgeSource,
        target: &str,
        edge_type: EdgeType,
    ) -> PhylogeneticEdge {
        PhylogeneticEdge {
            id: EdgeId(id.into()),
            source,
            target_id: CladeId(target.into()),
            edge_type,
            weight: None,
            epistemic: resolved(),
        }
    }

    #[allow(clippy::too_many_lines)]
    fn base_doc() -> FooDocument {
        let mut doc = FooDocument::empty();
        doc.schema_version = SCHEMA_VERSION.into();
        doc.substrates.push(SubstrateEntry {
            code: SubstrateCode("SUB:BAR.CARBON".into()),
            label_zh: "重子碳基化學".into(),
            description: "carbon".into(),
            examples: vec![],
        });
        doc.substrates.push(SubstrateEntry {
            code: SubstrateCode("SUB:CMP.SILICON".into()),
            label_zh: "矽基".into(),
            description: "silicon".into(),
            examples: vec![],
        });
        doc.environments.push(PlaneEnvironmentEntry {
            code: EnvironmentCode("ENV:STD_BARYON_3D".into()),
            label_zh: "常規三維重子宇宙".into(),
            description: "3d".into(),
        });
        doc.roots.push(OriginRoot {
            id: RootId("r1".into()),
            name: "Terra".into(),
            name_zh: None,
            origin: OriginClass::PrimaryAbiogenesis,
            primary_substrate: SubstrateCode("SUB:BAR.CARBON".into()),
            native_environment: EnvironmentCode("ENV:STD_BARYON_3D".into()),
            host_ecology_refs: vec![],
            summary: "terra".into(),
            epistemic: resolved(),
        });
        doc.roots.push(OriginRoot {
            id: RootId("r2".into()),
            name: "Synth".into(),
            name_zh: None,
            origin: OriginClass::SecondaryEngineeredOrigin {
                creator_ref: EntityRef::CladeNode(CladeId("c_human".into())),
            },
            primary_substrate: SubstrateCode("SUB:CMP.SILICON".into()),
            native_environment: EnvironmentCode("ENV:STD_BARYON_3D".into()),
            host_ecology_refs: vec![],
            summary: "synth".into(),
            epistemic: resolved(),
        });
        for (id, root) in [
            ("c_amniota", "r1"),
            ("c_human", "r1"),
            ("c_bat", "r1"),
            ("c_dragon_eu", "r1"),
            ("c_agi", "r2"),
        ] {
            doc.clades.push(CladeNode {
                id: CladeId(id.into()),
                root_id: RootId(root.into()),
                name: id.into(),
                name_zh: None,
                substrate: SubstrateCode(if root == "r2" {
                    "SUB:CMP.SILICON".into()
                } else {
                    "SUB:BAR.CARBON".into()
                }),
                environment: EnvironmentCode("ENV:STD_BARYON_3D".into()),
                life_criteria: life_all_true(),
                guild_ids: vec![],
                summary: id.into(),
                epistemic: resolved(),
            });
        }
        doc.edges.push(simple_edge(
            "e1",
            EdgeSource::Root(RootId("r1".into())),
            "c_amniota",
            EdgeType::VerticalDescent,
        ));
        doc.edges.push(simple_edge(
            "e2",
            EdgeSource::Clade(CladeId("c_amniota".into())),
            "c_human",
            EdgeType::VerticalDescent,
        ));
        doc.edges.push(simple_edge(
            "e3",
            EdgeSource::Clade(CladeId("c_amniota".into())),
            "c_bat",
            EdgeType::VerticalDescent,
        ));
        doc.edges.push(simple_edge(
            "e4",
            EdgeSource::Clade(CladeId("c_amniota".into())),
            "c_dragon_eu",
            EdgeType::VerticalDescent,
        ));
        doc.edges.push(simple_edge(
            "e5",
            EdgeSource::Clade(CladeId("c_human".into())),
            "c_agi",
            EdgeType::EngineeredBy,
        ));
        doc.appendices.push(AppendixRecord {
            id: AppendixId("ap1".into()),
            name: "Echo".into(),
            name_zh: None,
            category: AppendixCategory::FieldEcho,
            substrate: SubstrateCode("SUB:BAR.CARBON".into()),
            environment: EnvironmentCode("ENV:STD_BARYON_3D".into()),
            derived_from_clade_id: Some(CladeId("c_human".into())),
            life_criteria: LifeCriteriaVector {
                boundary_maintenance: Some(false),
                metabolism_or_info_flux: Some(false),
                adaptive_response: Some(false),
                descent_with_modification: Some(false),
            },
            summary: "echo".into(),
            epistemic: resolved(),
        });
        doc
    }

    #[test]
    fn valid_backbone_dag_passes() {
        let edges = vec![
            simple_edge(
                "e1",
                EdgeSource::Clade(CladeId("c1".into())),
                "c2",
                EdgeType::VerticalDescent,
            ),
            simple_edge(
                "e2",
                EdgeSource::Clade(CladeId("c2".into())),
                "c3",
                EdgeType::HybridOrigin,
            ),
            simple_edge(
                "e3",
                EdgeSource::Clade(CladeId("c1".into())),
                "c3",
                EdgeType::MemeticBranch,
            ),
        ];
        let graph = FooGraph::from_edges(&edges);
        assert_eq!(graph.node_count(), 3);
        assert_eq!(graph.edge_count(), 3);
        assert_eq!(graph.check_backbone_acyclic(), Ok(()));
    }

    #[test]
    fn backbone_cycle_is_rejected() {
        let edges = vec![
            simple_edge(
                "e1",
                EdgeSource::Clade(CladeId("c1".into())),
                "c2",
                EdgeType::VerticalDescent,
            ),
            simple_edge(
                "e2",
                EdgeSource::Clade(CladeId("c2".into())),
                "c3",
                EdgeType::HybridOrigin,
            ),
            simple_edge(
                "e3",
                EdgeSource::Clade(CladeId("c3".into())),
                "c1",
                EdgeType::MemeticBranch,
            ),
        ];
        let graph = FooGraph::from_edges(&edges);
        assert_eq!(
            graph.check_backbone_acyclic(),
            Err(GraphError::BackboneCycleDetected)
        );
    }

    #[test]
    fn horizontal_transfer_back_edge_does_not_violate_backbone_dag() {
        let edges = vec![
            simple_edge(
                "e1",
                EdgeSource::Clade(CladeId("c1".into())),
                "c2",
                EdgeType::VerticalDescent,
            ),
            simple_edge(
                "e2",
                EdgeSource::Clade(CladeId("c2".into())),
                "c3",
                EdgeType::VerticalDescent,
            ),
            simple_edge(
                "e3",
                EdgeSource::Clade(CladeId("c3".into())),
                "c1",
                EdgeType::HorizontalTransfer,
            ),
            simple_edge(
                "e4",
                EdgeSource::Clade(CladeId("c3".into())),
                "c2",
                EdgeType::EngineeredBy,
            ),
        ];
        let graph = FooGraph::from_edges(&edges);
        assert_eq!(graph.check_backbone_acyclic(), Ok(()));
        assert_eq!(graph.reticulate_edges().len(), 2);
    }

    #[test]
    fn cross_root_vertical_edge_violates_inv_backbone_same_root() {
        let mut doc = base_doc();
        doc.edges.push(simple_edge(
            "e_bad",
            EdgeSource::Clade(CladeId("c_human".into())),
            "c_agi",
            EdgeType::VerticalDescent,
        ));
        assert!(matches!(
            FooGraph::from_document(&doc),
            Err(GraphError::BackboneCrossRootEdge { .. })
        ));
    }

    #[test]
    fn engineered_origin_requires_matching_engineered_by_edge() {
        let mut doc = base_doc();
        doc.edges.retain(|e| e.edge_type != EdgeType::EngineeredBy);
        assert_eq!(
            FooGraph::from_document(&doc).unwrap_err(),
            GraphError::EngineeredOriginMissingEdge {
                root_id: "r2".into()
            }
        );
    }

    #[test]
    fn duplicate_and_missing_references_are_rejected() {
        let mut dup = base_doc();
        dup.clades.push(dup.clades[0].clone());
        assert!(matches!(
            FooGraph::from_document(&dup),
            Err(GraphError::DuplicateId { kind: "clade", .. })
        ));

        let mut missing = base_doc();
        missing.clades[0].substrate = SubstrateCode("SUB:DOES_NOT_EXIST".into());
        assert!(matches!(
            FooGraph::from_document(&missing),
            Err(GraphError::MissingReference {
                target_kind: "substrate",
                ..
            })
        ));
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn mrca_grades_and_temporal_slicing() {
        let doc = base_doc();
        let graph = FooGraph::from_document(&doc).expect("valid doc");

        let make_mapping =
            |target: VernacularTargetRef, start: Option<i32>, end: Option<i32>| VernacularMapping {
                target,
                era_span: EraSpan {
                    start_year: start,
                    end_year: end,
                    label: "span".into(),
                },
                confidence: 0.9,
                notes: None,
                evidence_ids: vec![],
            };

        // Single clade -> Monophyletic
        let mono = RawVernacularInput {
            id: VernacularId("v1".into()),
            term: "Human".into(),
            language_or_culture: "en".into(),
            mappings: NonEmpty::try_from(vec![make_mapping(
                VernacularTargetRef::Clade(CladeId("c_human".into())),
                None,
                None,
            )])
            .unwrap(),
        };
        let r_mono = graph.resolve_vernacular_at_year(&mono, None);
        assert_eq!(
            r_mono.computed_phylogenetic_grade,
            PhylogeneticGrade::Monophyletic
        );
        assert_eq!(r_mono.mrca_clade_ids, vec![CladeId("c_human".into())]);

        // Ancestor + subset of descendants -> Paraphyletic
        let para = RawVernacularInput {
            id: VernacularId("v2".into()),
            term: "Amniotes-minus-bat".into(),
            language_or_culture: "en".into(),
            mappings: NonEmpty::try_from(vec![
                make_mapping(
                    VernacularTargetRef::Clade(CladeId("c_amniota".into())),
                    None,
                    None,
                ),
                make_mapping(
                    VernacularTargetRef::Clade(CladeId("c_human".into())),
                    None,
                    None,
                ),
            ])
            .unwrap(),
        };
        let r_para = graph.resolve_vernacular_at_year(&para, None);
        assert_eq!(
            r_para.computed_phylogenetic_grade,
            PhylogeneticGrade::Paraphyletic
        );
        assert_eq!(r_para.mrca_clade_ids, vec![CladeId("c_amniota".into())]);

        // Two sister tips without MRCA -> Polyphyletic
        let poly_tips = RawVernacularInput {
            id: VernacularId("v3".into()),
            term: "Winged-or-human".into(),
            language_or_culture: "en".into(),
            mappings: NonEmpty::try_from(vec![
                make_mapping(
                    VernacularTargetRef::Clade(CladeId("c_human".into())),
                    None,
                    None,
                ),
                make_mapping(
                    VernacularTargetRef::Clade(CladeId("c_bat".into())),
                    None,
                    None,
                ),
            ])
            .unwrap(),
        };
        let r_poly_tips = graph.resolve_vernacular_at_year(&poly_tips, None);
        assert_eq!(
            r_poly_tips.computed_phylogenetic_grade,
            PhylogeneticGrade::Polyphyletic
        );
        assert_eq!(
            r_poly_tips.mrca_clade_ids,
            vec![CladeId("c_amniota".into())]
        );

        // Appendix only -> NonPhylogenetic
        let non_phylo = RawVernacularInput {
            id: VernacularId("v4".into()),
            term: "Echo".into(),
            language_or_culture: "en".into(),
            mappings: NonEmpty::try_from(vec![make_mapping(
                VernacularTargetRef::Appendix(AppendixId("ap1".into())),
                None,
                None,
            )])
            .unwrap(),
        };
        assert_eq!(
            graph
                .resolve_vernacular_at_year(&non_phylo, None)
                .computed_phylogenetic_grade,
            PhylogeneticGrade::NonPhylogenetic
        );

        // Temporal drift: Monophyletic in 600 CE, Polyphyletic (cross-root) in 1400 CE
        let drift = RawVernacularInput {
            id: VernacularId("v5".into()),
            term: "Drifting".into(),
            language_or_culture: "mixed".into(),
            mappings: NonEmpty::try_from(vec![
                make_mapping(
                    VernacularTargetRef::Clade(CladeId("c_dragon_eu".into())),
                    Some(500),
                    None,
                ),
                make_mapping(
                    VernacularTargetRef::Clade(CladeId("c_agi".into())),
                    Some(1200),
                    Some(1600),
                ),
            ])
            .unwrap(),
        };
        assert_eq!(
            graph
                .resolve_vernacular_at_year(&drift, Some(600))
                .computed_phylogenetic_grade,
            PhylogeneticGrade::Monophyletic
        );
        assert_eq!(
            graph
                .resolve_vernacular_at_year(&drift, Some(1400))
                .computed_phylogenetic_grade,
            PhylogeneticGrade::Polyphyletic
        );
    }
}
