# Changelog

All notable changes to **Forest of Origins (`FOO-Spec`)** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Community governance & contributor documentation: bilingual `CONTRIBUTING.md`, `CHANGELOG.md`, `SECURITY.md`.
- GitHub collaboration templates: `.github/pull_request_template.md`, `.github/ISSUE_TEMPLATE/config.yml`, `.github/ISSUE_TEMPLATE/bug-report.yml`, and `.github/release.yml` release notes categorization.

### Changed
- Added `PHENOTYPIC_PLASTICITY` option to `.github/ISSUE_TEMPLATE/observation-triage.yml` to stay aligned with `ConditionKind` in `foo-core`.
- Linked governance and contributor documentation from `README.md`.

## [0.1.0] - 2026-12-25

First official public release spanning Phases 0–3, Wave 1 + Wave 2 global folklore corpus, interactive zero-backend Static Atlas, multi-stage pure-Rust Docker image, and automated cross-platform Release + GHCR pipeline (PR #1–#13).

### Added
- **SSOT Domain & Graph Engine (`foo-core`, `foo-graph`, `foo-cli`)**:
  - Pure-Rust (`unsafe_code = "forbid"`, Zero-Python) L0–L4 domain types, newtype IDs, tagged enums, `NonEmpty<T>`, `schemars` JSON Schema export, and `ts-rs` TypeScript binding generation.
  - `petgraph` DAG validator enforcing all 8 `INV-*` invariants, MRCA calculation, and temporal phylogenetic grade resolution (`MONOPHYLETIC`, `PARAPHYLETIC`, `POLYPHYLETIC`, `NON_PHYLOGENETIC`).
  - `foo-cli` toolchain with 8 subcommands: `export-schema`, `validate`, `build-bundle`, `build-index`, `export-rdf`, `sparql`, `reason`, and `audit`.
- **Interactive Static Atlas (`foo-wasm`, `web/`)**:
  - Zero-backend Cytoscape.js atlas powered by `foo-wasm`, deployed live to GitHub Pages (`https://forest-of-origins.github.io/forest-of-origins/`).
  - Vernacular & Era Slicer, Custom MRCA Calculator (`Shift+click`), Global Search (`Ctrl+K` / `/`), Evidence Reverse Lookup (`?ev=`, clickable evidence cards, `EVID` search), in-browser Wasm Draft Validator Sandbox (`TOML`/`JSON`), URL permalinks, PNG/SVG export, and persistent bilingual `繁體中文` / `English` UI (`?lang=en`).
- **Phase 2 Query Layer & REST API (`foo-db`, `foo-server`)**:
  - `sqlx 0.9` SQLite FTS5 read-only projection using single-file `DELETE` journal mode (zero `-wal`/`-shm` sidecars, safe for `--read-only` containers).
  - `axum 0.8` + `utoipa 6.0` OpenAPI 3.1 server exposing `/health`, `/api/v1/openapi.json`, `/api/v1/docs`, corpus, vocabulary, entity filtering, FTS5/CJK search, temporal slicing, graph MRCA, RDF/SPARQL, Datalog, and projection audit endpoints.
- **Phase 3 Semantic Web & Datalog Reasoning (`foo-rdf`, `foo-datalog`)**:
  - Pure-Rust `oxigraph 0.5` (no RocksDB/C++) OWL/RDFS/SKOS/PROV TBox/ABox exporter (`turtle`, `ntriples`, `jsonld`), embedded read-only SPARQL 1.1 evaluator, and 9 declarative SPARQL invariant checks (`schemas/foo-ontology.ttl`).
  - Pure-Rust `ascent 0.8` reticulate ancestry & L2 cross-root dependency reasoning engine, 4-engine `SHA-256` projection audit, and tamper-evident `JSONL` `NomenclaturalEvent` hash-chain ledger (`docs/rfcs/0002-phase3-datalog-and-audit.md`).
- **Global Corpus (`data/` — Wave 1 + Wave 2, 28 TOML files)**:
  - 9 substrates, 5 environments, 8 origin roots, 26 clades (including diamond hybrids `FOO-CL-000012` and `FOO-CL-000026`), 33 edges, 6 composites, 2 causal agents, 5 conditions, 7 appendices, 11 guilds, 17 evidence records, and 14 vernacular terms across East Asia, Europe, Mesopotamia, South Asia, Mesoamerica, Sub-Saharan Africa, and Oceania (2,752 RDF triples, 5 cross-root influences).
- **Containerization, CI & Release Automation**:
  - 5-gate GitHub Actions CI (`Format & Clippy`, `Tests`, `SSOT Drift Check`, `Corpus & Graph Validation`, `Wasm & Web Build`).
  - Multi-stage pure-Rust `Dockerfile` (`debian:bookworm-slim`, non-root `10001:10001`, `--read-only` rootfs compatible, prebuilt artifacts) and GHCR publishing (`ghcr.io/forest-of-origins/forest-of-origins:v0.1.0`).
  - Automated GitHub Release workflow publishing Linux `x86_64`, Linux `aarch64`, and Windows `x86_64` binaries, canonical corpus/schema/RDF/Datalog/audit exports, `SHA256SUMS.txt`, and `foo-audit.json` summaries.
  - Verified `v0.1.0` projection digests:
    - `canonical_bundle_sha256`: `541ae7cc56705d0877e8613437a90e69e0b368da9951e443f635a7ec3fc09ed6`
    - `tbox_ontology_sha256`: `eabe5611af2113276f03c58afab600c6bc79b1218f67178ed7e8883097cea386`
    - `rdf_ntriples_sha256`: `1ca46efb25c52b7df334958d6dc3347a44299d262f8d290e6a2519571398cc68`
    - `datalog_closure_sha256`: `9a7ed403bef1a186dcb6978d3e3c87e724ef454ac1f8d139b8a5916fdf78c0cc`

### Changed
- Removed `macos-latest` from the Release binary matrix due to GitHub-hosted ARM64 runner queue capacity limits (PR #11, #12); macOS users can run via Docker or local `cargo build --release`.
- Upgraded Release artifact actions to native Node.js 24 (`upload-artifact@v7` / `download-artifact@v8`) and filtered downloads to `binaries-*` and `corpus-artifacts` so non-zip `.dockerbuild` records are excluded (PR #13).

[0.1.0]: https://github.com/forest-of-origins/forest-of-origins/releases/tag/v0.1.0
