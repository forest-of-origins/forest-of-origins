# 貢獻指南 / Contributing Guide

感謝你參與《起源之林》Forest of Origins (`FOO-Spec`)！本專案採用 **100% 純 Rust、Zero-Python、`unsafe_code = "forbid"`** 單一真相來源（SSOT）工程架構，歡迎以語料、程式碼或規格提案（RFC）三種方式貢獻。

Thank you for contributing to **Forest of Origins (`FOO-Spec`)**! This repository enforces a **100% pure-Rust, Zero-Python, `unsafe_code = "forbid"`** Single Source of Truth (SSOT) architecture. Contributions fall into three tracks: corpus entries, code, and specification RFCs.

---

## 零安裝快速試作 / Zero-Install Sandbox Prototyping

在提交語料 Issue 或 Pull Request 之前，可直接開啟線上靜態圖鑑的 **Wasm 草稿驗證沙盒（Sandbox）**：

- 網址 / URL: <https://forest-of-origins.github.io/forest-of-origins/>
- 點擊頂欄 **`沙盒驗證` / `Sandbox`**，貼上你的 TOML 或 JSON 草案，瀏覽器會直接執行 Rust `foo-core` + `foo-graph` 驗證全部 8 條 `INV-*` 不變量並即時預覽合併後的圖譜。
- 沙盒測試 ID 請統一使用 **`900000` 以上**（例如 `FOO-CL-900001`、`FOO-VN-900001`），避免與正式語料衝突。

---

## 三大貢獻軌道 / Contribution Tracks

| 軌道 / Track | 範圍 / Scope | 授權 / License | 建議起點 / Starting Point |
| :--- | :--- | :--- | :--- |
| **1. 語料與證據 / Corpus** | `data/**/*.toml` | `CC-BY-4.0` | 提交 [Observation Triage Issue](https://github.com/forest-of-origins/forest-of-origins/issues/new?template=observation-triage.yml) 或直接新增 TOML PR |
| **2. 程式碼 / Code** | `crates/`, `web/`, `Dockerfile`, `.github/` | `MIT OR Apache-2.0` | 先開 [Bug Report](https://github.com/forest-of-origins/forest-of-origins/issues/new?template=bug-report.yml) 或討論設計，再提交符合 5 道 CI 閘門之 PR |
| **3. 規格與公理 / Spec & RFC** | `docs/spec/`, `docs/rfcs/` | `CC-BY-4.0` | 提交 [RFC Proposal Issue](https://github.com/forest-of-origins/forest-of-origins/issues/new?template=rfc-proposal.yml) 並依 [`docs/rfcs/0000-template.md`](docs/rfcs/0000-template.md) 撰寫草案 |

---

## 語料 ID 註冊表 / Entity ID Registry (`v0.1.0` — 28 TOML files)

新增正式語料前，請確認使用下表尚未佔用的連號 ID（沙盒預覽保留 `900000+`）：

| 前綴 / Prefix | 層級與型別 / Layer & Type | 目前最大 ID / Latest | 下一個可用 ID / Next |
| :--- | :--- | :--- | :--- |
| `FOO-RT-*` | L1 `OriginRoot`（起源根） | `FOO-RT-000008` | `FOO-RT-000009` |
| `FOO-CL-*` | L1 `CladeNode`（演化支） | `FOO-CL-000026` | `FOO-CL-000027` |
| `FOO-ED-*` | L1 `PhylogeneticEdge`（演化邊） | `FOO-ED-000033` | `FOO-ED-000034` |
| `FOO-CP-*` | L2 `CompositeEntity`（複合體） | `FOO-CP-000006` | `FOO-CP-000007` |
| `FOO-AG-*` | L2 `CausalAgent`（致因媒介） | `FOO-AG-000002` | `FOO-AG-000003` |
| `FOO-CD-*` | L2 `ConditionOverlay`（狀態疊層） | `FOO-CD-000005` | `FOO-CD-000006` |
| `FOO-AP-*` | L2 `AppendixRecord`（非生命附錄） | `FOO-AP-000007` | `FOO-AP-000008` |
| `FOO-GD-*` | L3 `EcologicalGuild`（生態位機能） | `FOO-GD-000011` | `FOO-GD-000012` |
| `FOO-EV-*` | L4 `EvidenceRecord`（文獻證據） | `FOO-EV-000017` | `FOO-EV-000018` |
| `FOO-VN-*` | L4 `RawVernacularInput`（俗名條目） | `FOO-VN-000014` | `FOO-VN-000015` |

---

## 最小合法 TOML 範例 / Minimal Valid TOML Example

```toml
schema_version = "0.1.0"

[[clades]]
id = "FOO-CL-900001"
root_id = "FOO-RT-000001"
name = "Example Clade (hyp.)"
name_zh = "範例假說支系"
substrate = "SUB:BAR.CARBON"
environment = "ENV:STD_BARYON_3D"
summary = "Concise naturalist description anchored to an existing OriginRoot."

[clades.life_criteria]
boundary_maintenance = true
metabolism_or_info_flux = true
adaptive_response = true
descent_with_modification = true

[clades.epistemic]
status = "HYPOTHETICAL"
confidence = 0.25
falsifiable_predictions = [
  "State at least one testable, falsifiable observation required by AX-08.",
]
evidence_ids = []

[[vernaculars]]
id = "FOO-VN-900001"
term = "Example Term / 範例俗名"
language_or_culture = "Example Tradition"

[[vernaculars.mappings]]
confidence = 0.5
notes = "Single-clade mapping computed automatically as MONOPHYLETIC."
evidence_ids = []

[vernaculars.mappings.target]
target_type = "Clade"
target_id = "FOO-CL-900001"

[vernaculars.mappings.era_span]
start_year = 1200
label = "13c-present"
```

### 語料撰寫注意事項 / Corpus Guardrails

- **禁止手寫 `computed_phylogenetic_grade`**：該欄位屬於衍生唯讀結果，由 `foo-graph` 依 DAG 自動計算（`INV-COMPUTED-GRADE-READONLY`）。
- **必填可證偽預測（`AX-08`）**：`HYPOTHETICAL` 與 `INCERTAE_SEDIS` 條目皆須提供至少一項非空的 `falsifiable_predictions`。
- **勿隨意改動既有測試錨點邊**：`foo-datalog` 與 `foo-rdf` 的精確回歸測試錨定於 `FOO-CL-000012` 與 `FOO-CL-000015` 既有的拓撲邊；新增跨文化語料時請勿修改它們的連入邊或權重。
- **使用 `taplo` 排版**：提交前請執行 `taplo fmt` 與 `taplo check`（自動對應 `schemas/foo-spec.schema.json`）。

---

## SSOT 零漂移與純 Rust 規範 / SSOT & Pure-Rust Rules

1. **禁止手改生成檔**：`schemas/`（`foo-spec.schema.json`、`openapi.json`、`foo-ontology.ttl`）與 `web/src/generated/` 一律由工具鏈自動匯出。若修改了 `foo-core` 型別、`foo-server` 路由或 `foo-rdf` TBox，請重新執行 Gate 3 指令並一併提交差異：
   ```bash
   cargo run -p foo-cli -- export-schema --out schemas/foo-spec.schema.json
   cargo run -p foo-server -- export-openapi --out schemas/openapi.json
   cargo run -p foo-cli -- export-rdf --tbox-only --format turtle --out schemas/foo-ontology.ttl
   cargo test -p foo-core
   ```
2. **禁止 `unsafe` 與 Python**：所有 crate 強制繼承 `unsafe_code = "forbid"`，並通過 `clippy::pedantic -D warnings`。建置、驗證與發布腳本皆須保持 **Zero-Python**。
3. **前端風格一致性**：`web/` 採用 Vanilla CSS（Botanical Crest 色彩規範：`#0E1F1A` / `#132721` / `#E5B567` / `#E8EFE9`）與雙語字典（[`web/src/ui/i18n.ts`](web/src/ui/i18n.ts)）。

---

## PR 前本機 5 道 CI 品質閘門 / Pre-PR 5-Gate Verification

```bash
# Gate 1: 格式與 Clippy 嚴格檢查
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# Gate 2: 全 Workspace 單元與文件測試
cargo test --workspace

# Gate 3: SSOT 零漂移檢查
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

## Commit、PR 與雙軌授權 / Commits, PRs & Licensing

- **Commit 格式**：採用 Conventional Commits（`feat:`、`fix:`、`data:`、`docs:`、`ci:`、`refactor:`）。
- **分支策略**：`main` 受分支保護規則約束，僅允許 **Squash Merge** 並保持線性歷史（Linear History），所有 PR 須通過 5 道遠端 CI 閘門。
- **雙軌授權同意**：提交 Pull Request 即表示你同意將所貢獻的程式碼（`crates/`、`web/`、`Dockerfile`、`.github/`）以 **`MIT OR Apache-2.0`** 授權，並將所貢獻的規格、文獻資料與語料（`docs/`、`data/`、`schemas/`）以 **`CC-BY-4.0`** 授權。
