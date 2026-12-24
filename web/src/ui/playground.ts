import type {
  DraftFormat,
  DraftValidationOk,
  DraftValidationResponse,
} from "../wasm";

export interface PlaygroundPreset {
  id: string;
  label: string;
  tag: "VALID" | "INVALID";
  format: DraftFormat;
  description: string;
  source: string;
}

export const PLAYGROUND_PRESETS: PlaygroundPreset[] = [
  {
    id: "valid-toml-yeti",
    label: "Valid TOML: Yeti / 雪人",
    tag: "VALID",
    format: "toml",
    description: "新增假說支系 FOO-CL-900001 與俗名 FOO-VN-900001（自動判定 MONOPHYLETIC）。",
    source: `schema_version = "0.1.0"

[[clades]]
id = "FOO-CL-900001"
root_id = "FOO-RT-000001"
name = "Yeti (hyp.)"
name_zh = "喜馬拉雅雪人（假說）"
substrate = "SUB:BAR.CARBON"
environment = "ENV:STD_BARYON_3D"
summary = "Hypothetical highland hominid clade anchored within ROOT-Terra for sandbox preview."

[clades.life_criteria]
boundary_maintenance = true
metabolism_or_info_flux = true
adaptive_response = true
descent_with_modification = true

[clades.epistemic]
status = "HYPOTHETICAL"
confidence = 0.12
falsifiable_predictions = [
  "Alpine eDNA transects would recover distinct primate haplotypes outside known Homo/Pan diversity.",
]
evidence_ids = []

[[edges]]
id = "FOO-ED-900001"
target_id = "FOO-CL-900001"
edge_type = "VERTICAL_DESCENT"
weight = 0.2

[edges.source]
source_type = "Clade"
source_id = "FOO-CL-000001"

[edges.epistemic]
status = "HYPOTHETICAL"
confidence = 0.12
falsifiable_predictions = [
  "Verified osteological specimens would share Amniota cranial synapomorphies.",
]
evidence_ids = []

[[vernaculars]]
id = "FOO-VN-900001"
term = "Yeti / 雪人"
language_or_culture = "Himalayan"

[[vernaculars.mappings]]
confidence = 0.4
notes = "Single-clade mapping resolving as MONOPHYLETIC via foo-wasm."
evidence_ids = []

[vernaculars.mappings.target]
target_type = "Clade"
target_id = "FOO-CL-900001"

[vernaculars.mappings.era_span]
start_year = 1832
label = "19c-present"
`,
  },
  {
    id: "valid-json-chimera",
    label: "Valid JSON: Quantum Chimera",
    tag: "VALID",
    format: "json",
    description: "新增雙組件跨層複合體 FOO-CP-900001（通過 INV-COMPOSITE-MIN-TWO）。",
    source: JSON.stringify(
      {
        schema_version: "0.1.0",
        composites: [
          {
            id: "FOO-CP-900001",
            name: "Human-Quantum Oracle Chimera",
            name_zh: "智人量子神諭嵌合體",
            kind: "CHIMERA",
            components: [
              {
                entity: { component_type: "Clade", component_id: "FOO-CL-000002" },
                role: "biological cognitive host",
                status: "ACTIVE",
              },
              {
                entity: { component_type: "Appendix", component_id: "FOO-AP-000004" },
                role: "frozen quantum oracle module",
                status: "ACTIVE",
              },
            ],
            guild_ids: ["FOO-GD-000004"],
            summary:
              "Sandbox chimera pairing Homo sapiens with the Frozen Quantum Oracle singleton artifact.",
            epistemic: {
              status: "HYPOTHETICAL",
              confidence: 0.3,
              falsifiable_predictions: [
                "Removing the quantum oracle reduces query throughput back to baseline human limits.",
              ],
              evidence_ids: [],
            },
          },
        ],
      },
      null,
      2,
    ),
  },
  {
    id: "invalid-cycle",
    label: "Reject: INV-DAG-ACYCLIC",
    tag: "INVALID",
    format: "toml",
    description: "新增反向骨幹邊 Homo sapiens → Amniota，觸發 petgraph 有向環攔截。",
    source: `schema_version = "0.1.0"

[[edges]]
id = "FOO-ED-900002"
target_id = "FOO-CL-000001"
edge_type = "VERTICAL_DESCENT"

[edges.source]
source_type = "Clade"
source_id = "FOO-CL-000002"

[edges.epistemic]
status = "RESOLVED"
confidence = 1.0
evidence_ids = []
`,
  },
  {
    id: "invalid-cross-root",
    label: "Reject: INV-BACKBONE-SAME-ROOT",
    tag: "INVALID",
    format: "toml",
    description: "跨起源根連接 VERTICAL_DESCENT（ROOT-Terra → ROOT-Atmos-EastAsia）。",
    source: `schema_version = "0.1.0"

[[edges]]
id = "FOO-ED-900003"
target_id = "FOO-CL-000005"
edge_type = "VERTICAL_DESCENT"

[edges.source]
source_type = "Clade"
source_id = "FOO-CL-000002"

[edges.epistemic]
status = "RESOLVED"
confidence = 1.0
evidence_ids = []
`,
  },
  {
    id: "invalid-prediction",
    label: "Reject: INV-EPISTEMIC-PREDICTION",
    tag: "INVALID",
    format: "toml",
    description: "假說條目缺少可證偽預測（falsifiable_predictions 為空陣列）。",
    source: `schema_version = "0.1.0"

[[clades]]
id = "FOO-CL-900002"
root_id = "FOO-RT-000001"
name = "Unfalsifiable Speculation"
name_zh = "不可證偽假說"
substrate = "SUB:BAR.CARBON"
environment = "ENV:STD_BARYON_3D"
summary = "Should fail NonEmpty<String> deserialization check under AX-08."

[clades.life_criteria]
boundary_maintenance = true
metabolism_or_info_flux = true
adaptive_response = true
descent_with_modification = true

[clades.epistemic]
status = "HYPOTHETICAL"
confidence = 0.2
falsifiable_predictions = []
evidence_ids = []
`,
  },
  {
    id: "invalid-readonly-grade",
    label: "Reject: INV-COMPUTED-GRADE-READONLY",
    tag: "INVALID",
    format: "json",
    description: "嘗試於原始俗名輸入中手寫 computed_phylogenetic_grade 唯讀計算欄位。",
    source: JSON.stringify(
      {
        schema_version: "0.1.0",
        vernaculars: [
          {
            id: "FOO-VN-900002",
            term: "Spoofed Grade",
            language_or_culture: "Sandbox",
            computed_phylogenetic_grade: "MONOPHYLETIC",
            mappings: [
              {
                target: { target_type: "Clade", target_id: "FOO-CL-000002" },
                era_span: { label: "modern" },
                confidence: 1.0,
              },
            ],
          },
        ],
      },
      null,
      2,
    ),
  },
];

const RULE_HINTS_ZH: Record<string, string> = {
  "INV-DAG-ACYCLIC": "骨幹演化視圖（VerticalDescent / HybridOrigin / MemeticBranch）禁止出現有向環。",
  "INV-BACKBONE-SAME-ROOT": "垂直遺傳或雜交邊的兩端節點必須歸屬同一個 OriginRoot（AX-02）。",
  "INV-EPISTEMIC-PREDICTION": "HYPOTHETICAL 或 INCERTAE_SEDIS 必須填寫至少一項可證偽預測（AX-08）。",
  "INV-COMPUTED-GRADE-READONLY": "RawVernacularInput 禁止手填 computed_phylogenetic_grade，一律由 foo-graph 計算。",
  "INV-COMPOSITE-MIN-TWO": "CompositeEntity 至少需要 2 個相異且為 ACTIVE 的組件（AX-04）。",
  "INV-POST-SOMATIC-HOST": "ConditionOverlay 必須指定至少一個宿主演化支（AX-05）。",
  "INV-ENGINEERED-CROSSREF": "次生工程起源根必須具備對應的 creator_ref 與 ENGINEERED_BY 邊。",
  "INV-NO-ABIOTIC-IN-CLADE": "PhylogeneticEdge.target_id 不得參照 Appendix 非生命附錄。",
  DUPLICATE_ID: "同一圖層內發現重複的實體 ID。",
  MISSING_REFERENCE: "找不到所參照的基底、演化根、演化支、生態群或文獻證據 ID。",
  SCHEMA_VERSION: "草案的 schema_version 必須符合當前 foo-core 規範版本。",
  PARSE_OR_SCHEMA: "TOML / JSON 語法錯誤或欄位不符合 FooDocument 強型別定義。",
};

function esc(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

export interface PlaygroundCallbacks {
  onValidate(
    source: string,
    format: DraftFormat,
    mergeWithBase: boolean,
  ): DraftValidationResponse | null;
  onApplyBundle(result: DraftValidationOk): void;
}

export interface PlaygroundController {
  open(): void;
  close(): void;
  isOpen(): boolean;
}

export function mountPlayground(
  rootEl: HTMLElement,
  callbacks: PlaygroundCallbacks,
): PlaygroundController {
  rootEl.innerHTML = `
    <div class="playground-backdrop" id="playground-backdrop" hidden>
      <div
        class="playground-modal"
        id="playground-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="playground-title"
      >
        <div class="playground-header">
          <div>
            <h2 class="playground-title" id="playground-title">Wasm Draft Validator Sandbox</h2>
            <p class="playground-subtitle">離線於瀏覽器執行 Rust <code>foo-core</code> + <code>foo-graph</code>（8 條 <code>INV-*</code> 不變量驗證與即時圖譜預覽）</p>
          </div>
          <button class="btn btn-subtle" id="playground-close-btn" type="button" aria-label="Close Sandbox">Close ×</button>
        </div>

        <div class="playground-presets" id="playground-presets">
          ${PLAYGROUND_PRESETS.map(
            (preset) => `
            <button
              class="playground-preset-btn ${preset.tag === "VALID" ? "preset-valid" : "preset-invalid"}"
              data-preset-id="${esc(preset.id)}"
              title="${esc(preset.description)}"
              type="button"
            >
              <span class="preset-tag">${esc(preset.tag)}</span>
              <span>${esc(preset.label)}</span>
            </button>
          `,
          ).join("")}
        </div>

        <div class="playground-toolbar">
          <div class="playground-options">
            <label class="playground-option">
              <span>Format</span>
              <select class="select-input playground-select" id="playground-format">
                <option value="auto">Auto</option>
                <option value="toml">TOML</option>
                <option value="json">JSON</option>
              </select>
            </label>
            <label class="playground-checkbox">
              <input id="playground-merge" type="checkbox" checked />
              <span>Merge onto canonical corpus</span>
            </label>
          </div>
          <div class="playground-actions">
            <button class="btn active" id="playground-validate-btn" type="button">Validate via Wasm</button>
            <button class="btn dossier-locate-btn" id="playground-apply-btn" type="button" disabled>Preview on Forest Graph</button>
          </div>
        </div>

        <textarea
          class="playground-editor"
          id="playground-editor"
          spellcheck="false"
          aria-label="FOO-Spec TOML or JSON draft editor"
        ></textarea>

        <div class="playground-output" id="playground-output">
          <p class="mrca-hint">選擇上方範例草案或貼上 TOML / JSON，點擊 <strong>Validate via Wasm</strong> 即時驗證。</p>
        </div>
      </div>
    </div>
  `;

  const backdrop = rootEl.querySelector<HTMLElement>("#playground-backdrop");
  const closeBtn = rootEl.querySelector<HTMLButtonElement>("#playground-close-btn");
  const formatSelect = rootEl.querySelector<HTMLSelectElement>("#playground-format");
  const mergeCheckbox = rootEl.querySelector<HTMLInputElement>("#playground-merge");
  const editor = rootEl.querySelector<HTMLTextAreaElement>("#playground-editor");
  const validateBtn = rootEl.querySelector<HTMLButtonElement>("#playground-validate-btn");
  const applyBtn = rootEl.querySelector<HTMLButtonElement>("#playground-apply-btn");
  const output = rootEl.querySelector<HTMLElement>("#playground-output");

  if (
    !backdrop ||
    !closeBtn ||
    !formatSelect ||
    !mergeCheckbox ||
    !editor ||
    !validateBtn ||
    !applyBtn ||
    !output
  ) {
    return {
      open() {},
      close() {},
      isOpen: () => false,
    };
  }

  let lastValidResult: DraftValidationOk | null = null;
  editor.value = PLAYGROUND_PRESETS[0].source;
  formatSelect.value = PLAYGROUND_PRESETS[0].format;

  function renderValidation(res: DraftValidationResponse | null): void {
    if (!output || !applyBtn) {
      return;
    }
    if (!res) {
      lastValidResult = null;
      applyBtn.disabled = true;
      output.innerHTML = `<div class="playground-result playground-result-err"><div class="resolution-row"><span class="badge badge-polyphyletic">WASM UNAVAILABLE</span></div><p class="playground-msg">Wasm 引擎尚未就緒，請確認 ./wasm/foo_wasm_bg.wasm 是否載入成功。</p></div>`;
      return;
    }

    if (res.ok) {
      lastValidResult = res;
      applyBtn.disabled = false;
      const nonZero = Object.entries(res.draft_counts).filter(([, count]) => count > 0);
      const countsHtml =
        nonZero.length > 0
          ? nonZero.map(([k, count]) => `<span class="chip chip-mono">${esc(k)}: +${count}</span>`).join("")
          : `<span class="chip chip-mono">No new entries</span>`;

      const vernHtml =
        res.draft_vernacular_results.length > 0
          ? `
            <ul class="mapping-list">
              ${res.draft_vernacular_results
                .map(
                  (v) => `
                  <li class="mapping-item active">
                    <span>${esc(v.term)} <span class="mono">(${esc(v.id)})</span></span>
                    <span class="badge badge-${esc(v.grade.toLowerCase())}">${esc(v.grade)}</span>
                  </li>
                `,
                )
                .join("")}
            </ul>
          `
          : "";

      output.innerHTML = `
        <div class="playground-result playground-result-ok">
          <div class="resolution-row">
            <span class="badge badge-monophyletic" id="playground-status-badge">VALID</span>
            <span class="mono" style="color: var(--sage);">${esc(res.format_used.toUpperCase())} · ${res.merged ? "Merged preview ready" : "Standalone bundle ready"}</span>
          </div>
          <div class="chip-list" style="margin-top: 0.5rem;">${countsHtml}</div>
          ${vernHtml}
        </div>
      `;
      return;
    }

    lastValidResult = null;
    applyBtn.disabled = true;
    const hint = RULE_HINTS_ZH[res.rule] ?? "";
    output.innerHTML = `
      <div class="playground-result playground-result-err">
        <div class="resolution-row">
          <span class="badge badge-polyphyletic" id="playground-status-badge">REJECTED · ${esc(res.rule)}</span>
          <span class="mono" style="color: var(--sage);">${esc(res.format_used.toUpperCase())} · ${esc(res.stage)}</span>
        </div>
        ${hint ? `<p class="playground-hint">${esc(hint)}</p>` : ""}
        <pre class="playground-msg">${esc(res.message)}</pre>
      </div>
    `;
  }

  function runValidation(): void {
    if (!editor || !formatSelect || !mergeCheckbox) {
      return;
    }
    const res = callbacks.onValidate(
      editor.value,
      formatSelect.value as DraftFormat,
      mergeCheckbox.checked,
    );
    renderValidation(res);
  }

  function open(): void {
    if (!backdrop || !editor) {
      return;
    }
    backdrop.hidden = false;
    editor.focus();
  }

  function close(): void {
    if (!backdrop) {
      return;
    }
    backdrop.hidden = true;
  }

  rootEl.querySelectorAll<HTMLButtonElement>("[data-preset-id]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const preset = PLAYGROUND_PRESETS.find((p) => p.id === btn.dataset.presetId);
      if (!preset) {
        return;
      }
      editor.value = preset.source;
      formatSelect.value = preset.format;
      runValidation();
    });
  });

  editor.addEventListener("input", () => {
    lastValidResult = null;
    applyBtn.disabled = true;
  });

  validateBtn.addEventListener("click", () => runValidation());

  applyBtn.addEventListener("click", () => {
    if (lastValidResult) {
      callbacks.onApplyBundle(lastValidResult);
      close();
    }
  });

  closeBtn.addEventListener("click", () => close());

  backdrop.addEventListener("click", (evt) => {
    if (evt.target === backdrop) {
      close();
    }
  });

  window.addEventListener("keydown", (evt) => {
    if (evt.key === "Escape" && !backdrop.hidden) {
      evt.preventDefault();
      close();
    }
  });

  return {
    open,
    close,
    isOpen: () => !backdrop.hidden,
  };
}
