## Summary / 變更摘要
<!-- Briefly describe what this PR changes and why. / 簡述本次變更內容與動機。 -->

- Linked Issue(s): <!-- e.g., Closes #123 (or N/A) -->

## Type of Change / 變更類型
- [ ] **Corpus (`data/`)** — New or updated TOML entries / evidence (`CC-BY-4.0`)
- [ ] **Rust Engines / CLI / API (`crates/`)** — Pure-Rust code change (`MIT OR Apache-2.0`)
- [ ] **Static Atlas (`web/`, `foo-wasm`)** — Frontend / Wasm change (`MIT OR Apache-2.0`)
- [ ] **Specification / RFC (`docs/`)** — Axiom, invariant, or architecture documentation (`CC-BY-4.0`)
- [ ] **Docker / CI / Governance (`Dockerfile`, `.github/`, root docs)**

## Verification Checklist / 驗證清單
- [ ] **Zero-Python & `unsafe_code = "forbid"`** preserved across all edits.
- [ ] **No hand-edited generated files** in `schemas/` or `web/src/generated/` (if `foo-core`, `foo-server`, or `foo-rdf` TBox changed, regenerated via Gate 3 and committed together).
- [ ] **Corpus changes only (`data/`)**:
  - [ ] Followed ID Registry in [`CONTRIBUTING.md`](https://github.com/forest-of-origins/forest-of-origins/blob/main/CONTRIBUTING.md) (no duplicate IDs; no accidental edits to `FOO-CL-000012` / `FOO-CL-000015` test-anchored edges).
  - [ ] Included `falsifiable_predictions` for `HYPOTHETICAL` / `INCERTAE_SEDIS` entries (`AX-08`) and did not set `computed_phylogenetic_grade` (`INV-COMPUTED-GRADE-READONLY`).
  - [ ] Passed `taplo fmt --check && taplo check` and `cargo run -p foo-cli -- validate data`.
- [ ] **Code / Web changes**:
  - [ ] Passed Gate 1 (`cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings`) and Gate 2 (`cargo test --workspace`).
  - [ ] Passed Gate 3 (`git diff --exit-code schemas/ web/src/generated/`), Gate 4 (`reason`, `audit`, RDF exports), and Gate 5 (`wasm-pack`, `tsc --noEmit`, `vite build`) where applicable.
- [ ] **Dual-License Agreement**: Code contributions are licensed under `MIT OR Apache-2.0`; corpus, spec, and schema contributions are licensed under `CC-BY-4.0`.
