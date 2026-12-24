#![allow(clippy::pedantic)]

use ascent::{Dual, ascent};

/// Fixed-point integer scale representing edge weight `1.0`.
pub(crate) const WEIGHT_SCALE: u32 = 1_000_000;

/// Multiplies two scaled weights in `[0, WEIGHT_SCALE]`, keeping the result monotonically
/// non-increasing so fixed-point evaluation terminates even under mutual HGT cycles.
#[inline]
pub(crate) fn mul_scaled(a: u32, b: u32) -> u32 {
    let prod = (u64::from(a) * u64::from(b)) / u64::from(WEIGHT_SCALE);
    u32::try_from(prod).unwrap_or(WEIGHT_SCALE)
}

ascent! {
    /// Compiled pure-Rust `Datalog` + Lattice program for `FOO-Spec` Phase 3 reasoning.
    pub(crate) struct FooDatalogProgram;

    // Input EDB facts (interned u32 IDs)
    relation clade_in_root(u32, u32);
    relation backbone_edge(u32, u32, u32);
    relation hybrid_edge(u32, u32, u32);
    relation same_root_backbone_edge(u32, u32);
    relation reticulate_edge(u32, u32, u32, u8);
    relation engineered_root(u32);
    relation engineered_by_to_root(u32);
    relation host_ecology(u32, u32);
    relation composite_member(u32, u32);
    relation appendix_derived(u32, u32);
    relation condition_host(u32, u32);
    relation condition_agent_origin(u32, u32);

    // Unified edge view (backbone + reticulate)
    relation any_edge(u32, u32, u32);
    any_edge(x, y, w) <-- backbone_edge(x, y, w);
    any_edge(x, y, w) <-- reticulate_edge(x, y, w, _);

    // Backbone shortest-path closure
    lattice backbone_min_hops(u32, u32, Dual<u32>);
    backbone_min_hops(x, y, Dual(1)) <-- backbone_edge(x, y, _);
    backbone_min_hops(x, z, Dual(h + 1)) <--
        backbone_edge(x, y, _),
        backbone_min_hops(y, z, ?Dual(h));

    relation backbone_reach(u32, u32);
    backbone_reach(x, y) <-- backbone_min_hops(x, y, _);

    // Multi-hop reticulate closure: paths containing >= 1 non-backbone edge
    lattice reticulate_min_hops(u32, u32, Dual<u32>);
    reticulate_min_hops(x, y, Dual(1)) <-- reticulate_edge(x, y, _, _);
    reticulate_min_hops(x, z, Dual(h + 1)) <--
        backbone_edge(x, y, _),
        reticulate_min_hops(y, z, ?Dual(h));
    reticulate_min_hops(x, z, Dual(h + 1)) <--
        reticulate_min_hops(x, y, ?Dual(h)),
        any_edge(y, z, _);

    // Maximum attenuated path strength over reticulate paths (u32 joins by max)
    lattice reticulate_max_strength(u32, u32, u32);
    reticulate_max_strength(x, y, *w) <--
        reticulate_edge(x, y, w, _),
        if *w > 0;
    reticulate_max_strength(x, z, p) <--
        backbone_edge(x, y, w1),
        reticulate_max_strength(y, z, w2),
        let p = mul_scaled(*w1, *w2),
        if p > 0;
    reticulate_max_strength(x, z, p) <--
        reticulate_max_strength(x, y, w1),
        any_edge(y, z, w2),
        let p = mul_scaled(*w1, *w2),
        if p > 0;

    // Cross-root influence induced by reticulate paths
    lattice root_influence_min_hops(u32, u32, Dual<u32>);
    root_influence_min_hops(r1, r2, Dual(*h)) <--
        reticulate_min_hops(c1, c2, ?Dual(h)),
        clade_in_root(c1, r1),
        clade_in_root(c2, r2),
        if r1 != r2;

    lattice root_influence_max_strength(u32, u32, u32);
    root_influence_max_strength(r1, r2, *s) <--
        reticulate_max_strength(c1, c2, s),
        clade_in_root(c1, r1),
        clade_in_root(c2, r2),
        if r1 != r2;

    relation root_host_dependency(u32, u32);
    root_host_dependency(hr, r) <--
        host_ecology(c, r),
        clade_in_root(c, hr),
        if hr != r;

    // Cross-origin L2 dependency closures
    relation entity_root_dep(u32, u32);
    entity_root_dep(c, r) <-- clade_in_root(c, r);
    entity_root_dep(a, r) <-- appendix_derived(a, c), clade_in_root(c, r);
    entity_root_dep(cp, r) <-- composite_member(cp, m), entity_root_dep(m, r);
    entity_root_dep(cd, r) <-- condition_host(cd, h), clade_in_root(h, r);
    entity_root_dep(cd, r) <-- condition_agent_origin(cd, c), clade_in_root(c, r);

    relation entity_transitive_root_dep(u32, u32);
    entity_transitive_root_dep(e, r) <-- entity_root_dep(e, r);
    entity_transitive_root_dep(e, r1) <--
        entity_transitive_root_dep(e, r2),
        root_influence_min_hops(r1, r2, _);
    entity_transitive_root_dep(e, r1) <--
        entity_transitive_root_dep(e, r2),
        root_host_dependency(r1, r2);

    relation composite_reticulate_coupled(u32);
    composite_reticulate_coupled(cp) <--
        composite_member(cp, m1),
        composite_member(cp, m2),
        if m1 != m2,
        reticulate_min_hops(m1, m2, _);

    // Declarative Datalog invariant violation probes
    relation cycle_violation(u32);
    cycle_violation(c) <-- backbone_reach(c, c2), if c == c2;

    relation cross_root_backbone_violation(u32, u32);
    cross_root_backbone_violation(a, b) <--
        same_root_backbone_edge(a, b),
        clade_in_root(a, r1),
        clade_in_root(b, r2),
        if r1 != r2;

    relation missing_engineered_edge_violation(u32);
    missing_engineered_edge_violation(r) <--
        engineered_root(r),
        !engineered_by_to_root(r);
}
