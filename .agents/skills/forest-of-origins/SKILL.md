---
name: forest-of-origins
description: Architecture, invariants, conventions, and Rust-first Zero-Python toolchain workflows for the Forest of Origins Taxonomy & Ontology Specification (FOO-Spec).
---
# Forest of Origins (`FOO-Spec`)

Authoritative specification: `/home/antigravity/upload/Forest of Origins Taxonomy & Ontology Specification.md` (mirrored in-repo at `docs/spec/FOO-Spec.md`).

## Repositories, Licensing & Credentials

- **GitHub Organization**: `forest-of-origins`
  - Monorepo: `forest-of-origins/forest-of-origins` (local: `/home/antigravity/forest-of-origins/forest-of-origins`)
  - Org Profile & Governance: `forest-of-origins/.github` (local: `/home/antigravity/forest-of-origins/.github`)
- **Dual Licensing**:
  - Code (`crates/`, `web/`, CI): `MIT OR Apache-2.0` (`LICENSE-MIT`, `LICENSE-APACHE`)
  - Specification & Corpus Data (`docs/`, `data/`, `schemas/`): `CC-BY-4.0` (`LICENSE-DATA-CC-BY-4.0`)
- **Credential Architecture (Network Secrets — NEVER print values)**:
  - `FOO_GITHUB_GIT_AUTH`: Basic auth secret for `github.com` (`username=x-access-token`), consumed by `$HOME/.local/bin/git-credential-foo` scoped strictly to `https://github.com/forest-of-origins`.
  - `FOO_GITHUB_TOKEN`: Bearer auth secret for `api.github.com` REST API operations (e.g., PRs, repo inspection).

## Core Architecture Doctrine

- **Universal Naturalism & Epistemic Optimism**: Pre-scientific myth/folklore entities are modeled as natural systems operating under physical laws or sensory bandwidths not yet unified.
- **Rust-first Zero-Python SSOT**: Do **not** introduce Python or LinkML. `foo-core` is the Single Source of Truth using Newtype IDs, tagged enums, and `NonEmpty<T>` to enforce invariants at compile time and deserialization boundaries.
  - JSON Schema (`schemas/foo-spec.schema.json`) is generated via `schemars` — never hand-edit generated files.
  - TypeScript types (`web/src/generated/`) are generated via `ts-rs` — never hand-edit generated bindings.
  - Future RDF/Turtle/JSON-LD export targets `Oxigraph` natively in Rust.

## System Axioms (`AX-01`–`AX-08`)

- `AX-01` **Universal Skeleton / Prioritized Content**: Reserve slots for exo-life, extra-planar, and synthetic minds; start with global myth/folklore (`1B`) as pre-scientific field records.
- `AX-02` **Origin ⊥ Substrate**: Never split top-level taxonomy into "material vs. magic"; separate `OriginRoot` from `Substrate`.
- `AX-03` **Reticulate Evolution**: Support DAGs/networks (vertical descent, HGT, engineered rewriting, memetic/weight iteration), not strictly bifurcating trees.
- `AX-04` **Unified Lineage Concept (USC)**: Minimal unit is an independently evolving lineage; cross-origin fusions become `CompositeEntity`.
- `AX-05` **Strip Transformed & Post-Somatic States**: Undead, vampirism, lycanthropy, possession are never species nodes; split into host lineage + `ConditionOverlay` / `CausalAgent`.
- `AX-06` **Autonomy vs. Artifact Split**: Entry into `L1` depends on homeostasis + descent-with-modification potential, not artificiality; static artifacts/echoes go to `AppendixRecord`.
- `AX-07` **Rankless Clades + Dual Index**: *PhyloCode*-style rankless nested clades paired with external `EcologicalGuild` tags and `VernacularTerm` mappings.
- `AX-08` **No Theological Exceptions**: Deities/eldritch entities are polyphyletic vernaculars or unmapped phenomena; `INCERTAE_SEDIS` / `Hypothetical` entries must carry `falsifiable_predictions`.

## Five-Layer Orthogonal Architecture

- **L0 (`Substrate` / `PlaneEnvironment`)**: Physical media and environment parameters (attributes, not ancestors or clades).
  - Substrates: `SUB:BAR.CARBON`, `SUB:BAR.EXOTIC`, `SUB:CMP.SILICON`, `SUB:CMP.QUANTUM`, `SUB:FLD.PLASMA`, `SUB:FLD.METEO`, `SUB:NBY.HDP`, `SUB:MEM.EMERGENT`, `SUB:UNKNOWN`.
  - Environments: `ENV:STD_BARYON_3D`, `ENV:SUBSPACE_COMPACT`, `ENV:HIGH_ENERGY_STELLAR`, `ENV:DIGITAL_NETWORK`, `ENV:HIGHER_DIM_MANIFOLD`.
- **L1 (`OriginRoot` + *PhyloCode* Clade DAG)**: Independent rooted DAGs (`ROOT-Terra`, `ROOT-Exo-*`, `ROOT-Plane-*`) connected by `PhylogeneticEdge` (`VerticalDescent`, `HybridOrigin`, `HorizontalTransfer`, `MemeticBranch`, `EngineeredBy`).
- **L2 (States, Composites & Appendix)**: `CompositeEntity`, `ConditionOverlay` + `CausalAgent`, `AppendixRecord`.
- **L3 (`EcologicalGuild`)**: Cross-tree non-phylogenetic functional tags.
- **L4 (`VernacularTerm` / `Evidence` / `EpistemicProfile`)**: Many-to-many cross-cultural mappings with confidence, era spans, and computed monophyly/polyphyly grades.

## Life Criteria & 6-Step Triage Pipeline

Evaluate every observation against `LifeCriteriaVector` (`boundary_maintenance`, `metabolism_or_info_flux`, `adaptive_response`, `descent_with_modification`):
1. Pure abiotic phenomenon → `AppendixRecord (ABIOTIC_PHENOMENON)`
2. Death / external state change → `FIELD_ECHO`, `POST_SOMATIC_MORPH`, or `AGENT_INDUCED_STATE` + `CausalAgent`
3. Multi-origin assembly → `CompositeEntity (SYMBIONT_HOLOBIONT / CHIMERA / EMBODIED_VESSEL)`
4. Threshold check → `unknown_axes` ⇒ `CladeNode (INCERTAE_SEDIS)`; lacks first 3 ⇒ `STATIC_ARTIFACT_OR_AUTOMATON`; lacks 4th ⇒ `AUTONOMOUS_SINGLETON_ARTIFACT`
5. Enter `L1` → shared ancestor (existing `OriginRoot`), explicit `creator_ref` (`SECONDARY_ENGINEERED_ORIGIN`), or novel (`PRIMARY_ABIOGENESIS / MEMETIC_EMERGENCE / UNKNOWN_EXTERNAL`).

## Cargo Workspace Blueprint & Roadmap

```text
forest-of-origins/
├── Cargo.toml
├── crates/
│   ├── foo-core/    # L0-L4 domain types, Newtype IDs, JsonSchema & TS derives
│   ├── foo-graph/   # petgraph DAG engine, INV-* checks, MRCA/grade algorithms
│   ├── foo-cli/     # clap CLI: validate data, export schema/TS/RDF, build bundles
│   ├── foo-db/      # Phase 2: SQLite (FTS5) / PostgreSQL via sqlx (optional CozoDB/Oxigraph)
│   ├── foo-server/  # Optional: axum + utoipa OpenAPI
│   └── foo-wasm/    # wasm-bindgen browser engine
├── schemas/         # Generated by foo-cli (do not hand-edit)
├── data/            # GitOps SSOT (TOML): l0, roots, clades, edges, composites, conditions, appendices, guilds, evidence, vernaculars
└── web/             # Thin TS frontend (Cytoscape.js / D3.js + foo-wasm + ts-rs types)
```

Phases:
1. **Phase 1**: GitOps `data/` + `foo-cli` (`bundle.json`) + `foo-wasm` static atlas.
2. **Phase 2**: SQLite (FTS5) / PostgreSQL + `axum` + `sqlx` + `utoipa`.
3. **Phase 3**: CozoDB (Datalog multi-hop HGT queries) + Oxigraph (`foo-cli export-rdf` for RDF/Turtle/JSON-LD).

## Automated Invariants (`INV-*`)

- `INV-NO-ABIOTIC-IN-CLADE` (compile-time): `PhylogeneticEdge.target_id: CladeId` rejects `AppendixId`.
- `INV-ENGINEERED-CROSSREF` (compile-time + graph): `SecondaryEngineeredOrigin` requires `creator_ref` and a matching `ENGINEERED_BY` edge.
- `INV-POST-SOMATIC-HOST` (compile-time): `PostSomaticMorph` requires `NonEmpty<CladeId>`.
- `INV-EPISTEMIC-PREDICTION` (deserialization): `Hypothetical` / `IncertaeSedis` require `NonEmpty<String>` `falsifiable_predictions`.
- `INV-COMPOSITE-MIN-TWO` (smart constructor): `CompositeEntity.components.len() >= 2`, all `ACTIVE` with distinct sources.
- `INV-DAG-ACYCLIC` (`foo-graph` CI): `petgraph::algo::is_cyclic_directed` on backbone `EdgeFiltered` view.
- `INV-BACKBONE-SAME-ROOT` (`foo-graph` CI): `VerticalDescent` / `HybridOrigin` endpoints share the same `root_id`.
- `INV-COMPUTED-GRADE-READONLY` (type split): `RawVernacularInput` omits `computed_phylogenetic_grade`; only `foo-graph` produces `ResolvedVernacular`.

## Preinstalled Toolchain & Commands

- Rust (`rustc`, `cargo`, `clippy`, `rustfmt`, target `wasm32-unknown-unknown`), `lld`, `libclang-dev`
- Wasm: `wasm-pack` (`0.15.2`), `wasm-bindgen` (`0.2.130`), `wasm-opt` (`binaryen 134` in `~/.local/binaryen/bin`)
- Cargo helper: `cargo binstall` (`1.31.0`)
- Data/Schema/TS: `taplo` (`0.10.0`), `node` v22, `pnpm`, `yarn`, `tsc`, `jq`
- Database: `sqlite3` (Ubuntu build with FTS5 symlinked in `~/.local/bin/sqlite3`), `libsqlite3-dev`, `libssl-dev`

Common commands:
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- `cargo run -p foo-cli -- export-schema --out schemas/foo-spec.schema.json`
- `cargo run -p foo-cli -- validate data`
- `cargo run -p foo-cli -- build-bundle --data data --out dist/bundle.json`
- `wasm-pack build --target web crates/foo-wasm`
- `taplo fmt --check && taplo check`
- `pnpm --dir web typecheck && pnpm --dir web build`

## Verified Crate Notes (`schemars 1` / `ts-rs 12` / `serde`)

- `NonEmpty<T>` can implement `Serialize` manually (delegating to `self.0.serialize(...)`) so `T: Clone` is not required for serialization.
- `ts-rs 12` emits `failed to parse serde attribute` warnings for `transparent`, `try_from`, and `into`, though single-field tuple structs still export cleanly as `string` / `Array<T>`.
- `cargo 1.100` warns on unused non-dev dependencies (`petgraph`, `toml` belong in `dev-dependencies` if only used in tests).
