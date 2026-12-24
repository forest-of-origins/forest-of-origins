//! Public `Datalog` reasoning API, normalized reticulate ancestry profiles,
//! cross-origin dependency closures, and `foo-graph` parity verification.

use std::collections::{BTreeMap, BTreeSet};

use ascent::Dual;
use foo_core::{
    CladeId, ComponentRef, ConditionKind, EdgeSource, EdgeType, OriginClass, ResolvedBundle,
};
use foo_graph::FooGraph;
use serde::{Deserialize, Serialize};

use crate::DatalogError;
use crate::rules::{FooDatalogProgram, WEIGHT_SCALE};

/// Interner mapping canonical string IDs deterministically to compact `u32` symbols.
#[derive(Default)]
struct Interner {
    to_id: BTreeMap<String, u32>,
    names: Vec<String>,
}

impl Interner {
    fn intern(&mut self, value: &str) -> Result<u32, DatalogError> {
        if let Some(&id) = self.to_id.get(value) {
            return Ok(id);
        }
        let id = u32::try_from(self.names.len())
            .map_err(|_| DatalogError::SymbolOverflow(self.names.len()))?;
        let owned = value.to_owned();
        self.to_id.insert(owned.clone(), id);
        self.names.push(owned);
        Ok(id)
    }

    fn name(&self, id: u32) -> &str {
        self.names
            .get(usize::try_from(id).unwrap_or(usize::MAX))
            .map_or("", String::as_str)
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn scale_weight(weight: Option<f64>) -> u32 {
    let clamped = weight.unwrap_or(1.0).clamp(0.0, 1.0);
    (clamped * f64::from(WEIGHT_SCALE)).round() as u32
}

fn unscale_weight(scaled: u32) -> f64 {
    f64::from(scaled) / f64::from(WEIGHT_SCALE)
}

fn round6(value: f64) -> f64 {
    (value * f64::from(WEIGHT_SCALE)).round() / f64::from(WEIGHT_SCALE)
}

/// Shortest-hop backbone ancestor record derived by `Ascent`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackboneAncestor {
    pub clade_id: String,
    pub min_hops: u32,
}

/// Normalized incoming `HYBRID_ORIGIN` parent contribution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HybridParent {
    pub clade_id: String,
    pub raw_weight: f64,
    pub normalized_weight: f64,
}

/// Multi-hop reticulate ancestor containing at least one non-backbone edge.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReticulateAncestor {
    pub source_clade_id: String,
    pub source_root_id: String,
    pub min_hops: u32,
    pub max_strength: f64,
    pub cross_root: bool,
}

/// Normalized contribution of an `OriginRoot` to a clade's combined ancestry vector.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RootContribution {
    pub root_id: String,
    pub normalized_weight: f64,
    pub is_backbone_root: bool,
}

/// Per-clade reticulate ancestry profile computed orthogonally to backbone grade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReticulateAncestryProfile {
    pub clade_id: String,
    pub backbone_root_id: String,
    pub backbone_ancestors: Vec<BackboneAncestor>,
    pub hybrid_parents: Vec<HybridParent>,
    pub reticulate_ancestors: Vec<ReticulateAncestor>,
    pub contributing_roots: Vec<RootContribution>,
}

/// Summary of a derived multi-hop reticulate path between two clades.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReticulatePathSummary {
    pub source_clade_id: String,
    pub source_root_id: String,
    pub target_clade_id: String,
    pub target_root_id: String,
    pub min_hops: u32,
    pub max_strength: f64,
    pub cross_root: bool,
}

/// Summary of cross-root influence inferred by `Datalog` rules.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RootInfluenceSummary {
    pub source_root_id: String,
    pub target_root_id: String,
    pub min_hops: u32,
    pub max_strength: f64,
    pub host_ecology_coupled: bool,
}

/// Cross-origin dependency closure for an L2 entity (`CompositeEntity`, `ConditionOverlay`, `AppendixRecord`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DependencyClosure {
    pub entity_id: String,
    pub entity_kind: String,
    pub name: String,
    pub direct_root_ids: Vec<String>,
    pub transitive_root_ids: Vec<String>,
    pub has_appendix_component: bool,
    pub is_cross_origin: bool,
    pub reticulate_coupled: bool,
}

/// Counts from declarative `Datalog` invariant probes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatalogInvariantReport {
    pub checks_passed: usize,
    pub backbone_pairs: usize,
    pub reticulate_pairs: usize,
    pub root_influences: usize,
}

/// Complete deterministic `Datalog` inference output for a validated corpus.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DatalogInferenceReport {
    pub invariants: DatalogInvariantReport,
    pub root_influences: Vec<RootInfluenceSummary>,
    pub reticulate_paths: Vec<ReticulatePathSummary>,
    pub hybrid_clades: Vec<String>,
    pub dependencies: Vec<DependencyClosure>,
}

/// Compiled pure-Rust `Ascent` `Datalog` reasoning engine for `FOO-Spec`.
#[derive(Debug, Clone)]
pub struct FooDatalogEngine {
    report: DatalogInferenceReport,
    profiles: BTreeMap<String, ReticulateAncestryProfile>,
}

#[allow(clippy::too_many_lines)]
fn populate_program(
    bundle: &ResolvedBundle,
    interner: &mut Interner,
) -> Result<FooDatalogProgram, DatalogError> {
    let mut prog = FooDatalogProgram::default();
    let mut clade_root_map: BTreeMap<String, String> = BTreeMap::new();

    for root in &bundle.roots {
        let r_id = interner.intern(&root.id.0)?;
        if matches!(root.origin, OriginClass::SecondaryEngineeredOrigin { .. }) {
            prog.engineered_root.push((r_id,));
        }
        for host in &root.host_ecology_refs {
            let h_id = interner.intern(&host.0)?;
            prog.host_ecology.push((h_id, r_id));
        }
    }

    for clade in &bundle.clades {
        let c_id = interner.intern(&clade.id.0)?;
        let r_id = interner.intern(&clade.root_id.0)?;
        prog.clade_in_root.push((c_id, r_id));
        clade_root_map.insert(clade.id.0.clone(), clade.root_id.0.clone());
    }

    for edge in &bundle.edges {
        let dst = interner.intern(&edge.target_id.0)?;
        let w = scale_weight(edge.weight);
        if edge.edge_type == EdgeType::EngineeredBy
            && let Some(root_str) = clade_root_map.get(&edge.target_id.0)
        {
            let r_id = interner.intern(root_str)?;
            prog.engineered_by_to_root.push((r_id,));
        }
        if let EdgeSource::Clade(src_clade) = &edge.source {
            let src = interner.intern(&src_clade.0)?;
            match edge.edge_type {
                EdgeType::VerticalDescent => {
                    prog.backbone_edge.push((src, dst, w));
                    prog.same_root_backbone_edge.push((src, dst));
                }
                EdgeType::HybridOrigin => {
                    prog.backbone_edge.push((src, dst, w));
                    prog.hybrid_edge.push((src, dst, w));
                    prog.same_root_backbone_edge.push((src, dst));
                }
                EdgeType::MemeticBranch => {
                    prog.backbone_edge.push((src, dst, w));
                }
                EdgeType::HorizontalTransfer => {
                    prog.reticulate_edge.push((src, dst, w, 1));
                }
                EdgeType::EngineeredBy => {
                    prog.reticulate_edge.push((src, dst, w, 2));
                }
            }
        }
    }

    let mut agent_origins: BTreeMap<String, String> = BTreeMap::new();
    for agent in &bundle.agents {
        if let Some(origin) = &agent.origin_clade_id {
            agent_origins.insert(agent.id.0.clone(), origin.0.clone());
        }
    }

    for app in &bundle.appendices {
        let a_id = interner.intern(&app.id.0)?;
        if let Some(src_clade) = &app.derived_from_clade_id {
            let c_id = interner.intern(&src_clade.0)?;
            prog.appendix_derived.push((a_id, c_id));
        }
    }

    for comp in &bundle.composites {
        let cp_id = interner.intern(&comp.id().0)?;
        for part in comp.components() {
            let member = match &part.entity {
                ComponentRef::Clade(id) => interner.intern(&id.0)?,
                ComponentRef::Appendix(id) => interner.intern(&id.0)?,
            };
            prog.composite_member.push((cp_id, member));
        }
    }

    for cond in &bundle.conditions {
        let cd_id = interner.intern(&cond.id.0)?;
        let hosts = match &cond.kind {
            ConditionKind::AgentInducedState {
                causal_agent_id,
                eligible_host_clade_ids,
            } => {
                if let Some(origin_clade) = agent_origins.get(&causal_agent_id.0) {
                    let oc_id = interner.intern(origin_clade)?;
                    prog.condition_agent_origin.push((cd_id, oc_id));
                }
                eligible_host_clade_ids.as_slice()
            }
            ConditionKind::PostSomaticMorph {
                eligible_host_clade_ids,
            }
            | ConditionKind::PhenotypicPlasticity {
                eligible_host_clade_ids,
                ..
            } => eligible_host_clade_ids.as_slice(),
        };
        for host in hosts {
            let h_id = interner.intern(&host.0)?;
            prog.condition_host.push((cd_id, h_id));
        }
    }

    Ok(prog)
}

fn check_invariants(prog: &FooDatalogProgram, interner: &Interner) -> Result<usize, DatalogError> {
    if let Some(&(c,)) = prog.cycle_violation.first() {
        return Err(DatalogError::InvariantViolation {
            rule: "INV-DAG-ACYCLIC".to_owned(),
            detail: format!("backbone cycle reaches clade '{}'", interner.name(c)),
        });
    }
    if let Some(&(a, b)) = prog.cross_root_backbone_violation.first() {
        return Err(DatalogError::InvariantViolation {
            rule: "INV-BACKBONE-SAME-ROOT".to_owned(),
            detail: format!(
                "cross-root backbone edge '{}' -> '{}'",
                interner.name(a),
                interner.name(b)
            ),
        });
    }
    if let Some(&(r,)) = prog.missing_engineered_edge_violation.first() {
        return Err(DatalogError::InvariantViolation {
            rule: "INV-ENGINEERED-CROSSREF".to_owned(),
            detail: format!(
                "engineered root '{}' lacks incoming ENGINEERED_BY edge",
                interner.name(r)
            ),
        });
    }
    Ok(3)
}

fn build_contributing_roots(
    backbone_root_id: &str,
    reticulate_ancestors: &[ReticulateAncestor],
) -> Vec<RootContribution> {
    let mut raw: BTreeMap<String, f64> = BTreeMap::new();
    raw.insert(backbone_root_id.to_owned(), 1.0);
    for anc in reticulate_ancestors {
        if anc.cross_root {
            let entry = raw.entry(anc.source_root_id.clone()).or_insert(0.0);
            if anc.max_strength > *entry {
                *entry = anc.max_strength;
            }
        }
    }
    let total: f64 = raw.values().sum();
    let denom = if total > 0.0 { total } else { 1.0 };
    raw.into_iter()
        .map(|(root_id, weight)| RootContribution {
            is_backbone_root: root_id == backbone_root_id,
            normalized_weight: round6(weight / denom),
            root_id,
        })
        .collect()
}

fn collect_dependencies(
    bundle: &ResolvedBundle,
    prog: &FooDatalogProgram,
    interner: &Interner,
) -> Vec<DependencyClosure> {
    let mut direct_map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for &(e, r) in &prog.entity_root_dep {
        direct_map
            .entry(interner.name(e).to_owned())
            .or_default()
            .insert(interner.name(r).to_owned());
    }
    let mut trans_map: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for &(e, r) in &prog.entity_transitive_root_dep {
        trans_map
            .entry(interner.name(e).to_owned())
            .or_default()
            .insert(interner.name(r).to_owned());
    }
    let coupled: BTreeSet<String> = prog
        .composite_reticulate_coupled
        .iter()
        .map(|&(cp,)| interner.name(cp).to_owned())
        .collect();

    let mut deps = Vec::new();
    for comp in &bundle.composites {
        let id = comp.id().0.clone();
        let direct: Vec<String> = direct_map.get(&id).into_iter().flatten().cloned().collect();
        let transitive: Vec<String> = trans_map.get(&id).into_iter().flatten().cloned().collect();
        let has_appendix = comp
            .components()
            .iter()
            .any(|p| matches!(p.entity, ComponentRef::Appendix(_)));
        deps.push(DependencyClosure {
            is_cross_origin: direct.len() > 1,
            reticulate_coupled: coupled.contains(&id),
            direct_root_ids: direct,
            transitive_root_ids: transitive,
            has_appendix_component: has_appendix,
            entity_id: id,
            entity_kind: "composite".to_owned(),
            name: comp.name().to_owned(),
        });
    }
    for cond in &bundle.conditions {
        let id = cond.id.0.clone();
        let direct: Vec<String> = direct_map.get(&id).into_iter().flatten().cloned().collect();
        let transitive: Vec<String> = trans_map.get(&id).into_iter().flatten().cloned().collect();
        deps.push(DependencyClosure {
            is_cross_origin: direct.len() > 1,
            reticulate_coupled: false,
            direct_root_ids: direct,
            transitive_root_ids: transitive,
            has_appendix_component: false,
            entity_id: id,
            entity_kind: "condition".to_owned(),
            name: cond.name.clone(),
        });
    }
    for app in &bundle.appendices {
        let id = app.id.0.clone();
        let direct: Vec<String> = direct_map.get(&id).into_iter().flatten().cloned().collect();
        let transitive: Vec<String> = trans_map.get(&id).into_iter().flatten().cloned().collect();
        deps.push(DependencyClosure {
            is_cross_origin: direct.len() > 1,
            reticulate_coupled: false,
            direct_root_ids: direct,
            transitive_root_ids: transitive,
            has_appendix_component: false,
            entity_id: id,
            entity_kind: "appendix".to_owned(),
            name: app.name.clone(),
        });
    }
    deps.sort_by(|a, b| a.entity_id.cmp(&b.entity_id));
    deps
}

impl FooDatalogEngine {
    /// Materializes facts from a validated [`ResolvedBundle`], executes `Ascent`
    /// fixed-point rules, verifies declarative invariants, and builds sorted profiles.
    #[allow(clippy::too_many_lines)]
    pub fn from_bundle(bundle: &ResolvedBundle) -> Result<Self, DatalogError> {
        let mut interner = Interner::default();
        let mut prog = populate_program(bundle, &mut interner)?;
        prog.run();
        let checks_passed = check_invariants(&prog, &interner)?;

        let clade_roots: BTreeMap<String, String> = bundle
            .clades
            .iter()
            .map(|c| (c.id.0.clone(), c.root_id.0.clone()))
            .collect();

        let mut backbone_by_target: BTreeMap<String, Vec<BackboneAncestor>> = BTreeMap::new();
        for &(anc, dst, Dual(hops)) in &prog.backbone_min_hops {
            backbone_by_target
                .entry(interner.name(dst).to_owned())
                .or_default()
                .push(BackboneAncestor {
                    clade_id: interner.name(anc).to_owned(),
                    min_hops: hops,
                });
        }
        for list in backbone_by_target.values_mut() {
            list.sort_by(|a, b| {
                a.min_hops
                    .cmp(&b.min_hops)
                    .then_with(|| a.clade_id.cmp(&b.clade_id))
            });
        }

        let mut hybrid_raw: BTreeMap<String, Vec<(String, u32)>> = BTreeMap::new();
        for &(src, dst, w) in &prog.hybrid_edge {
            hybrid_raw
                .entry(interner.name(dst).to_owned())
                .or_default()
                .push((interner.name(src).to_owned(), w));
        }

        let mut strength_map: BTreeMap<(u32, u32), u32> = BTreeMap::new();
        for &(src, dst, strength) in &prog.reticulate_max_strength {
            strength_map.insert((src, dst), strength);
        }

        let mut reticulate_paths = Vec::with_capacity(prog.reticulate_min_hops.len());
        let mut ret_by_target: BTreeMap<String, Vec<ReticulateAncestor>> = BTreeMap::new();
        for &(src, dst, Dual(hops)) in &prog.reticulate_min_hops {
            let src_id = interner.name(src).to_owned();
            let dst_id = interner.name(dst).to_owned();
            let src_root = clade_roots.get(&src_id).cloned().unwrap_or_default();
            let dst_root = clade_roots.get(&dst_id).cloned().unwrap_or_default();
            let cross_root = src_root != dst_root;
            let max_strength = strength_map
                .get(&(src, dst))
                .copied()
                .map_or(0.0, unscale_weight);

            reticulate_paths.push(ReticulatePathSummary {
                source_clade_id: src_id.clone(),
                source_root_id: src_root.clone(),
                target_clade_id: dst_id.clone(),
                target_root_id: dst_root,
                min_hops: hops,
                max_strength,
                cross_root,
            });
            ret_by_target
                .entry(dst_id)
                .or_default()
                .push(ReticulateAncestor {
                    source_clade_id: src_id,
                    source_root_id: src_root,
                    min_hops: hops,
                    max_strength,
                    cross_root,
                });
        }
        reticulate_paths.sort_by(|a, b| {
            a.target_clade_id
                .cmp(&b.target_clade_id)
                .then_with(|| a.min_hops.cmp(&b.min_hops))
                .then_with(|| a.source_clade_id.cmp(&b.source_clade_id))
        });
        for list in ret_by_target.values_mut() {
            list.sort_by(|a, b| {
                a.min_hops
                    .cmp(&b.min_hops)
                    .then_with(|| a.source_clade_id.cmp(&b.source_clade_id))
            });
        }

        let host_dep_pairs: BTreeSet<(u32, u32)> =
            prog.root_host_dependency.iter().copied().collect();
        let mut root_strength_map: BTreeMap<(u32, u32), u32> = BTreeMap::new();
        for &(r1, r2, s) in &prog.root_influence_max_strength {
            root_strength_map.insert((r1, r2), s);
        }
        let mut root_influences = Vec::with_capacity(prog.root_influence_min_hops.len());
        for &(r1, r2, Dual(hops)) in &prog.root_influence_min_hops {
            root_influences.push(RootInfluenceSummary {
                source_root_id: interner.name(r1).to_owned(),
                target_root_id: interner.name(r2).to_owned(),
                min_hops: hops,
                max_strength: root_strength_map
                    .get(&(r1, r2))
                    .copied()
                    .map_or(0.0, unscale_weight),
                host_ecology_coupled: host_dep_pairs.contains(&(r1, r2)),
            });
        }
        root_influences.sort_by(|a, b| {
            a.source_root_id
                .cmp(&b.source_root_id)
                .then_with(|| a.target_root_id.cmp(&b.target_root_id))
        });

        let mut profiles = BTreeMap::new();
        let mut hybrid_clades = Vec::new();
        let mut sorted_clades: Vec<_> = bundle.clades.iter().collect();
        sorted_clades.sort_by(|a, b| a.id.cmp(&b.id));
        for clade in sorted_clades {
            let cid = clade.id.0.clone();
            let backbone_ancestors = backbone_by_target.remove(&cid).unwrap_or_default();
            let reticulate_ancestors = ret_by_target.remove(&cid).unwrap_or_default();
            let hybrid_parents = if let Some(mut raw_list) = hybrid_raw.remove(&cid) {
                raw_list.sort_by(|a, b| a.0.cmp(&b.0));
                let sum: f64 = raw_list.iter().map(|&(_, w)| unscale_weight(w)).sum();
                let denom = if sum > 0.0 { sum } else { 1.0 };
                hybrid_clades.push(cid.clone());
                raw_list
                    .into_iter()
                    .map(|(pid, w)| {
                        let raw_weight = unscale_weight(w);
                        HybridParent {
                            clade_id: pid,
                            raw_weight,
                            normalized_weight: round6(raw_weight / denom),
                        }
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let contributing_roots =
                build_contributing_roots(&clade.root_id.0, &reticulate_ancestors);

            profiles.insert(
                cid.clone(),
                ReticulateAncestryProfile {
                    clade_id: cid,
                    backbone_root_id: clade.root_id.0.clone(),
                    backbone_ancestors,
                    hybrid_parents,
                    reticulate_ancestors,
                    contributing_roots,
                },
            );
        }

        let dependencies = collect_dependencies(bundle, &prog, &interner);
        let report = DatalogInferenceReport {
            invariants: DatalogInvariantReport {
                checks_passed,
                backbone_pairs: prog.backbone_min_hops.len(),
                reticulate_pairs: prog.reticulate_min_hops.len(),
                root_influences: root_influences.len(),
            },
            root_influences,
            reticulate_paths,
            hybrid_clades,
            dependencies,
        };

        Ok(Self { report, profiles })
    }

    /// Confirms 100% agreement between `Datalog` `backbone_ancestors` and `FooGraph::backbone_ancestors`.
    pub fn verify_graph_parity(&self, graph: &FooGraph) -> Result<(), DatalogError> {
        for (clade_id, profile) in &self.profiles {
            let datalog_anc: BTreeSet<String> = profile
                .backbone_ancestors
                .iter()
                .map(|a| a.clade_id.clone())
                .collect();
            let mut graph_anc: BTreeSet<String> = graph
                .backbone_ancestors(&CladeId(clade_id.clone()))
                .into_iter()
                .map(|id| id.0)
                .collect();
            graph_anc.remove(clade_id);
            if datalog_anc != graph_anc {
                return Err(DatalogError::ParityMismatch {
                    clade_id: clade_id.clone(),
                    datalog_count: datalog_anc.len(),
                    graph_count: graph_anc.len(),
                });
            }
        }
        Ok(())
    }

    /// Returns the complete deterministic inference report.
    pub const fn report(&self) -> &DatalogInferenceReport {
        &self.report
    }

    /// Returns the reticulate ancestry profile for a specific clade ID.
    pub fn clade_ancestry(&self, clade_id: &str) -> Option<&ReticulateAncestryProfile> {
        self.profiles.get(clade_id)
    }

    /// Returns all L2 cross-origin dependency closures.
    pub fn dependencies(&self) -> &[DependencyClosure] {
        &self.report.dependencies
    }

    /// Serializes the canonical `DatalogInferenceReport` as deterministic pretty JSON.
    pub fn canonical_closure_json(&self) -> Result<String, DatalogError> {
        let mut json = serde_json::to_string_pretty(&self.report)?;
        json.push('\n');
        Ok(json)
    }

    /// Formats a concise human-readable reasoning summary for CLI and CI logs.
    pub fn format_text_summary(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        let inv = &self.report.invariants;
        let _ = writeln!(
            &mut out,
            "Datalog reasoning OK: {} invariants passed | {} backbone pairs | {} reticulate pairs | {} cross-root influences",
            inv.checks_passed, inv.backbone_pairs, inv.reticulate_pairs, inv.root_influences
        );
        let _ = writeln!(
            &mut out,
            "Hybrid clades: {}",
            if self.report.hybrid_clades.is_empty() {
                "(none)".to_owned()
            } else {
                self.report.hybrid_clades.join(", ")
            }
        );
        let _ = writeln!(&mut out, "Cross-root influences:");
        for inf in &self.report.root_influences {
            let _ = writeln!(
                &mut out,
                "  - {} -> {} (min_hops={}, max_strength={:.4}, host_ecology_coupled={})",
                inf.source_root_id,
                inf.target_root_id,
                inf.min_hops,
                inf.max_strength,
                inf.host_ecology_coupled
            );
        }
        let cross_deps: Vec<_> = self
            .report
            .dependencies
            .iter()
            .filter(|d| d.is_cross_origin || d.reticulate_coupled || d.has_appendix_component)
            .collect();
        let _ = writeln!(&mut out, "Notable L2 dependencies ({}):", cross_deps.len());
        for dep in cross_deps {
            let _ = writeln!(
                &mut out,
                "  - {} [{}] direct={:?} cross_origin={} reticulate_coupled={} appendix={}",
                dep.entity_id,
                dep.entity_kind,
                dep.direct_root_ids,
                dep.is_cross_origin,
                dep.reticulate_coupled,
                dep.has_appendix_component
            );
        }
        out
    }
}
