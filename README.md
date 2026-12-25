# 《起源之林》 Forest of Origins (`FOO-Spec`)

> **宇宙自然主義與認識論樂觀主義系統分類架構**  
> **Universal Naturalist & Epistemically Optimistic Taxonomy and Ontology Specification**

[![CI](https://github.com/forest-of-origins/forest-of-origins/actions/workflows/ci.yml/badge.svg)](https://github.com/forest-of-origins/forest-of-origins/actions/workflows/ci.yml)
[![Deploy Static Atlas](https://github.com/forest-of-origins/forest-of-origins/actions/workflows/pages.yml/badge.svg)](https://github.com/forest-of-origins/forest-of-origins/actions/workflows/pages.yml)
[![Release](https://github.com/forest-of-origins/forest-of-origins/actions/workflows/release.yml/badge.svg)](https://github.com/forest-of-origins/forest-of-origins/actions/workflows/release.yml)
[![Live Atlas](https://img.shields.io/badge/Live_Atlas-GitHub_Pages-e5b567?style=flat-square)](https://forest-of-origins.github.io/forest-of-origins/)
[![Code License](https://img.shields.io/badge/code-MIT%20OR%20Apache--2.0-7fd1b9?style=flat-square)](LICENSE-MIT)
[![Data License](https://img.shields.io/badge/data%20%26%20spec-CC--BY--4.0-d99b52?style=flat-square)](LICENSE-DATA-CC-BY-4.0)

---

## 簡介 / Overview

《起源之林》（`FOO-Spec`）是一套 **100% 純 Rust、Zero-Python、`unsafe_code = "forbid"`** 的單一真相來源（SSOT）分類學與本體論架構。所有 L0–L4 領域規則皆由 `foo-core` 在編譯期與反序列化邊界強制把關，並同步投影至四個互為校驗的推理與查詢引擎：WebAssembly 零後端靜態圖鑑、SQLite FTS5 + `axum` REST API、純 Rust `Oxigraph` RDF/SPARQL 1.1，以及 `Ascent` Datalog 網狀祖先推理與四引擎 `SHA-256` 稽核帳本。

**Forest of Origins (`FOO-Spec`)** is a **100% pure-Rust, Zero-Python, `unsafe_code = "forbid"`** Single Source of Truth (SSOT) taxonomy and ontology architecture. Compile-time and deserialization invariants in `foo-core` project deterministically into four cross-verified engines: a zero-backend WebAssembly static atlas, a SQLite FTS5 + `axum` REST API, an embedded pure-Rust `Oxigraph` RDF/SPARQL 1.1 store, and a compiled `Ascent` Datalog reticulate reasoning & 4-engine `SHA-256` audit engine.

- 線上靜態圖鑑 / Live Atlas: <https://forest-of-origins.github.io/forest-of-origins/>
- 正式規範白皮書 / Specification: [`docs/spec/FOO-Spec.md`](docs/spec/FOO-Spec.md)
- 公理邊界與設計提案 / RFCs: [`0001-open-boundaries.md`](docs/rfcs/0001-open-boundaries.md)、[`0002-phase3-datalog-and-audit.md`](docs/rfcs/0002-phase3-datalog-and-audit.md)

---

## 架構總覽 / Architecture Overview

```mermaid
flowchart LR
    DATA["data/*.toml (28 canonical files)"] --> CORE["foo-core (SSOT types, schemars, ts-rs)"]
    CORE --> GRAPH["foo-graph (petgraph DAG & 8 INV-*)"]
    CORE --> SCHEMA["schemas/ (JSON Schema, OpenAPI 3.1, OWL TBox)"]
    CORE --> TSGEN["web/src/generated/ (TypeScript bindings)"]
    GRAPH --> WASM["foo-wasm (browser Wasm engine)"]
    WASM --> WEB["web/ (Static Atlas on GitHub Pages)"]
    GRAPH --> DB["foo-db (SQLite FTS5, single-file DELETE journal)"]
    DB --> SERVER["foo-server (axum 0.8 + utoipa 6.0 API)"]
    GRAPH --> RDF["foo-rdf (Oxigraph OWL/SKOS/PROV + SPARQL 1.1)"]
    RDF --> SERVER
    GRAPH --> DL["foo-datalog (Ascent Datalog + 4-engine SHA-256 audit)"]
    RDF --> DL
    DL --> SERVER
    DB --> CLI["foo-cli (8 toolchain subcommands)"]
    RDF --> CLI
    DL --> CLI
```

---

## Workspace 結構 / Workspace Layout

| 路徑 / Path | 說明 / Description |
| :--- | :--- |
| [`crates/foo-core`](crates/foo-core) | L0–L4 領域型別、Newtype IDs、Tagged Enums、`NonEmpty<T>`、`JsonSchema` & `TS` derive |
| [`crates/foo-graph`](crates/foo-graph) | `petgraph` DAG 引擎、MRCA 計算、時代切片與 8 條 `INV-*` 圖論不變量 |
| [`crates/foo-wasm`](crates/foo-wasm) | `wasm-bindgen` 瀏覽器端查詢、骨幹追蹤、MRCA 與 TOML/JSON 草稿沙盒驗證器 |
| [`crates/foo-db`](crates/foo-db) | `sqlx 0.9` SQLite FTS5 唯讀投影層（`DELETE` journal 模式，無 WAL/SHM 附檔，支援容器 `--read-only` 掛載） |
| [`crates/foo-rdf`](crates/foo-rdf) | 純 Rust `oxigraph 0.5`（無 RocksDB/C++）OWL/RDFS/SKOS/PROV TBox/ABox 匯出、SPARQL 1.1 與 9 項本體不變量檢查 |
| [`crates/foo-datalog`](crates/foo-datalog) | 純 Rust `ascent 0.8` 網狀演化與依賴閉包推理、四引擎 `SHA-256` 稽核與 `JSONL` 雜湊鏈帳本 |
| [`crates/foo-server`](crates/foo-server) | `axum 0.8` + `utoipa 6.0` OpenAPI 3.1 唯讀 API 伺服器（整合 FTS5、DAG、SPARQL、Datalog 與 Audit） |
| [`crates/foo-cli`](crates/foo-cli) | `clap` CLI 工具鏈（`export-schema`、`validate`、`build-bundle`、`build-index`、`export-rdf`、`sparql`、`reason`、`audit`） |
| [`data/`](data) | GitOps TOML 單一真相來源語料（Wave 1 + Wave 2，共 **28 個檔案**） |
| [`schemas/`](schemas) | 自動生成的 [`foo-spec.schema.json`](schemas/foo-spec.schema.json)、[`openapi.json`](schemas/openapi.json)、[`foo-ontology.ttl`](schemas/foo-ontology.ttl)（**禁止手改**） |
| [`web/`](web) | TypeScript + Vite + Cytoscape.js 靜態圖鑑；`web/src/generated/` 由 `ts-rs` 自動生成（**禁止手改**） |
| [`docs/`](docs) | [`spec/FOO-Spec.md`](docs/spec/FOO-Spec.md) 與 [`rfcs/`](docs/rfcs)（RFC 0000–0002） |
| [`Dockerfile`](Dockerfile) | 多階段純 Rust 容器映像（`debian:bookworm-slim`、非 root `10001:10001`、預建 SQLite/Bundle/RDF/Audit 產物） |
| [`.github/workflows/`](.github/workflows) | [`ci.yml`](.github/workflows/ci.yml)（5 道品質閘門）、[`pages.yml`](.github/workflows/pages.yml)（GitHub Pages 部署）、[`release.yml`](.github/workflows/release.yml)（跨平台發布與 GHCR 映像） |

---

## 語料規模 / Corpus Scale (`Wave 1 + Wave 2`)

目前 `data/` 收錄橫跨東亞、歐洲、美索不達米亞、南亞、中美洲、非洲與大洋洲的 **28 個 TOML 檔案**：

| 層級 / Metric | 數量 / Count | 說明 / Notes |
| :--- | :---: | :--- |
| L0 物理基底 (`substrates`) | **9** | 涵蓋碳基、異常重子、量子／矽基運算、氣象／電漿場、模因與未知基底 |
| L0 位面環境 (`environments`) | **5** | 基底所處的空間與物理場環境 |
| L1 起源根 (`roots`) | **8** | 獨立起源與次生工程起源（如 `FOO-RT-000003` 自主 AGI） |
| L1 演化支 (`clades`) | **26** | 含菱形雜交支系 `FOO-CL-000012`、`FOO-CL-000026` |
| L1 演化邊 (`edges`) | **33** | 骨幹遺傳／雜交／模因分支與網狀水平轉移／工程邊 |
| L2 複合體 (`composites`) | **6** | 如三組件羽蛇嵌合體 `FOO-CP-000006`、拉瑪蘇 `FOO-CP-000005` |
| L2 致因媒介 (`agents`) | **2** | 觸發後體細胞狀態疊層之致因媒介 |
| L2 狀態疊層 (`conditions`) | **5** | 如吸血鬼狀態、那伽表型可塑性 `FOO-CD-000005` |
| L2 非生命附錄 (`appendices`) | **7** | 非生命現象、靜態自動體與獨立器物 |
| L3 生態位機能 (`guilds`) | **11** | 跨起源正交生態位標籤 |
| L4 文獻證據 (`evidence`) | **17** | 支援圖鑑雙向文獻引用反查 |
| L4 俗名條目 (`vernaculars`) | **14** | 含跨時代單／並／多系漂移（如龍、`Nāga / 那伽`、妖精、神明） |
| RDF 三元組 / SPARQL 檢查 | **2,752 / 9** | `Oxigraph` 零空白節點匯出，9 項本體不變量全數通過 |
| Datalog 推理摘要 | **2 / 5 / 7** | 2 個雜交演化支、5 條跨根影響關係、7 項跨層 L2 依賴 |

---

## 線上靜態圖鑑功能 / Live Static Atlas Features

造訪 <https://forest-of-origins.github.io/forest-of-origins/>（零後端，全部邏輯於瀏覽器 `foo-wasm` 離線執行）：

- **雙語介面 (`繁中 | EN`)**：頂欄即時切換 `zh-Hant` / `en`，自動同步 `<html lang>`、`localStorage`（`foo-atlas-locale`）與 `?lang=en` 永久連結。
- **俗名與時代切片器**：透過 `foo-wasm` 依歷史年份動態計算 `MONOPHYLETIC` / `PARAPHYLETIC` / `POLYPHYLETIC` / `NON_PHYLOGENETIC` 等級與 MRCA（例如 `Nāga / 那伽` 在 `500 BCE` 為單系、`2026 CE` 轉為多系）。
- **文獻證據反查 (`?ev=`)**：左側欄選擇器、檢索 `EVID` 標籤與節點認識論卡片皆可一鍵反查該文獻引用的所有 L1 節點、L1 邊、L2 實體與 L4 俗名映射。
- **Wasm 草稿驗證沙盒**：在瀏覽器內貼上 TOML / JSON 草稿即時驗證全部 8 條 `INV-*` 不變量並預覽合併後的森林圖譜。
- **檢索、MRCA 計算與匯出**：支援 `Ctrl+K` / `/` 全域搜尋、`Shift+點擊` 多選演化支計算自訂 MRCA、永久連結複製，以及 PNG / SVG 圖譜匯出。

---

## CLI 與 REST API 參考 / CLI & REST API Reference

### `foo-cli` 子命令

```bash
# 1. 匯出 JSON Schema 與驗證 GitOps TOML 語料
cargo run -p foo-cli -- export-schema --out schemas/foo-spec.schema.json
cargo run -p foo-cli -- validate data

# 2. 編譯 ResolvedBundle JSON 與唯讀單檔 SQLite FTS5 索引
cargo run -p foo-cli -- build-bundle --data data --out /tmp/bundle.json
cargo run -p foo-cli -- build-index --data data --out /tmp/foo-index.sqlite

# 3. 匯出 OWL/RDFS/SKOS/PROV 本體 (TBox) 與完整 RDF 圖 (turtle / ntriples / jsonld)
cargo run -p foo-cli -- export-rdf --tbox-only --format turtle --out schemas/foo-ontology.ttl
cargo run -p foo-cli -- export-rdf --data data --format turtle --out /tmp/foo-corpus.ttl
cargo run -p foo-cli -- export-rdf --data data --format ntriples --out /tmp/foo-corpus.nt
cargo run -p foo-cli -- export-rdf --data data --format jsonld --out /tmp/foo-corpus.jsonld

# 4. 執行唯讀 SPARQL 1.1 查詢（內嵌 Oxigraph）
cargo run -p foo-cli -- sparql --data data \
  --query "PREFIX foo: <https://forest-of-origins.github.io/ontology#> SELECT (COUNT(?c) AS ?n) WHERE { ?c a foo:CladeNode }" \
  --format json

# 5. 執行 Ascent Datalog 網狀祖先與依賴閉包推理（json / text）
cargo run -p foo-cli -- reason --data data --format text
cargo run -p foo-cli -- reason --data data --clade FOO-CL-000015 --format json

# 6. 執行四引擎 SHA-256 投影稽核並可選附加至 JSONL 雜湊鏈帳本
cargo run -p foo-cli -- audit --data data --out /tmp/foo-audit.json --ledger /tmp/foo-ledger.jsonl
```

### `foo-server` 啟動與端點

```bash
# 匯出 OpenAPI 3.1 規格
cargo run -p foo-server -- export-openapi --out schemas/openapi.json

# 啟動唯讀 REST API（預設監聽 127.0.0.1:8080）
cargo run -p foo-server -- serve --db /tmp/foo-index.sqlite --bind 127.0.0.1:8080
```

| 分類 / Category | 方法與路徑 / Endpoint | 說明 / Description |
| :--- | :--- | :--- |
| System | `GET /health` | 服務健康狀態與索引統計計數 |
| System | `GET /api/v1/openapi.json` | `utoipa` 編譯期生成的 OpenAPI 3.1 規格 |
| System | `GET /api/v1/docs` | 輕量互動式 API 文件頁面 |
| Corpus | `GET /api/v1/bundle` | 完整已解析的 `ResolvedBundle` JSON |
| Corpus | `GET /api/v1/evidence` | 所有 L4 文獻證據紀錄 |
| Vocabulary | `GET /api/v1/vocab/substrates` | L0 物理基底受控詞彙 |
| Vocabulary | `GET /api/v1/vocab/environments` | L0 位面環境受控詞彙 |
| Vocabulary | `GET /api/v1/vocab/guilds` | L3 生態位機能受控詞彙 |
| Entities | `GET /api/v1/entities` | 支援 `kind` / `root_id` / `substrate` / `environment` / `guild_id` / `epistemic_status` 篩選 |
| Entities | `GET /api/v1/entities/{id}` | 單一實體完整資料、標籤、進出邊與反向俗名映射 |
| Search | `GET /api/v1/search?q=...` | SQLite FTS5 + CJK / ID 後備檢索 |
| Vernaculars | `GET /api/v1/vernaculars` | 所有 L4 俗名條目與已計算系統等級 |
| Vernaculars | `GET /api/v1/vernaculars/{id}/resolve?year=...` | 指定歷史年份之動態時代切片與等級重算 |
| Graph | `GET /api/v1/graph/ancestors/{clade_id}` | `petgraph` 骨幹祖先鏈追蹤 |
| Graph | `POST /api/v1/graph/mrca` | 計算任意演化支集合之 MRCA 與系統等級 |
| Semantic Web | `GET /api/v1/rdf?format=turtle\|ntriples\|jsonld&tbox_only=false` | 匯出 TBox 或完整 RDF 知識圖譜 |
| Semantic Web | `GET\|POST /api/v1/sparql` | 對內嵌 `Oxigraph` 執行唯讀 SPARQL 1.1 查詢 |
| Reasoning & Audit | `GET /api/v1/datalog/reticulate` | 雜交支系與跨起源網狀影響彙總 |
| Reasoning & Audit | `GET /api/v1/datalog/ancestry/{clade_id}` | 指定演化支之網狀路徑權重與正規化根貢獻度 |
| Reasoning & Audit | `GET /api/v1/datalog/dependencies` | L2 複合體／狀態之跨根依賴閉包分析 |
| Reasoning & Audit | `GET /api/v1/audit/projections` | 四引擎 `SHA-256` 投影稽核報告與創世事件雜湊 |

---

## 容器化與版本發布 / Docker & Release Automation

### 多階段純 Rust Docker 映像

[`Dockerfile`](Dockerfile) 於建置階段編譯 `foo-cli` 與 `foo-server` 並預先產出 `bundle.json`、單檔 `foo-index.sqlite`、`foo-corpus.{ttl,nt,jsonld}` 與 `foo-audit.json`；執行階段以非 root 使用者（`10001:10001`）在唯讀根檔案系統下直接運作。

```bash
# 建置映像
docker build -t forest-of-origins:local .

# 以唯讀容器啟動 API 伺服器（內建 /health 健康檢查）
docker run --rm --read-only -p 8080:8080 forest-of-origins:local

# 直接覆寫 CMD 執行內建 foo-cli 工具
docker run --rm --read-only forest-of-origins:local foo-cli reason --data /app/data --format text
docker run --rm --read-only forest-of-origins:local foo-cli audit --data /app/data
```

### 自動化發布流程（Tag Release）

推送 `v*` 語意化版本標籤後，[`.github/workflows/release.yml`](.github/workflows/release.yml) 會自動執行四個工作：

```bash
git tag v0.1.0
git push origin v0.1.0
```

- **跨平台二進位檔**：`x86_64-unknown-linux-gnu`、`aarch64-unknown-linux-gnu`、`x86_64-pc-windows-msvc`（內含 `foo-cli` 與 `foo-server`；macOS 使用者可透過 Docker 映像或 `cargo build --release` 本機建置）。
- **語料與規格產物**：`bundle.json`、`foo-index.sqlite`、`foo-corpus.{ttl,nt,jsonld}`、`foo-ontology.ttl`、`foo-spec.schema.json`、`openapi.json`、`foo-datalog.json`、`foo-audit.json` 與打包檔 `foo-corpus-<tag>.tar.gz`。
- **校驗與說明**：確定性排序的 `SHA256SUMS.txt`（發布前自動通過 `sha256sum -c`）與由 `foo-audit.json` 生成的稽核摘要。
- **容器映像**：自動推送 `ghcr.io/forest-of-origins/forest-of-origins:<tag>` 與 `latest`（支援透過 `workflow_dispatch` 進行無發布乾跑打包測試）。

---

## 本機開發與 5 道 CI 品質閘門 / Local Verification

```bash
# Gate 1: 格式與 Clippy 嚴格檢查
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# Gate 2: 全 Workspace 單元與文件測試
cargo test --workspace

# Gate 3: SSOT 零漂移檢查（JSON Schema / OpenAPI / OWL TBox / TypeScript）
cargo run -p foo-cli -- export-schema --out schemas/foo-spec.schema.json
cargo run -p foo-server -- export-openapi --out schemas/openapi.json
cargo run -p foo-cli -- export-rdf --tbox-only --format turtle --out schemas/foo-ontology.ttl
cargo test -p foo-core
git diff --exit-code schemas/ web/src/generated/

# Gate 4: TOML 格式、DAG 驗證、Bundle / SQLite / RDF / Datalog / Audit 全鏈檢查
taplo fmt --check && taplo check
cargo run -p foo-cli -- validate data
cargo run -p foo-cli -- build-bundle --data data --out /tmp/bundle.json
cargo run -p foo-cli -- build-index --data data --out /tmp/foo-index.sqlite
cargo run -p foo-cli -- export-rdf --data data --format turtle --out /tmp/foo-corpus.ttl
cargo run -p foo-cli -- export-rdf --data data --format ntriples --out /tmp/foo-corpus.nt
cargo run -p foo-cli -- export-rdf --data data --format jsonld --out /tmp/foo-corpus.jsonld
cargo run -p foo-cli -- reason --data data --format text
cargo run -p foo-cli -- audit --data data --out /tmp/foo-audit.json

# Gate 5: WebAssembly 編譯與靜態圖鑑建置
wasm-pack build --target web --out-dir ../../web/pkg crates/foo-wasm
pnpm --dir web install --frozen-lockfile
pnpm --dir web typecheck
pnpm --dir web build
```

---

## 社群協作與治理 / Contributing & Governance

- **貢獻指南與語料 ID 註冊表**：[`CONTRIBUTING.md`](CONTRIBUTING.md)（含免安裝 Wasm 沙盒試作、最小 TOML 範本與 5 道閘門驗證流程）
- **版本更新紀錄**：[`CHANGELOG.md`](CHANGELOG.md)
- **資安政策與私密通報**：[`SECURITY.md`](SECURITY.md)
- **提案與回報範本**：[Observation Triage](https://github.com/forest-of-origins/forest-of-origins/issues/new?template=observation-triage.yml) · [RFC Proposal](https://github.com/forest-of-origins/forest-of-origins/issues/new?template=rfc-proposal.yml) · [Bug Report](https://github.com/forest-of-origins/forest-of-origins/issues/new?template=bug-report.yml)

---

## 雙軌授權 / Dual Licensing

| 範圍 / Scope | 授權 / License | 授權檔 / File |
| :--- | :--- | :--- |
| 程式碼 / Code (`crates/`, `web/`, `Dockerfile`, CI) | `MIT OR Apache-2.0` | [`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE) |
| 規範、資料集與 Schema / Spec, Corpus & Schemas (`docs/`, `data/`, `schemas/`) | `CC-BY-4.0` | [`LICENSE-DATA-CC-BY-4.0`](LICENSE-DATA-CC-BY-4.0) |
