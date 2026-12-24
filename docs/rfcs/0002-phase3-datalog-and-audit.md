# RFC 0002: Phase 3 Pure-Rust `Datalog` Reticulate Reasoning & Multi-Projection Audit

- **Status**: Accepted (Phase 3 Decisions)
- **Authors**: Forest of Origins Maintainers
- **Created**: 2026-12-24
- **Axioms Affected**: `AX-02`, `AX-03`, `AX-04`, `AX-06`, `AX-08`
- **Invariants Affected**: `INV-DAG-ACYCLIC`, `INV-BACKBONE-SAME-ROOT`, `INV-ENGINEERED-CROSSREF`, `INV-COMPUTED-GRADE-READONLY`

## Summary

This RFC completes the Phase 3 engineering boundaries deferred from [`RFC 0001`](./0001-open-boundaries.md) §5 and [`FOO-Spec`](../spec/FOO-Spec.md) §8.3, §9 #2, and §9 #5. It adopts **`Ascent 0.8`** (a pure-Rust compiled `Datalog` + Lattice engine) over `CozoDB 0.7.6` for multi-hop reticulate reasoning and establishes a deterministic **4-engine `SHA-256` projection audit** anchored by an append-only, hash-chained `NomenclaturalEvent` ledger (`JSONL`).

## Motivation

In Phase 1 (`foo-graph`), the dual-view model intentionally isolates backbone inheritance (`VERTICAL_DESCENT`, `HYBRID_ORIGIN`, `MEMETIC_BRANCH`) from reticulate edges (`HORIZONTAL_TRANSFER`, `ENGINEERED_BY`) so `computed_phylogenetic_grade` remains exact and acyclic. However, two core questions from `FOO-Spec` §9 remained open:

1. **Multi-hop Reticulate Ancestry & Weight Normalization (§9 #2)**: Cultural and engineered lineages routinely form chains crossing multiple independent `OriginRoot` trees (for example, `FOO-CL-000001` → `FOO-CL-000002` → `FOO-CL-000006` → `FOO-CL-000007` → `FOO-CL-000015`, or diamond hybrid clade `FOO-CL-000012` merging `FOO-CL-000010` and `FOO-CL-000011`). We need declarative fixed-point rules that compute shortest reticulate hops, attenuated path strengths, cross-root influence graphs, and L2 `CompositeEntity` / `ConditionOverlay` dependency closures—guaranteed to terminate even under mutual `HORIZONTAL_TRANSFER` cycles.
2. **Cross-Projection Auditability (§9 #5 / RFC 0001 §5)**: The repository now projects the GitOps TOML SSOT (`data/`) into four distinct engines: `petgraph` (`foo-graph`), `SQLite` FTS5 (`foo-db`), `Oxigraph` RDF/`SPARQL` (`foo-rdf`), and `Datalog` (`foo-datalog`). Maintainers need a cryptographic guarantee that every projection stays consistent with the SSOT and an immutable append-only record of verified revisions.

## Proposal

### 1. Engine Selection: `Ascent 0.8` vs. `CozoDB 0.7.6`

- **Decision**: Use **`ascent = { version = "0.8", default-features = false }`** inside a dedicated crate `crates/foo-datalog`.
- **Rationale**:
  - `ascent 0.8.1` (released August 2026) is actively maintained, compiles declarative `Datalog` + Lattice rules directly to safe Rust (`unsafe_code = "forbid"` passes with zero `unsafe` in macro codegen), has minimal dependencies, and runs in microseconds on `Copy` interned `u32` IDs.
  - `cozo 0.7.6` has had no release since December 2023, pulls in 44+ non-optional crates (including `jieba-rs`, `ndarray`, `chrono-tz`, `pest`, `rmp`), and enables `sqlite3-src` by default, which risks native C linker symbol conflicts with `sqlx`'s bundled `libsqlite3-sys`.
  - Keeping `ascent` isolated behind `foo-datalog` preserves zero bloat in `foo-core` and `foo-wasm`.

### 2. Weighted Reticulate Ancestry Semantics (`FOO-Spec` §9 #2)

- **Backbone Invariance**: `computed_phylogenetic_grade` and `mrca_clade_ids` in `foo-graph` remain strictly backbone-only and read-only (`INV-COMPUTED-GRADE-READONLY`).
- **Orthogonal Fixed-Point Lattices**:
  - Edge weights are clamped into `[0.0, 1.0]` and scaled to integer `u32` in `[0..=1_000_000]` (`WEIGHT_SCALE = 1_000_000`) to avoid floating-point nondeterminism in lattice comparisons.
  - `backbone_min_hops(ancestor, descendant, Dual<u32>)` computes exact shortest backbone distances and checks 100% parity against `FooGraph::backbone_ancestors`.
  - `reticulate_min_hops(src, dst, Dual<u32>)` captures every directed path containing **at least one** non-backbone edge (`HORIZONTAL_TRANSFER` or `ENGINEERED_BY`).
  - `reticulate_max_strength(src, dst, u32)` joins by `max` using saturating integer-scaled multiplication `mul_scaled(w1, w2) = (w1 * w2) / 1_000_000`. Because every factor is `<= 1.0`, strength is monotonically non-increasing along any cycle, guaranteeing finite termination even on mutual HGT cycles.
  - Cross-root influence relations (`root_influence_min_hops`, `root_influence_max_strength`), `root_host_dependency`, and L2 `DependencyClosure` (including `is_cross_origin`, `has_appendix_component`, and `reticulate_coupled`) derive declaratively from the same fixed point.
  - Per-clade `contributing_roots` normalizes root influence contributions to sum to `1.0` (rounded deterministically to 6 decimal places), while `hybrid_parents` normalizes incoming `HYBRID_ORIGIN` parent weights.
- **Declarative Invariant Probes**: `FooDatalogProgram` independently verifies `INV-DAG-ACYCLIC`, `INV-BACKBONE-SAME-ROOT`, and `INV-ENGINEERED-CROSSREF`.

### 3. 4-Engine Projection Audit & Hash-Chained `NomenclaturalEvent` Ledger (`FOO-Spec` §9 #5)

- **Canonical `SHA-256` Digests**:
  - `canonical_bundle_sha256`: `SHA-256` over deterministic pretty JSON serialization of `ResolvedBundle`.
  - `tbox_ontology_sha256`: `SHA-256` over deterministic `Turtle` TBox (`schemas/foo-ontology.ttl`).
  - `rdf_ntriples_sha256`: `SHA-256` over deterministic `N-Triples` projection of the full corpus (`TBox` + `ABox`).
  - `datalog_closure_sha256`: `SHA-256` over deterministic `DatalogInferenceReport` JSON.
- **Parity Checks**: `run_projection_audit` checks (1) `foo-graph` backbone parity vs. `foo-datalog`, (2) `foo-db` `SQLite` round-trip `SHA-256` parity (when provided), (3) `foo-rdf` `Oxigraph` 9 `SPARQL` invariants, and (4) `foo-datalog` 3 declarative invariant probes.
- **Append-Only Ledger (`JSONL`)**: Each `NomenclaturalEvent` records `seq` (1-based monotonic), `prev_event_hash` (`"GENESIS"` for `seq == 1`), `event_kind`, `schema_version`, all three core projection hashes, `summary`, and `event_hash` computed via `SHA-256` over those canonical fields. `NomenclaturalLedger::verify_chain` rejects broken sequence numbers, altered hashes, or tampered history.

## Alternatives Considered

- **`CozoDB 0.7.6`**: Deferred due to maintenance dormancy (Dec 2023), large transitive dependency footprint, and C `sqlite3-src` linker conflict risk with `sqlx`.
- **Rewriting `computed_phylogenetic_grade` to merge HGT edges**: Rejected because conflating reticulate myth/gene transfer with vertical common ancestry would erase the exact distinction that `AX-02` and `AX-03` enforce.
- **Mutable database audit table**: Rejected in favor of an append-only `JSONL` hash chain compatible with GitOps review and offline verification.

## Backwards Compatibility & Migration

- Zero changes to `crates/foo-core`, `schemas/foo-spec.schema.json`, `schemas/foo-ontology.ttl`, `web/src/generated/`, or `data/**/*.toml`.
- `schemas/openapi.json` gains 4 read-only endpoints under tag `Reasoning & Audit`.
- Static GitHub Pages atlas and `foo-wasm` remain unchanged and zero-regression.

## Verification

1. `cargo clippy --workspace --all-targets -- -D warnings` with workspace `unsafe_code = "forbid"`.
2. Unit and integration tests in `crates/foo-datalog` covering multi-hop chains, diamond hybrid normalization, cross-origin composite dependencies, synthetic mutual HGT cycle termination, 20-clade `FooGraph` parity, 4-engine audit with in-memory `SQLite`, and `NomenclaturalLedger` tamper detection.
3. End-to-end `foo-cli reason` and `foo-cli audit --out ... --ledger ...` tests (with 2-entry hash-chain append).
4. `tower::oneshot` and live HTTP smoke tests for `/api/v1/datalog/*` and `/api/v1/audit/projections`.
5. CI Gate 4 runs `foo-cli reason --data data --format text` and `foo-cli audit --data data --out /tmp/foo-audit.json` on every PR and push to `main`.
