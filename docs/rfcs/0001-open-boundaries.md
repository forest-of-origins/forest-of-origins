# RFC 0001: Open Architectural Boundaries (`FOO-Spec` §9)

- **Status**: Draft (Tracking)
- **Authors**: Forest of Origins Maintainers
- **Created**: 2026-12-24
- **Axioms Affected**: `AX-02`, `AX-03`, `AX-04`, `AX-07`, `AX-08`
- **Invariants Affected**: `INV-DAG-ACYCLIC`, `INV-BACKBONE-SAME-ROOT`, `INV-COMPUTED-GRADE-READONLY`

## Summary

This RFC tracks the five open architectural boundary questions identified in Section 9 of [`docs/spec/FOO-Spec.md`](../spec/FOO-Spec.md). Each boundary should be resolved in its own follow-up RFC before Phase 2 (`foo-db` / `foo-server`) stabilizes the schema.

## Open Boundaries

### 1. Memetic Emergence (`MEMETIC_EMERGENCE`) vs. Host Neural Networks

- **Question**: Should `SUB:MEM.EMERGENT` lineages form independent `OriginRoot` trees, or must they always be modeled as a `CompositeEntity` anchored to host populations?
- **Key trade-offs**: Independence keeps `L1` clean for self-propagating cultural replicators, while mandatory `CompositeEntity` modeling highlights metabolic/computational dependency on host brains.
- **Target decision**: Split out into a dedicated RFC before populating Phase 1 memetic folklore entries.

### 2. Cross-Root Hybridization & HGT Weight Normalization

- **Question**: When `HYBRID_ORIGIN` or `HORIZONTAL_TRANSFER` edges exist, how should MRCA and `computed_phylogenetic_grade` handle reticulate ancestor sets rather than ignoring non-backbone edges?
- **Key trade-offs**: Pure backbone MRCA guarantees acyclic efficiency (`INV-DAG-ACYCLIC`); weighted network ancestry better reflects chimeric lineages and horizontal transfers.
- **Target decision**: Define exact mathematical semantics and property tests in `foo-graph` during M2.

### 3. `data/` Serialization Format: TOML vs. YAML vs. JSON5

- **Question**: Between TOML, YAML, and JSON5, which format best balances readability for non-programmer folklore scholars with Rust `serde` strong-typing safety?
- **Current baseline**: TOML (`data/**/*.toml`) paired with `taplo` + `schemas/foo-spec.schema.json` to avoid YAML implicit type-coercion pitfalls while staying human-friendly and diff-friendly.
- **Target decision**: Re-evaluate after authoring the first 20–30 cross-cultural entries.

### 4. Temporal Slicing (`era_span`) & Semantic Drift Indexing

- **Question**: How should `VernacularTerm` mapping shifts across centuries (e.g., 12c, 16c, 21c) be indexed with minimal redundancy in `foo-graph` and `foo-wasm`?
- **Key trade-offs**: Flat versioned edges are simple to diff in Git; interval-indexed snapshots enable fast client-side era filtering inside `foo-wasm`.
- **Target decision**: Design the `VernacularTerm` temporal schema before implementing L4 records in M2.

### 5. Dual-Write Consistency Across `petgraph`, `CozoDB`, and `Oxigraph`

- **Question**: In Phase 3, how does `foo-cli` guarantee audit consistency across GitOps plain-text files, Datalog rule stores (`CozoDB`), and RDF triple projections (`Oxigraph`) via append-only `NomenclaturalEvent` logs?
- **Current baseline**: Git remains the single source of truth; database and RDF stores are strictly derived read projections rebuilt deterministically by `foo-cli`.
- **Target decision**: Specify projection checksums and append-only event schemas prior to Phase 3.

## Verification

Resolving any item above requires:
1. A dedicated follow-up RFC referencing this document.
2. Corresponding Rust type and invariant updates in `foo-core` / `foo-graph`.
3. Passing SSOT regeneration (`schemas/foo-spec.schema.json`, `web/src/generated/`) and `data/` validation checks.
