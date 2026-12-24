export type AtlasLocale = "zh-Hant" | "en";

const LOCALE_STORAGE_KEY = "foo-atlas-locale";

export function loadInitialLocale(search: string): AtlasLocale {
  const params = new URLSearchParams(search);
  const queryLang = params.get("lang")?.trim().toLowerCase();
  if (queryLang === "en") {
    return "en";
  }
  if (queryLang === "zh-hant" || queryLang === "zh") {
    return "zh-Hant";
  }
  try {
    const saved = window.localStorage.getItem(LOCALE_STORAGE_KEY);
    if (saved === "en" || saved === "zh-Hant") {
      return saved;
    }
  } catch {
    // Ignore storage access errors in restricted contexts.
  }
  return "zh-Hant";
}

export function saveLocale(locale: AtlasLocale): void {
  document.documentElement.lang = locale;
  try {
    window.localStorage.setItem(LOCALE_STORAGE_KEY, locale);
  } catch {
    // Ignore storage access errors in restricted contexts.
  }
}

export function formatEntityPrimary(
  name: string,
  nameZh: string | null,
  locale: AtlasLocale,
): string {
  if (locale === "en") {
    return name;
  }
  return nameZh ?? name;
}

export function formatEntitySecondary(
  name: string,
  nameZh: string | null,
  locale: AtlasLocale,
): string | null {
  if (locale === "en") {
    return nameZh && nameZh !== name ? nameZh : null;
  }
  return nameZh && nameZh !== name ? name : null;
}

export function formatEntityPair(
  name: string,
  nameZh: string | null,
  locale: AtlasLocale,
): string {
  if (locale === "en") {
    return nameZh && nameZh !== name ? `${name} (${nameZh})` : name;
  }
  return nameZh && nameZh !== name ? `${nameZh} (${name})` : name;
}

export interface ShortcutCopy {
  key: string;
  title: string;
  desc: string;
}

export interface AtlasStrings {
  brandTitle: string;
  brandSubtitle: string;
  wasmLoading: string;
  wasmReady: string;
  wasmUnavailable: string;
  toggleReticulate: string;
  toggleL2: string;
  fitForest: string;
  sandbox: string;
  copyLink: string;
  copied: string;
  copyFailed: string;
  exportGroupAria: string;
  searchTitle: string;
  searchPlaceholder: string;
  searchClearAria: string;
  searchNoMatches: (q: string) => string;
  searchTopMatches: (shown: number, total: number) => string;
  searchMatchCount: (total: number) => string;
  vernacularTitle: string;
  vernacularLabel: string;
  vernacularNone: string;
  allEras: string;
  yearSlice: string;
  historicalYear: string;
  computedGrade: string;
  mrcaLabel: string;
  mrcaNone: string;
  evidenceTitle: string;
  evidenceLabel: string;
  evidenceNone: string;
  evidenceCitations: (count: number) => string;
  evidenceOpenDossier: string;
  evidenceClear: string;
  substrateTitle: string;
  guildTitle: string;
  filterAll: string;
  mrcaTitle: string;
  mrcaClear: string;
  mrcaHint: string;
  mrcaUnavailable: string;
  customGrade: string;
  mrcaNoneCrossRoot: string;
  sandboxPreviewBadge: string;
  sandboxPreviewDefault: string;
  openSandbox: string;
  resetCanonical: string;
  legendRoot: string;
  legendClade: string;
  legendComposite: string;
  legendCondition: string;
  legendAppendix: string;
  legendBackbone: string;
  legendReticulate: string;
  legendL2Link: string;
  inspectorTitle: string;
  inspectorLead: string;
  statRoots: string;
  statClades: string;
  statEdges: string;
  statL2: string;
  statGuilds: string;
  statEvidence: string;
  statTerms: string;
  locateOnGraph: string;
  traceLineage: string;
  addMrca: string;
  removeMrca: string;
  lifeCriteriaTitle: string;
  epistemicTitle: string;
  confidenceLabel: string;
  bandwidthGap: string;
  falsifiablePredictions: string;
  evidenceRecordsLabel: string;
  evidenceClickHint: string;
  guildsLabel: string;
  mappedVernaculars: string;
  physicalContext: string;
  substrateField: string;
  environmentField: string;
  originClassField: string;
  creatorRefField: string;
  nonEngineered: string;
  hostEcologyField: string;
  originRootField: string;
  componentsTitle: string;
  conditionTypeField: string;
  causalAgentField: string;
  triggerField: string;
  eligibleHostsField: string;
  categoryField: string;
  derivedFromField: string;
  edgeSourceField: string;
  edgeTargetField: string;
  edgeWeightField: string;
  edgeBackbone: string;
  edgeReticulate: string;
  evidenceDossierKind: string;
  evidenceSourceKind: string;
  evidenceRegion: string;
  evidenceCitation: string;
  evidenceFocusAll: string;
  evidenceNoCitations: string;
  evidenceL1Nodes: string;
  evidenceL1Edges: string;
  evidenceL2Entities: string;
  evidenceVernaculars: string;
  evidenceTotalBadge: (count: number) => string;
  playgroundTitle: string;
  playgroundSubtitle: string;
  playgroundClose: string;
  playgroundPresets: string;
  playgroundSource: string;
  playgroundMergeLabel: string;
  playgroundValidateBtn: string;
  playgroundApplyBtn: string;
  playgroundDiagnostics: string;
  playgroundEmptyDiag: string;
  playgroundWasmUnavailable: string;
  shortcuts: ShortcutCopy[];
}

const ZH_STRINGS: AtlasStrings = {
  brandTitle: "《起源之林》 Forest of Origins",
  brandSubtitle: "宇宙自然主義系統分類圖鑑 · FOO-Spec",
  wasmLoading: "Wasm：載入中…",
  wasmReady: "Wasm：就緒",
  wasmUnavailable: "Wasm：不可用",
  toggleReticulate: "網狀疊層",
  toggleL2: "L2 層",
  fitForest: "全覽圖譜",
  sandbox: "沙盒驗證",
  copyLink: "複製連結",
  copied: "已複製",
  copyFailed: "複製失敗",
  exportGroupAria: "匯出圖譜",
  searchTitle: "圖鑑檢索",
  searchPlaceholder: "搜尋中/英名稱、ID、俗名、文獻、基底…",
  searchClearAria: "清除搜尋",
  searchNoMatches: (q) => `找不到符合「${q}」的條目`,
  searchTopMatches: (shown, total) => `顯示前 ${shown} / 共 ${total} 筆`,
  searchMatchCount: (total) => `共 ${total} 筆相符`,
  vernacularTitle: "俗名與時代切片",
  vernacularLabel: "跨文化俗名",
  vernacularNone: "— 不篩選（顯示全圖） —",
  allEras: "全時期",
  yearSlice: "指定年份",
  historicalYear: "歷史年份",
  computedGrade: "自動判定等級",
  mrcaLabel: "MRCA 共同祖先",
  mrcaNone: "無（跨起源／非演化支）",
  evidenceTitle: "文獻證據反查",
  evidenceLabel: "選擇證據紀錄",
  evidenceNone: "— 選擇文獻檢視引用節點 —",
  evidenceCitations: (c) => `${c} 處引用`,
  evidenceOpenDossier: "開啟文獻檔案",
  evidenceClear: "清除",
  substrateTitle: "物理基底",
  guildTitle: "生態位機能",
  filterAll: "全部",
  mrcaTitle: "自訂 MRCA 計算",
  mrcaClear: "清除",
  mrcaHint:
    "按住 Shift 點擊兩個以上演化支節點（或使用右側按鈕），即可透過 <code>foo-wasm</code> 即時計算 DAG MRCA。",
  mrcaUnavailable: "Wasm 引擎不可用，無法計算自訂 MRCA。",
  customGrade: "自訂判定等級",
  mrcaNoneCrossRoot: "無（跨根／不相交）",
  sandboxPreviewBadge: "沙盒預覽",
  sandboxPreviewDefault: "正在預覽本地草稿資料包",
  openSandbox: "開啟沙盒",
  resetCanonical: "還原正式語料",
  legendRoot: "起源根 (L1)",
  legendClade: "演化支 (L1)",
  legendComposite: "複合體 (L2)",
  legendCondition: "狀態疊層 (L2)",
  legendAppendix: "附錄 (L2)",
  legendBackbone: "骨幹邊",
  legendReticulate: "網狀邊",
  legendL2Link: "L2 參照",
  inspectorTitle: "標本檢視器",
  inspectorLead:
    "點擊圖譜上任一節點、演化邊或文獻卡片，檢視 L0 物理基底、四軸生命特徵、認識論信心分數與引用反查。按住 <code>Shift</code> 多選演化支可即時計算 MRCA。",
  statRoots: "起源根",
  statClades: "演化支",
  statEdges: "演化邊",
  statL2: "L2 條目",
  statGuilds: "生態群",
  statEvidence: "文獻",
  statTerms: "俗名",
  locateOnGraph: "聚焦圖譜節點",
  traceLineage: "追蹤骨幹祖先 (Wasm)",
  addMrca: "加入自訂 MRCA 集合",
  removeMrca: "移出 MRCA 集合",
  lifeCriteriaTitle: "四軸生命操作向量",
  epistemicTitle: "認識論帳本",
  confidenceLabel: "信心分數",
  bandwidthGap: "觀測頻寬落差：",
  falsifiablePredictions: "可證偽預測 (AX-08)",
  evidenceRecordsLabel: "文獻證據紀錄",
  evidenceClickHint: "點擊卡片反查全部引用",
  guildsLabel: "生態位標籤",
  mappedVernaculars: "關聯俗名",
  physicalContext: "物理環境脈絡",
  substrateField: "物理基底",
  environmentField: "位面環境",
  originClassField: "起源類別",
  creatorRefField: "創造者參照",
  nonEngineered: "獨立起源（非工程造物）",
  hostEcologyField: "宿主生態參照 (RFC 0001 §1)",
  originRootField: "隸屬起源根",
  componentsTitle: "組成項目",
  conditionTypeField: "狀態類型",
  causalAgentField: "致因媒介",
  triggerField: "觸發條件",
  eligibleHostsField: "相容宿主支（非空）",
  categoryField: "附錄分類",
  derivedFromField: "衍生自演化支",
  edgeSourceField: "起點",
  edgeTargetField: "終點 (Clade)",
  edgeWeightField: "邊權重",
  edgeBackbone: "骨幹",
  edgeReticulate: "網狀",
  evidenceDossierKind: "L4 文獻證據紀錄",
  evidenceSourceKind: "來源類型",
  evidenceRegion: "文化／地區",
  evidenceCitation: "文獻出處",
  evidenceFocusAll: "聚焦所有引用節點",
  evidenceNoCitations: "目前語料中尚無條目引用此文獻。",
  evidenceL1Nodes: "L1 起源根與演化支",
  evidenceL1Edges: "L1 演化邊",
  evidenceL2Entities: "L2 複合體／狀態／附錄",
  evidenceVernaculars: "L4 俗名時期映射",
  evidenceTotalBadge: (c) => `引用總計 ${c} 筆`,
  playgroundTitle: "Wasm 草稿驗證沙盒",
  playgroundSubtitle: "瀏覽器端零後端即時解析 TOML / JSON 並驗證全部 8 條不變量",
  playgroundClose: "關閉",
  playgroundPresets: "快速範例",
  playgroundSource: "草稿原始碼",
  playgroundMergeLabel: "合併至正式語料進行驗證",
  playgroundValidateBtn: "執行驗證 (Wasm)",
  playgroundApplyBtn: "套用至圖譜預覽",
  playgroundDiagnostics: "驗證診斷結果",
  playgroundEmptyDiag: "點擊「執行驗證」查看結構化規則診斷。",
  playgroundWasmUnavailable: "foo-wasm 模組尚未就緒，無法執行草稿驗證。",
  shortcuts: [
    {
      key: "dragon-600",
      title: "Dragon / 龍 · 600 CE",
      desc: "僅涵蓋東亞氣象耦合龍假說 → Wasm 判定 MONOPHYLETIC",
    },
    {
      key: "dragon-1400",
      title: "Dragon / 龍 · 1400 CE",
      desc: "跨起源根同時對應東亞龍與歐洲龍 → 即時轉變為 POLYPHYLETIC",
    },
    {
      key: "naga-drift",
      title: "Nāga / 那伽 · 跨時代漂移",
      desc: "500 BCE 單系蛇類 → 現代多系季風蛇靈與化形疊層",
    },
    {
      key: "evidence-quetzal",
      title: "羽蛇神文獻反查 · FOO-EV-000015",
      desc: "展示中美洲法典對三組件嵌合體、蛇／鳥與 HGT 邊的引用",
    },
    {
      key: "fairy-paraphyletic",
      title: "Fairy / Sídhe · 並系漂移",
      desc: "1400 CE 並系 → 2026 CE 多系，展示菱形雜交 DAG",
    },
    {
      key: "deity-ax08",
      title: "Deity / 神明 · AX-08 解碼",
      desc: "1000 BCE 純物理現象 → 現代橫跨四類目標",
    },
    {
      key: "agi",
      title: "自主 AGI · 次生工程起源",
      desc: "檢視 FOO-RT-000003 與智人之間的 ENGINEERED_BY 網狀邊",
    },
    {
      key: "vampire",
      title: "吸血鬼狀態 · AX-05 剝離",
      desc: "非獨立物種，而是疊加於智人宿主之上的 ConditionOverlay",
    },
    {
      key: "anomaly",
      title: "未知異常體 · AX-08",
      desc: "含 UNKNOWN 生命軸、觀測頻寬落差與強制可證偽預測",
    },
  ],
};

const EN_STRINGS: AtlasStrings = {
  brandTitle: "Forest of Origins 《起源之林》",
  brandSubtitle: "Universal Naturalist Taxonomy & Ontology Atlas · FOO-Spec",
  wasmLoading: "Wasm: loading…",
  wasmReady: "Wasm: ready",
  wasmUnavailable: "Wasm: unavailable",
  toggleReticulate: "Reticulate Overlay",
  toggleL2: "L2 Layer",
  fitForest: "Fit Forest",
  sandbox: "Sandbox",
  copyLink: "Copy Link",
  copied: "Copied",
  copyFailed: "Copy Failed",
  exportGroupAria: "Export graph",
  searchTitle: "Atlas Search",
  searchPlaceholder: "Search names, IDs, terms, evidence, substrates…",
  searchClearAria: "Clear search",
  searchNoMatches: (q) => `No matches for "${q}"`,
  searchTopMatches: (shown, total) => `Showing top ${shown} of ${total} matches`,
  searchMatchCount: (total) => `${total} match${total === 1 ? "" : "es"}`,
  vernacularTitle: "Vernacular & Era Slicer",
  vernacularLabel: "Cross-Cultural Term",
  vernacularNone: "— None (Show Full Forest) —",
  allEras: "All Eras",
  yearSlice: "Year Slice",
  historicalYear: "Historical Year",
  computedGrade: "Computed Grade",
  mrcaLabel: "MRCA",
  mrcaNone: "None (disjoint / non-clade)",
  evidenceTitle: "Evidence Reverse Lookup",
  evidenceLabel: "Evidence Record",
  evidenceNone: "— Select evidence to trace citations —",
  evidenceCitations: (c) => `${c} citation${c === 1 ? "" : "s"}`,
  evidenceOpenDossier: "Open Dossier",
  evidenceClear: "Clear",
  substrateTitle: "Physical Substrate",
  guildTitle: "Ecological Guild",
  filterAll: "All",
  mrcaTitle: "Custom MRCA Calculator",
  mrcaClear: "Clear",
  mrcaHint:
    "Shift+click any two or more CladeNodes on the graph (or use the Inspector button) to compute their live DAG MRCA via <code>foo-wasm</code>.",
  mrcaUnavailable: "Wasm engine unavailable for custom MRCA calculation.",
  customGrade: "Custom Grade",
  mrcaNoneCrossRoot: "None (cross-root / disjoint)",
  sandboxPreviewBadge: "SANDBOX PREVIEW",
  sandboxPreviewDefault: "Previewing local draft bundle",
  openSandbox: "Open Sandbox",
  resetCanonical: "Reset to Canonical",
  legendRoot: "OriginRoot (L1)",
  legendClade: "CladeNode (L1)",
  legendComposite: "Composite (L2)",
  legendCondition: "Condition (L2)",
  legendAppendix: "Appendix (L2)",
  legendBackbone: "Backbone",
  legendReticulate: "Reticulate",
  legendL2Link: "L2 Link",
  inspectorTitle: "Specimen Inspector",
  inspectorLead:
    "Click any node, edge, or evidence card to inspect its L0 substrate, four-axis life criteria, epistemic confidence, and reverse citations. Hold <code>Shift</code> and click multiple clades to compute live MRCA.",
  statRoots: "Roots",
  statClades: "Clades",
  statEdges: "Edges",
  statL2: "L2",
  statGuilds: "Guilds",
  statEvidence: "Evidence",
  statTerms: "Terms",
  locateOnGraph: "Locate on Graph",
  traceLineage: "Trace Backbone Lineage (Wasm)",
  addMrca: "Add to Custom MRCA Set",
  removeMrca: "Remove from Custom MRCA Set",
  lifeCriteriaTitle: "Life Criteria Vector",
  epistemicTitle: "Epistemic Ledger",
  confidenceLabel: "Confidence",
  bandwidthGap: "Sensory Bandwidth Gap:",
  falsifiablePredictions: "Falsifiable Predictions (AX-08)",
  evidenceRecordsLabel: "Evidence Records",
  evidenceClickHint: "Click to inspect all reverse citations",
  guildsLabel: "Ecological Guilds",
  mappedVernaculars: "Mapped Vernaculars",
  physicalContext: "Physical Context",
  substrateField: "SUBSTRATE",
  environmentField: "ENVIRONMENT",
  originClassField: "ORIGIN CLASS",
  creatorRefField: "CREATOR REF",
  nonEngineered: "Independent / non-engineered",
  hostEcologyField: "HOST ECOLOGY REFS (RFC 0001 §1)",
  originRootField: "ORIGIN ROOT",
  componentsTitle: "Components",
  conditionTypeField: "CONDITION TYPE",
  causalAgentField: "CAUSAL AGENT",
  triggerField: "TRIGGER",
  eligibleHostsField: "ELIGIBLE HOST CLADES (NON-EMPTY)",
  categoryField: "CATEGORY",
  derivedFromField: "DERIVED FROM",
  edgeSourceField: "SOURCE",
  edgeTargetField: "TARGET (Clade)",
  edgeWeightField: "WEIGHT",
  edgeBackbone: "Backbone",
  edgeReticulate: "Reticulate",
  evidenceDossierKind: "L4 EvidenceRecord",
  evidenceSourceKind: "SOURCE KIND",
  evidenceRegion: "CULTURE / REGION",
  evidenceCitation: "CITATION",
  evidenceFocusAll: "Focus All Cited Nodes",
  evidenceNoCitations: "No entities in the current corpus cite this evidence record.",
  evidenceL1Nodes: "L1 Roots & Clades",
  evidenceL1Edges: "L1 Phylogenetic Edges",
  evidenceL2Entities: "L2 Composites / Conditions / Appendices",
  evidenceVernaculars: "L4 Vernacular Mappings",
  evidenceTotalBadge: (c) => `${c} citation${c === 1 ? "" : "s"}`,
  playgroundTitle: "Wasm Draft Validator Sandbox",
  playgroundSubtitle: "Zero-backend TOML / JSON validation enforcing all 8 invariants in-browser",
  playgroundClose: "Close",
  playgroundPresets: "Presets",
  playgroundSource: "Draft Source",
  playgroundMergeLabel: "Merge with canonical corpus before validation",
  playgroundValidateBtn: "Validate (Wasm)",
  playgroundApplyBtn: "Preview on Graph",
  playgroundDiagnostics: "Diagnostics",
  playgroundEmptyDiag: "Click Validate to inspect structured invariant diagnostics.",
  playgroundWasmUnavailable: "foo-wasm module is not ready for draft validation.",
  shortcuts: [
    {
      key: "dragon-600",
      title: "Dragon / 龍 · 600 CE",
      desc: "East Asian meteorological dragon only → MONOPHYLETIC via Wasm",
    },
    {
      key: "dragon-1400",
      title: "Dragon / 龍 · 1400 CE",
      desc: "Spans East Asian & European origins → shifts to POLYPHYLETIC",
    },
    {
      key: "naga-drift",
      title: "Nāga / 那伽 · Temporal Drift",
      desc: "500 BCE monophyletic serpents → modern polyphyletic vortex & morph",
    },
    {
      key: "evidence-quetzal",
      title: "Evidence Lookup · FOO-EV-000015",
      desc: "Trace Mesoamerican codex citations across 3-part chimera & HGT",
    },
    {
      key: "fairy-paraphyletic",
      title: "Fairy / Sídhe · Paraphyletic Drift",
      desc: "1400 CE paraphyletic → 2026 CE polyphyletic diamond hybrid DAG",
    },
    {
      key: "deity-ax08",
      title: "Deity / 神明 · AX-08 Decoding",
      desc: "1000 BCE abiotic phenomenon → modern 4-target polyphyly",
    },
    {
      key: "agi",
      title: "Autonomous AGI · Secondary Origin",
      desc: "Inspect ENGINEERED_BY link from Homo sapiens to FOO-RT-000003",
    },
    {
      key: "vampire",
      title: "Vampirism · AX-05 Overlay",
      desc: "ConditionOverlay stripped from host Homo sapiens species node",
    },
    {
      key: "anomaly",
      title: "R'lyeh-class · AX-08 Anomaly",
      desc: "UNKNOWN life axes, bandwidth gap, and falsifiable predictions",
    },
  ],
};

export function getStrings(locale: AtlasLocale): AtlasStrings {
  return locale === "en" ? EN_STRINGS : ZH_STRINGS;
}
