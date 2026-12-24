# 《起源之林》宇宙自然主義系統分類架構白皮書

**Forest of Origins Taxonomy & Ontology Specification (`FOO-Spec`)**

> **核心命題**：本規範以**宇宙自然主義（Universal Naturalism）**與**認識論樂觀主義（Epistemic Optimism）**為前提——世界不存在絕對不可知的形上學特例。凡前科學時代稱作「魔法」「精靈」「妖怪」「神格」或「不可名狀」的對象，皆視作**運作於尚未統一描述之物理規律或觀測頻寬之外的自然系統**。
>
> **工程架構說明**：本規範採用 **Rust-first Zero-Python** 單一真相來源（Single Source of Truth）工程架構，由 Rust 強型別系統（Newtype IDs、Tagged Enums、`NonEmpty<T>`）將核心不變量前移至**編譯期與反序列化邊界**，並透過 `schemars` / `ts-rs` 自動派生 JSON Schema 與 TypeScript 型別。

## 1. 不可變系統公理（System Axioms）

以下 8 條公理直接對應後續 Rust 型別約束、資料庫 DDL 與 `foo-graph` CI 驗證規則（`INV-*`）：

| 編號 | 公理名稱 | 工程化鐵律（RFC 2119 語氣） | 
| ----- | ----- | ----- | 
| `AX-01` | **通用骨架與優先內容** | 架構**必須（MUST）**預留跨星球、他位面與合成智慧槽位；首期內容層以**全球神話與民俗（`1B`）**作為「前科學觀察紀錄」重新解碼，外星生命與 AGI 作為當代參照錨點。 | 
| `AX-02` | **起源與基底正交** | 系統**不得（MUST NOT）**將「物質 vs. 魔法」設為頂層分類，也**不得**把物理介質當作親緣依據。必須將**獨立起源根（`OriginRoot`）**與**物理基底（`Substrate`）**拆分為兩個獨立正交維度。 | 
| `AX-03` | **網狀資訊演化** | 演化紀錄**必須**支援有向無環網路（DAG）而非強制純二分樹，允許垂直遺傳、水平基因／資訊轉移（HGT）、外源工程改寫與模因／權重迭代演化。 | 
| `AX-04` | **統一譜系概念（USC）** | 最小演化單元以「獨立演化的譜系」定義，**不得**強制依賴有性生殖隔離。跨起源融合**必須**建檔為複合體（`CompositeEntity`）。 | 
| `AX-05` | **轉化態與死後態剝離** | 亡靈、吸血、狼化、附身等轉化現象**不得**在支序圖中建立獨立物種節點；**必須**拆分保留「原宿主譜系」與「外源媒介／狀態疊層」。原生自生場域靈則獨立建樹。 | 
| `AX-06` | **自主與工具分流** | 無機或人工系統（如 AGI、元素體、魔像）是否進入起源樹，取決於**自穩態維持與持續演化／分叉潛力**，而非是否人造。靜態造物與無自主性的殘響一律歸入附錄。 | 
| `AX-07` | **無階層支序與雙軌索引** | 核心層**必須**採 *PhyloCode* 風格的無階層嵌套演化支（不硬綁「界門綱目科屬」）；外層**必須**掛接獨立的「生態群標籤」與「全球俗名映射表」。 | 
| `AX-08` | **取消神學特例** | 「神明」「外神」「不可名狀」**一律視為多系俗名或高能／高維／觀測落差對象**。超出當下觀測能力的對象標記為 `INCERTAE_SEDIS`，並**必須**保留至少一項可證偽預測（`falsifiable_predictions`）待後續補完。 | 

## 2. 五層正交架構（Five-Layer Orthogonal Architecture）

本架構捨棄傳統關聯式單一 `parent_id` 樹狀結構，改採**五層解耦圖層**：

```
+-------------------------------------------------------------------------+
| L4  俗名映射、神話文獻與認識論帳本 (VernacularTerm / Evidence / Status)   |
|     - 跨文化俗名 → 多對多映射至 L1/L2 目標，並附帶歷史版本與自動計算單/多系|
+------------------------------------+------------------------------------+
                                     | maps_to (with confidence & era)
+------------------------------------v------------------------------------+
| L3  生態位與機能標籤層 (EcologicalGuild)                                 |
|     - 橫跨所有樹的非親緣標籤（如 [家宅共棲]、[資訊寄生]、[氣象耦合]）      |
+------------------------------------+------------------------------------+
                                     | exhibits_guild
+------------------------------------v------------------------------------+
| L2  狀態、複合體與非生命附錄層                                            |
|     - CompositeEntity (共生體 / 嵌合體 / 載體棲宿)                        |
|     - ConditionOverlay + CausalAgent (感染 / 詛咒 / 死後載體遷移態)       |
|     - AppendixRecord (靜態魔像 / 凍結模型 / 非自主場域殘響 / 純物理現象)   |
+------------------------------------+------------------------------------+
                                     | references / hosts / derives_from
+------------------------------------v------------------------------------+
| L1  起源之林層 (OriginRoot + PhyloCode Clade DAG / Network)              |
|     - 多棵互不強制合併的支序網路 (ROOT-Terra, ROOT-Exo-*, ROOT-Plane-*)  |
|     - 以 PhylogeneticEdge 記錄垂直傳承、HGT、雜交與二次工程起源            |
+------------------------------------+------------------------------------+
                                     | composed_of (標籤，非祖先)
+------------------------------------v------------------------------------+
| L0  物理基底與環境參數層 (Substrate Registry & PlaneEnvironment)          |
|     - 基底介質 (重子化學 / 計算資訊 / 高能場 / 非重子高維拓撲 / 模因網絡)   |
|     - 位面定義 (物理常數、維度拓撲、耦合波段——視同環境棲位而非分類階元)     |
+-------------------------------------------------------------------------+

```

* **位面（`PlaneEnvironment`）是環境，不是分類節點**：類似「深海熱泉」或「火星表面」，跨位面移動不會更改在 L1 的親緣位置。

* **基底（`Substrate`）是介質屬性，不是祖先**：兩組同樣使用矽基計算介質且彼此獨立開發的 AGI，若無程式碼或權重繼承關係，各自應屬於不同的 `OriginRoot`。

## 3. 生命門檻與分流決策演算法（Deterministic Pipeline）

所有新觀測對象**必須**先通過 **4 軸生命操作特徵向量（`LifeCriteriaVector`）**：

1. `boundary_maintenance`：主動維持遠離熱力學平衡的結構或資訊邊界。

2. `metabolism_or_info_flux`：持續攝取能量或資訊流以抵抗耗散。

3. `adaptive_response`：依環境輸入改變內部狀態或行為策略。

4. `descent_with_modification`：具「帶變異之傳承」（繁殖、分叉、權重迭代更新或模因複製）。

### 六步分流邏輯

1. **純物理現象擬人化**（如太陽、雷暴本身，無自主邊界或回饋）→ `AppendixRecord (ABIOTIC_PHENOMENON)`。

2. **原物種死亡或受外源作用後的狀態變化**：

   * 僅反覆播放固定場域訊息、無適應回饋（如典型地縛靈殘影）→ `AppendixRecord (FIELD_ECHO)`。

   * 保留記憶／人格回饋，但載體遷移至場域或人工硬體（鬼魂／意識上傳）→ `ConditionOverlay (POST_SOMATIC_MORPH)`。

   * 寄生、病毒、場域感染、月相變異等 → 雙軌拆分 `ConditionOverlay (AGENT_INDUCED_STATE)` ＋ 獨立 `CausalAgent`。

3. **多起源組成**（共生體、嵌合體、靈體或資訊體入駐無機殼）→ `CompositeEntity (SYMBIONT_HOLOBIONT / CHIMERA / EMBODIED_VESSEL)`。

4. **生命操作向量門檻檢查**：

   * 若存在 `unknown_axes`（觀測不足、不可名狀）→ `CladeNode (INCERTAE_SEDIS)` 暫置槽位。

   * 未同時滿足前三軸 → `AppendixRecord (STATIC_ARTIFACT_OR_AUTOMATON)`（靜態魔像、凍結權重模型）。

   * 滿足前三軸但缺乏 `descent_with_modification` → `AppendixRecord (AUTONOMOUS_SINGLETON_ARTIFACT)`。

5. **進入正式起源之林（L1）**：

   * 與既有演化支共享祖先 → 掛載至既有 `OriginRoot`。

   * 具明確創造者（`creator_ref`）→ `OriginRoot (SECONDARY_ENGINEERED_ORIGIN)`（如具備自穩態與分叉演化潛力的 AGI）。

   * 全新獨立發生 → `OriginRoot (PRIMARY_ABIOGENESIS / MEMETIC_EMERGENCE / UNKNOWN_EXTERNAL)`。

## 4. L0 受控詞彙表：物理基底與環境參數

### 4.1 物理基底註冊表（`SubstrateCode`）

| 代碼 | 中文名稱 | 物理介質與結構特徵 | 典型對應案例 | 
| ----- | ----- | ----- | ----- | 
| `SUB:BAR.CARBON` | 重子碳基化學 | 碳鏈高分子＋水溶劑（地球型標準生命） | 人類、動植物、碳基異星種 | 
| `SUB:BAR.EXOTIC` | 重子非碳基化學 | 矽基、硼基或非水溶劑（如液態甲烷／氨） | 假說外星化學生命、部分重岩態生物 | 
| `SUB:CMP.SILICON` | 合成計算基底（矽基） | 半導體邏輯閘、分散式電子記憶與神經權重 | 自主 AGI、自我複製數位有機體 | 
| `SUB:CMP.QUANTUM` | 合成計算基底（量子／光學） | 相干態／光子運算拓撲作為主要資訊承載體 | 未來型人工智慧、高文明資訊體 | 
| `SUB:FLD.PLASMA` | 高能場／電漿耗散 | 電漿體、強磁通管或重力梯度維持的穩態結構 | 球狀閃電類生命、恆星場「元素體」 | 
| `SUB:FLD.METEO` | 大氣／地球物理耦合場 | 依托行星大氣流場、電磁層的廣域耗散結構 | 東亞氣象耦合龍種自然主義假說 | 
| `SUB:NBY.HDP` | 非重子／高維拓撲 | 運作於暗物質扇區或額外空間維度的穩定場結 | 他位面自生精靈、高維觀測異常體 | 
| `SUB:MEM.EMERGENT` | 分散式模因／集體湧現 | 寄生或湧現於宿主神經網絡與文化交互記憶之上 | 觀念凝聚型靈體、家宅原型資訊體 | 
| `SUB:UNKNOWN` | 基底未解析 | 觀測工具頻寬不足，暫無法確認承載介質 | 洛夫克拉夫特式未知觀察條目 | 

### 4.2 位面／物理環境參數（`PlaneEnvironment`）

* `ENV:STD_BARYON_3D`（常規三維重子宇宙，地球所在環境）

* `ENV:SUBSPACE_COMPACT`（緊緻／影層區域——可重譯歐洲民俗中的「妖精丘／他界」）

* `ENV:HIGH_ENERGY_STELLAR`（高能電漿／強輻射環境）

* `ENV:DIGITAL_NETWORK`（人工通訊與算力拓撲層）

* `ENV:HIGHER_DIM_MANIFOLD`（高於常規三維度自由度的猜想流形）

## 5. 技術選型與 Zero-Python Cargo Workspace 架構

### 5.1 為什麼採用 Rust-first SSOT 而非 LinkML？

* **LinkML** 核心工具鏈以 Python 撰寫，且缺乏一流的原生 Rust（含 `serde`／Newtype／Sum Type）產生目標；同時仍無法表達 `FOO-Spec` 最核心的圖論不變量（DAG 驗環、MRCA 判定）。

* **Rust-first SSOT** 將 `foo-core` crate 作為唯一真相來源：編譯期直接擋下大量非法狀態，透過 `schemars` 匯出 JSON Schema（供編輯器自動補完與外部驗證）、透過 `ts-rs` 匯出 TypeScript 型別給極薄的視覺化前端，並保留未來自行匯出標準 **RDF／Turtle／JSON-LD** 對接學術本體論（`Oxigraph`）的能力。

### 5.2 Cargo Workspace 目錄藍圖

```
forest-of-origins/
├── Cargo.toml                  # Workspace root
├── crates/
│   ├── foo-core/               # L0–L4 領域型別、Newtype IDs、Enum 約束、derive JsonSchema & TS
│   ├── foo-graph/              # petgraph DAG 引擎、INV-* 圖論驗證、MRCA / grade / relationship 演算法
│   ├── foo-cli/                # clap CLI：驗證 GitOps 資料、輸出 JSON Schema / TS / RDF、建立查詢索引
│   ├── foo-db/                 # (階段二) 唯讀索引投影層（SQLite / PostgreSQL via sqlx；可選 CozoDB / Oxigraph）
│   ├── foo-server/             # (選配) axum + utoipa (自動生成 OpenAPI)
│   └── foo-wasm/               # wasm-bindgen：將 foo-core + foo-graph 編譯進瀏覽器直接運算
├── schemas/                    # 由 foo-cli 自動生成，禁止手改
│   └── foo-spec.schema.json
├── data/                       # 單一真相來源（建議 TOML，避免 YAML 弱型別隱性轉型雷點；或 serde_yaml_ng）
│   ├── roots/
│   ├── clades/
│   ├── edges/
│   ├── composites/
│   ├── conditions/
│   ├── appendices/
│   └── vernaculars/
└── web/                        # 極薄 TS 視覺化前端（Cytoscape.js / D3.js + foo-wasm + ts-rs 型別）

```

## 6. 核心領域模型（`foo-core` Rust 參考實作）

透過 **Newtype IDs**、**Tagged Enums** 與 **`NonEmpty<T>`**，將多數不變量前移至編譯期與反序列化邊界：

```rust
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

// 1. Newtype 強型別 ID：徹底隔離各層參照，消滅字串前綴混用錯誤
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, JsonSchema, TS)]
#[serde(transparent)]
pub struct RootId(pub String); // 格式約束：^FOO-RT-\d{6}$

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, JsonSchema, TS)]
#[serde(transparent)]
pub struct CladeId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, JsonSchema, TS)]
#[serde(transparent)]
pub struct AgentId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, JsonSchema, TS)]
#[serde(transparent)]
pub struct AppendixId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, JsonSchema, TS)]
#[serde(transparent)]
pub struct EvidenceId(pub String);

// 2. 編譯期強制非空集合
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
#[serde(try_from = "Vec<T>", into = "Vec<T>")]
pub struct NonEmpty<T>(Vec<T>);

impl<T> TryFrom<Vec<T>> for NonEmpty<T> {
    type Error = &'static str;
    fn try_from(value: Vec<T>) -> Result<Self, Self::Error> {
        if value.is_empty() {
            Err("集合至少須包含 1 個元素")
        } else {
            Ok(Self(value))
        }
    }
}

impl<T> From<NonEmpty<T>> for Vec<T> {
    fn from(value: NonEmpty<T>) -> Self {
        value.0
    }
}

// 3. 認識論狀態：INV-EPISTEMIC-PREDICTION 直接由型別強制
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "status", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EpistemicProfile {
    Resolved {
        confidence: f64,
        evidence_ids: Vec<EvidenceId>,
    },
    PartiallyMapped {
        confidence: f64,
        evidence_ids: Vec<EvidenceId>,
    },
    Hypothetical {
        confidence: f64,
        falsifiable_predictions: NonEmpty<String>,
        evidence_ids: Vec<EvidenceId>,
    },
    IncertaeSedis {
        confidence: f64,
        sensory_bandwidth_gap: String,
        falsifiable_predictions: NonEmpty<String>,
        evidence_ids: Vec<EvidenceId>,
    },
    SynonymDeprecated {
        reason: String,
    },
}

// 4. 起源類別：INV-ENGINEERED-CROSSREF 編譯期強制 creator_ref
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "origin_class", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum OriginClass {
    PrimaryAbiogenesis,
    SecondaryEngineeredOrigin { creator_ref: EntityRef },
    MemeticEmergence,
    UnknownExternal,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "entity_type", content = "entity_id")]
pub enum EntityRef {
    CladeNode(CladeId),
    CompositeEntity(String),
}

// 5. 轉化狀態疊層：INV-POST-SOMATIC-HOST 編譯期強制
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "condition_type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ConditionKind {
    AgentInducedState {
        causal_agent_id: AgentId,
        eligible_host_clade_ids: NonEmpty<CladeId>,
    },
    PostSomaticMorph {
        eligible_host_clade_ids: NonEmpty<CladeId>,
    },
    PhenotypicPlasticity {
        eligible_host_clade_ids: NonEmpty<CladeId>,
        trigger: String,
    },
}

// 6. 演化邊：INV-NO-ABIOTIC-IN-CLADE 編譯期攔截 AppendixId
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
#[serde(tag = "source_type", content = "source_id")]
pub enum EdgeSource {
    Clade(CladeId),
    Root(RootId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EdgeType {
    VerticalDescent,
    HybridOrigin,
    HorizontalTransfer,
    MemeticBranch,
    EngineeredBy,
}

impl EdgeType {
    pub fn is_backbone(self) -> bool {
        matches!(
            self,
            Self::VerticalDescent | Self::HybridOrigin | Self::MemeticBranch
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, TS)]
pub struct PhylogeneticEdge {
    pub id: String,
    pub source: EdgeSource,
    pub target_id: CladeId,
    pub edge_type: EdgeType,
    pub weight: Option<f64>,
    pub epistemic: EpistemicProfile,
}
```

## 7. 8 條自動化不變量驗證清單（三道防線）

| 規則代碼 | 防線層級 | 說明與實作方式 | 
| ----- | ----- | ----- | 
| `INV-NO-ABIOTIC-IN-CLADE` | **編譯期** | `PhylogeneticEdge.target_id: CladeId`，任何 `AppendixId` 皆無法傳入。 | 
| `INV-ENGINEERED-CROSSREF` | **編譯期 ＋ 圖驗證** | `OriginClass::SecondaryEngineeredOrigin` 強制必填 `creator_ref`，圖驗證確認節點存在且含對應 `ENGINEERED_BY` 邊。 | 
| `INV-POST-SOMATIC-HOST` | **編譯期** | `ConditionKind::PostSomaticMorph` 強制必填 `NonEmpty<CladeId>`。 | 
| `INV-EPISTEMIC-PREDICTION` | **反序列化邊界** | `Hypothetical` / `IncertaeSedis` 強制必填 `NonEmpty<String>` 可證偽預測。 | 
| `INV-COMPOSITE-MIN-TWO` | **Smart Constructor** | `CompositeEntity.components.len() >= 2`，且皆為 `ACTIVE` 狀態與相異來源。 | 
| `INV-DAG-ACYCLIC` | **`foo-graph` CI** | 於 `EdgeFiltered` 骨幹視圖執行 `petgraph::algo::is_cyclic_directed`，禁止有向環。 | 
| `INV-BACKBONE-SAME-ROOT` | **`foo-graph` CI** | 凡屬 `VerticalDescent` / `HybridOrigin` 邊，兩端點**必須擁有相同 `root_id`**。 | 
| `INV-COMPUTED-GRADE-READONLY` | **型別拆分** | 原始輸入型別 `RawVernacularInput` 不含 `computed_phylogenetic_grade`，僅能由 `foo-graph` 產出 `ResolvedVernacular`。 | 

## 8. 漸進式資料層與推理引擎擴充路線

1. **Phase 1｜GitOps 單一真相來源 + `foo-wasm` 靜態圖鑑**

   * `data/`（TOML / JSON / YAML）＋ `foo-cli` 跑 `petgraph` 驗證並編譯為 `bundle.json`。

   * 前端直接載入 `bundle.json` 與 `foo-wasm`（零後端伺服器成本，支援瀏覽器內 MRCA 與單／多系查詢）。

2. **Phase 2｜唯讀 SQL 查詢與多使用者 API**

   * 當條目超過數萬級或需要全文檢索時，透過 `foo-cli` 匯入 **SQLite（FTS5）** 或 **PostgreSQL**，對外掛接 `axum` + `sqlx` + `utoipa`。

3. **Phase 3｜Rust 原生規則推理與學術語意網（無 Python）**

   * **複雜網狀圖規則查詢**：導入 **CozoDB**（Rust 實作之內嵌 Datalog 圖資料庫），以宣告式規則處理多跳 `HORIZONTAL_TRANSFER` 關聯。

   * **語意網本體論發布**：導入 **Oxigraph**（Rust 實作之 RDF/SPARQL 儲存庫），由 `foo-cli export-rdf` 輸出標準 **RDF／Turtle／JSON-LD**，達成與 Wikidata／學術本體論同級之互通能力。

## 9. 供其他 AI 審查與深化的核心評估議題（Review Prompts）

若將本白皮書交給其他模型評估，建議重點檢視以下 5 個潛在設計邊界：

1. **模因演化根（`MEMETIC_EMERGENCE`）與宿主神經網絡的界線**：是否應將 `SUB:MEM.EMERGENT` 視為獨立 `OriginRoot`，還是強制以某種 `CompositeEntity` 依附於宿主群體？

2. **跨根雜交與 HGT 權重歸一化**：當 `HYBRID_ORIGIN` 或 `HORIZONTAL_TRANSFER` 邊存在時，MRCA 與 `computed_phylogenetic_grade` 的精確數學定義是否需要支援「網狀祖先集合」而非單純忽略非骨幹邊？

3. **TOML vs. YAML vs. JSON5**：在兼顧「非程式背景民俗學者易讀」與「Rust `serde` 強型別安全」之間，哪一種格式最適合 `data/` 層？

4. **時間切片（`era_span`）與動態語義漂移**：`VernacularTerm` 在 12c、16c、21c 的映射變化，如何在 `foo-graph` 與 `foo-wasm` 中以零冗餘的資料結構有效索引？

5. **`petgraph` 到 `CozoDB` / `Oxigraph` 的雙寫一致性**：在 Phase 3 中，如何透過 `foo-cli` 確保 GitOps 純文字檔案、Datalog 規則庫與 RDF 三元組投影之間的不可變稽核（Append-only `NomenclaturalEvent`）？