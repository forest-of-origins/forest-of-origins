# 《起源之林》 Forest of Origins (`FOO-Spec`)

> **宇宙自然主義與認識論樂觀主義系統分類架構**  
> **Universal Naturalist & Epistemically Optimistic Taxonomy and Ontology Specification**

[![CI](https://github.com/forest-of-origins/forest-of-origins/actions/workflows/ci.yml/badge.svg)](https://github.com/forest-of-origins/forest-of-origins/actions/workflows/ci.yml)

---

## 簡介 / Overview

《起源之林》（`FOO-Spec`）採用 **Rust-first Zero-Python** 單一真相來源（SSOT）工程架構：由 `foo-core` 強型別系統在編譯期與反序列化邊界強制執行系統公理，透過 `schemars` 自動匯出 JSON Schema、透過 `ts-rs` 自動匯出 TypeScript 型別，並由 `foo-graph`（`petgraph`）驗證 DAG 不變量，最終以 `foo-wasm` 驅動零後端靜態圖鑑。

**Forest of Origins (`FOO-Spec`)** is a **Rust-first, Zero-Python** Single Source of Truth (SSOT) taxonomy and ontology specification. Domain types in `foo-core` enforce invariants at compile time and deserialization boundaries, derive JSON Schema via `schemars` and TypeScript bindings via `ts-rs`, validate phylogenetic DAG invariants via `foo-graph` (`petgraph`), and compile to WebAssembly (`foo-wasm`) for a zero-backend static atlas.

完整白皮書 / Full specification: [`docs/spec/FOO-Spec.md`](docs/spec/FOO-Spec.md)

---

## Workspace 結構 / Workspace Layout

| 路徑 / Path | 說明 / Description |
| :--- | :--- |
| `crates/foo-core` | L0–L4 領域型別、Newtype IDs、Tagged Enums、`NonEmpty<T>`、`JsonSchema` & `TS` derive |
| `crates/foo-graph` | `petgraph` DAG 引擎與圖論不變量驗證（`INV-DAG-ACYCLIC` 等） |
| `crates/foo-cli` | `clap` CLI：`export-schema`、`validate`、`build-bundle` |
| `crates/foo-wasm` | `wasm-bindgen` 瀏覽器端驗證與查詢模組 |
| `schemas/` | 自動生成的 JSON Schema（`foo-spec.schema.json`，**禁止手改**） |
| `data/` | GitOps TOML 單一真相來源資料集（`l0/`、`roots/`、`clades/`、`edges/` 等） |
| `web/` | 極薄 TypeScript + Vite 前端骨架，使用 `web/src/generated/`（**禁止手改**） |
| `docs/spec/` | 正式版 `FOO-Spec` 規範白皮書 |
| `docs/rfcs/` | 公理與設計邊界提案（RFC） |

---

## 快速開始 / Quick Start

```bash
# 1. Rust 格式檢查、Lint 與單元測試（含 ts-rs 型別匯出）
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# 2. 重新產生 JSON Schema 並驗證 GitOps TOML 資料集
cargo run -p foo-cli -- export-schema --out schemas/foo-spec.schema.json
taplo fmt --check
taplo check
cargo run -p foo-cli -- validate data

# 3. 編譯靜態資料包 bundle.json
cargo run -p foo-cli -- build-bundle --data data --out dist/bundle.json

# 4. 編譯 WebAssembly 模組與前端骨架
wasm-pack build --target web crates/foo-wasm
pnpm --dir web install --frozen-lockfile
pnpm --dir web typecheck
pnpm --dir web build
```

---

## 雙軌授權 / Dual Licensing

| 範圍 / Scope | 授權 / License | 授權檔 / File |
| :--- | :--- | :--- |
| 程式碼 / Code (`crates/`, `web/`, CI) | `MIT OR Apache-2.0` | [`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE) |
| 規範、資料集與 Schema / Spec, Corpus & Schemas (`docs/`, `data/`, `schemas/`) | `CC-BY-4.0` | [`LICENSE-DATA-CC-BY-4.0`](LICENSE-DATA-CC-BY-4.0) |
