# RFC 0001: Open Architectural Boundaries (`FOO-Spec` §9)

- **Status**: Accepted (Phase 1 Decisions)
- **Authors**: Forest of Origins Maintainers
- **Created**: 2026-12-24
- **Updated**: 2026-12-24
- **Axioms Affected**: `AX-02`, `AX-03`, `AX-04`, `AX-07`, `AX-08`
- **Invariants Affected**: `INV-DAG-ACYCLIC`, `INV-BACKBONE-SAME-ROOT`, `INV-COMPUTED-GRADE-READONLY`

## Summary

This RFC records the Phase 1 architectural decisions resolving the five open boundary questions identified in Section 9 of [`docs/spec/FOO-Spec.md`](../spec/FOO-Spec.md). These decisions govern the M2 `foo-core`, `foo-graph`, `foo-cli`, `foo-wasm`, and `data/` implementations.

## Phase 1 Decisions

### 1. Memetic Emergence (`MEMETIC_EMERGENCE`) vs. Host Neural Networks — **Accepted**

- **Decision**: Lineages on `SUB:MEM.EMERGENT` may form independent `OriginRoot` trees with `origin_class = "MEMETIC_EMERGENCE"` to preserve their independent evolutionary identity under `AX-04`.
- **Host dependency modeling**: `OriginRoot` carries an optional `host_ecology_refs: Vec<CladeId>` list identifying host clades whose neural or cultural networks sustain the memetic ecology, without forcing every memetic lineage into a `CompositeEntity`.
- **Cross-references**: Every ID in `host_ecology_refs` is verified by `foo-graph` to reference an existing `CladeNode`.

### 2. Cross-Root Hybridization & HGT Weight Normalization — **Accepted (Dual-View Model)**

- **Decision**: `foo-graph` enforces a strict **dual-view model**:
  - **Backbone DAG View** (`VERTICAL_DESCENT`, `HYBRID_ORIGIN`, `MEMETIC_BRANCH`): Enforces acyclicity (`INV-DAG-ACYCLIC`) and same-root integrity for `VERTICAL_DESCENT` / `HYBRID_ORIGIN` (`INV-BACKBONE-SAME-ROOT`). Minimal common ancestor (DAG MRCA) sets and `computed_phylogenetic_grade` (`MONOPHYLETIC`, `PARAPHYLETIC`, `POLYPHYLETIC`, `NON_PHYLOGENETIC`) are computed strictly over this backbone view.
  - **Reticulate Overlay View** (`HORIZONTAL_TRANSFER`, `ENGINEERED_BY`): Queried independently via `FooGraph::reticulate_edges()` to trace cross-root transfers and creator links without polluting backbone monophyly/polyphyly grades.
- **Note**: Weighted network ancestry metrics may be added as a separate Phase 2 query without altering backbone grade invariants.

### 3. `data/` Serialization Format: TOML vs. YAML vs. JSON5 — **Accepted (TOML)**

- **Decision**: Confirmed **TOML** (`data/**/*.toml`) paired with `taplo` and the auto-generated `schemas/foo-spec.schema.json` for Phase 1.
- **Rationale**: Avoids YAML implicit type-coercion hazards while preserving human readability, clean Git diffs, and real-time editor autocompletion/validation without introducing Python tooling.

### 4. Temporal Slicing (`era_span`) & Semantic Drift Indexing — **Accepted**

- **Decision**: Every `VernacularMapping` carries a structured `EraSpan { start_year: Option<i32>, end_year: Option<i32>, label: String }`.
- **Evaluation**: Mappings stay flat and non-redundant in TOML. `foo-graph` computes `computed_phylogenetic_grade` and `mrca_clade_ids` dynamically either across all spans (`at_year = None`) or filtered to a specific year (`at_year = Some(year)`), enabling client-side historical slicing in `foo-wasm`.

### 5. Dual-Write Consistency Across `petgraph`, `CozoDB`, and `Oxigraph` — **Deferred to Phase 3**

- **Phase 1 contract**: Git (`data/**/*.toml`) remains the single source of truth; `foo-cli build-bundle` deterministically produces `ResolvedBundle` JSON projections.
- **Phase 3 follow-up**: Append-only `NomenclaturalEvent` audit logs and projection checksums across `CozoDB` and `Oxigraph` will be specified in a dedicated Phase 3 RFC.

## Verification

All accepted Phase 1 decisions are enforced and tested via:
1. Domain types and `compile_fail` doctests in `crates/foo-core`.
2. Referential integrity, all graph `INV-*` rules, DAG MRCA/grade resolution, and temporal-slicing unit tests in `crates/foo-graph`.
3. Schema generation, `taplo check`, and deterministic `ResolvedBundle` assertions in `foo-cli` and CI Gates 1–5.
