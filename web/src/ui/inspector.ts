import type { EpistemicProfile } from "../generated/EpistemicProfile";
import type { LifeCriteriaVector } from "../generated/LifeCriteriaVector";
import type { ResolvedBundle } from "../generated/ResolvedBundle";

export interface InspectorCallbacks {
  onSelectEntity(id: string): void;
  onFocusEntity(id: string): void;
  onShortcut(shortcut: string): void;
  onTraceLineage(cladeId: string): void;
  onToggleMrcaClade(cladeId: string): void;
}

export interface InspectorContext {
  bundle: ResolvedBundle;
  selectedId: string | null;
  selectedKind: "node" | "edge" | "empty";
  mrcaSelection: Set<string>;
  wasmReady: boolean;
}

function esc(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function entityDisplayName(bundle: ResolvedBundle, id: string): string {
  const root = bundle.roots.find((r) => r.id === id);
  if (root) {
    return root.name_zh ? `${root.name_zh} (${root.name})` : root.name;
  }
  const clade = bundle.clades.find((c) => c.id === id);
  if (clade) {
    return clade.name_zh ? `${clade.name_zh} (${clade.name})` : clade.name;
  }
  const comp = bundle.composites.find((c) => c.id === id);
  if (comp) {
    return comp.name_zh ? `${comp.name_zh} (${comp.name})` : comp.name;
  }
  const cond = bundle.conditions.find((c) => c.id === id);
  if (cond) {
    return cond.name_zh ? `${cond.name_zh} (${cond.name})` : cond.name;
  }
  const app = bundle.appendices.find((a) => a.id === id);
  if (app) {
    return app.name_zh ? `${app.name_zh} (${app.name})` : app.name;
  }
  const agent = bundle.agents.find((a) => a.id === id);
  if (agent) {
    return agent.name_zh ? `${agent.name_zh} (${agent.name})` : agent.name;
  }
  return id;
}

function renderLifeCriteria(vector: LifeCriteriaVector): string {
  const axes: Array<[string, boolean | null]> = [
    ["boundary_maintenance", vector.boundary_maintenance],
    ["metabolism_or_info_flux", vector.metabolism_or_info_flux],
    ["adaptive_response", vector.adaptive_response],
    ["descent_with_modification", vector.descent_with_modification],
  ];

  const cells = axes
    .map(([name, val]) => {
      const label = val === true ? "PASS" : val === false ? "FAIL" : "UNKNOWN";
      const cls =
        val === true ? "badge-pass" : val === false ? "badge-fail" : "badge-unknown";
      return `
        <div class="criteria-cell">
          <span class="criteria-axis">${esc(name)}</span>
          <span class="badge ${cls}">${label}</span>
        </div>
      `;
    })
    .join("");

  return `
    <section class="rail-section">
      <div class="section-heading">
        <h3 class="section-title">Life Criteria Vector</h3>
        <span class="section-kicker">4-AXIS</span>
      </div>
      <div class="criteria-grid">${cells}</div>
    </section>
  `;
}

function renderEpistemic(
  bundle: ResolvedBundle,
  epistemic: EpistemicProfile,
): string {
  const status = epistemic.status;
  const cls = `badge-${status.toLowerCase()}`;

  if (status === "SYNONYM_DEPRECATED") {
    return `
      <section class="rail-section">
        <div class="section-heading">
          <h3 class="section-title">Epistemic Ledger</h3>
          <span class="badge ${cls}">${esc(status)}</span>
        </div>
        <p class="dossier-summary">${esc(epistemic.reason)}</p>
      </section>
    `;
  }

  const pct = Math.round(epistemic.confidence * 100);
  const gapHtml =
    status === "INCERTAE_SEDIS"
      ? `<div class="gap-callout"><strong>Sensory Bandwidth Gap:</strong> ${esc(epistemic.sensory_bandwidth_gap)}</div>`
      : "";

  const predictionsHtml =
    status === "HYPOTHETICAL" || status === "INCERTAE_SEDIS"
      ? `
        <div style="margin-top: 0.65rem;">
          <span class="field-label">Falsifiable Predictions (AX-08)</span>
          <ul class="plain-list">
            ${epistemic.falsifiable_predictions.map((p) => `<li>${esc(p)}</li>`).join("")}
          </ul>
        </div>
      `
      : "";

  const evidenceRecords = epistemic.evidence_ids
    .map((id) => bundle.evidence.find((e) => e.id === id))
    .filter((item): item is NonNullable<typeof item> => Boolean(item));

  const evidenceHtml =
    evidenceRecords.length > 0
      ? `
        <div style="margin-top: 0.75rem;">
          <span class="field-label">Evidence Records</span>
          ${evidenceRecords
            .map(
              (ev) => `
              <div class="evidence-item">
                <span class="evidence-title">${esc(ev.title)}</span>
                <span class="evidence-meta">${esc(ev.id)} · ${esc(ev.source_kind)}${ev.culture_or_region ? ` · ${esc(ev.culture_or_region)}` : ""}</span>
                <p class="evidence-summary">${esc(ev.summary)}</p>
              </div>
            `,
            )
            .join("")}
        </div>
      `
      : "";

  return `
    <section class="rail-section">
      <div class="section-heading">
        <h3 class="section-title">Epistemic Ledger</h3>
        <span class="badge ${cls}">${esc(status)}</span>
      </div>
      <div class="resolution-row">
        <span class="resolution-label">Confidence</span>
        <span class="mono" style="color: var(--gold);">${pct}%</span>
      </div>
      <div class="confidence-bar"><div class="confidence-fill" style="width: ${pct}%;"></div></div>
      ${gapHtml}
      ${predictionsHtml}
      ${evidenceHtml}
    </section>
  `;
}

function renderGuilds(bundle: ResolvedBundle, guildIds: string[]): string {
  if (guildIds.length === 0) {
    return "";
  }
  const tags = guildIds
    .map((id) => {
      const guild = bundle.guilds.find((g) => g.id === id);
      const label = guild ? (guild.label_zh ?? guild.label) : id;
      return `<span class="badge badge-partially_mapped" title="${esc(guild?.description ?? "")}">${esc(label)}</span>`;
    })
    .join("");
  return `
    <section class="rail-section">
      <div class="section-heading">
        <h3 class="section-title">Ecological Guilds</h3>
        <span class="section-kicker">L3</span>
      </div>
      <div class="chip-list">${tags}</div>
    </section>
  `;
}

function renderVernacularRefs(bundle: ResolvedBundle, entityId: string): string {
  const hits = bundle.vernaculars.filter((v) =>
    v.mappings.some((m) => m.target.target_id === entityId),
  );
  if (hits.length === 0) {
    return "";
  }
  return `
    <section class="rail-section">
      <div class="section-heading">
        <h3 class="section-title">Mapped Vernaculars</h3>
        <span class="section-kicker">L4</span>
      </div>
      <div style="display: grid; gap: 0.4rem;">
        ${hits
          .map(
            (v) => `
            <div class="resolution-row">
              <span style="font-size: 0.8rem;">${esc(v.term)}</span>
              <span class="badge badge-${v.computed_phylogenetic_grade.toLowerCase()}">${esc(v.computed_phylogenetic_grade)}</span>
            </div>
          `,
          )
          .join("")}
      </div>
    </section>
  `;
}

function renderSubstrateAndEnv(
  bundle: ResolvedBundle,
  substrateCode: string,
  envCode: string,
): string {
  const sub = bundle.substrates.find((s) => s.code === substrateCode);
  const env = bundle.environments.find((e) => e.code === envCode);
  return `
    <section class="rail-section">
      <div class="section-heading">
        <h3 class="section-title">Physical Context</h3>
        <span class="section-kicker">L0</span>
      </div>
      <dl class="kv-list">
        <div class="kv-item">
          <dt>SUBSTRATE · ${esc(substrateCode)}</dt>
          <dd>${sub ? `${esc(sub.label_zh)} — ${esc(sub.description)}` : esc(substrateCode)}</dd>
        </div>
        <div class="kv-item">
          <dt>ENVIRONMENT · ${esc(envCode)}</dt>
          <dd>${env ? `${esc(env.label_zh)} — ${esc(env.description)}` : esc(envCode)}</dd>
        </div>
      </dl>
    </section>
  `;
}

function renderEmpty(bundle: ResolvedBundle): string {
  return `
    <div class="inspector-empty">
      <h2 class="section-title" style="font-size: 1.2rem;">Specimen Inspector</h2>
      <p class="inspector-lead">
        點擊圖譜上任一節點或演化邊，檢視 L0 物理基底、四軸生命特徵、認識論信心分數與可證偽預測。按住 <code style="font-family: var(--font-mono); color: var(--gold);">Shift</code> 點擊多個演化支，可即時透過 Wasm 計算 MRCA 與單／多系等級。
      </p>
      <div class="shortcut-list">
        <button class="shortcut-btn" data-shortcut="dragon-600" id="shortcut-dragon-600">
          <span class="shortcut-title">Dragon / 龍 · 600 CE</span>
          <span class="shortcut-desc">僅涵蓋東亞氣象耦合龍假說 → Wasm 判定為 MONOPHYLETIC</span>
        </button>
        <button class="shortcut-btn" data-shortcut="dragon-1400" id="shortcut-dragon-1400">
          <span class="shortcut-title">Dragon / 龍 · 1400 CE</span>
          <span class="shortcut-desc">跨起源根同時對應東亞龍與歐洲龍 → 即時轉變為 POLYPHYLETIC</span>
        </button>
        <button class="shortcut-btn" data-shortcut="agi" id="shortcut-agi">
          <span class="shortcut-title">Autonomous AGI · 次生工程起源</span>
          <span class="shortcut-desc">檢視 FOO-RT-000003 與智人之間的 ENGINEERED_BY 網狀邊</span>
        </button>
        <button class="shortcut-btn" data-shortcut="vampire" id="shortcut-vampire">
          <span class="shortcut-title">Vampirism · AX-05 狀態剝離</span>
          <span class="shortcut-desc">非獨立物種，而是疊加於智人宿主之上的 ConditionOverlay</span>
        </button>
        <button class="shortcut-btn" data-shortcut="anomaly" id="shortcut-anomaly">
          <span class="shortcut-title">R'lyeh-class · AX-08 未知異常</span>
          <span class="shortcut-desc">含 UNKNOWN 生命軸、觀測頻寬落差與強制可證偽預測</span>
        </button>
        <button class="shortcut-btn" data-shortcut="fairy-paraphyletic" id="shortcut-fairy-paraphyletic">
          <span class="shortcut-title">Fairy / Sídhe · PARAPHYLETIC 並系漂移</span>
          <span class="shortcut-desc">1400 CE 並系 → 2026 CE 多系，展示菱形雜交 DAG</span>
        </button>
        <button class="shortcut-btn" data-shortcut="deity-ax08" id="shortcut-deity-ax08">
          <span class="shortcut-title">Deity / 神明 · AX-08 跨層多系解碼</span>
          <span class="shortcut-desc">1000 BCE 純物理現象 → 現代橫跨四類目標</span>
        </button>
      </div>
      <div class="stats-strip">
        <div class="stat-cell"><strong>${bundle.roots.length}</strong><span>Roots</span></div>
        <div class="stat-cell"><strong>${bundle.clades.length}</strong><span>Clades</span></div>
        <div class="stat-cell"><strong>${bundle.edges.length}</strong><span>Edges</span></div>
        <div class="stat-cell"><strong>${bundle.composites.length + bundle.conditions.length + bundle.appendices.length}</strong><span>L2</span></div>
        <div class="stat-cell"><strong>${bundle.guilds.length}</strong><span>Guilds</span></div>
        <div class="stat-cell"><strong>${bundle.vernaculars.length}</strong><span>Terms</span></div>
      </div>
    </div>
  `;
}

export function renderInspector(
  container: HTMLElement,
  ctx: InspectorContext,
  callbacks: InspectorCallbacks,
): void {
  const { bundle, selectedId, selectedKind, mrcaSelection, wasmReady } = ctx;

  if (!selectedId || selectedKind === "empty") {
    container.innerHTML = renderEmpty(bundle);
    container.querySelectorAll<HTMLButtonElement>("[data-shortcut]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const key = btn.dataset.shortcut;
        if (key) {
          callbacks.onShortcut(key);
        }
      });
    });
    return;
  }

  let html = "";

  if (selectedKind === "edge") {
    const edge = bundle.edges.find((e) => e.id === selectedId);
    if (edge) {
      const isBackbone =
        edge.edge_type === "VERTICAL_DESCENT" ||
        edge.edge_type === "HYBRID_ORIGIN" ||
        edge.edge_type === "MEMETIC_BRANCH";
      html = `
        <div class="dossier-head">
          <div class="dossier-meta">
            <span class="dossier-kind">L1 Edge · ${isBackbone ? "Backbone" : "Reticulate"}</span>
            <span class="dossier-id">${esc(edge.id)}</span>
          </div>
          <h2 class="dossier-title">${esc(edge.edge_type)}</h2>
          <dl class="kv-list" style="margin-top: 0.7rem;">
            <div class="kv-item">
              <dt>SOURCE (${esc(edge.source.source_type)})</dt>
              <dd><button class="ref-link" data-ref-id="${esc(edge.source.source_id)}">${esc(entityDisplayName(bundle, edge.source.source_id))}</button></dd>
            </div>
            <div class="kv-item">
              <dt>TARGET (Clade)</dt>
              <dd><button class="ref-link" data-ref-id="${esc(edge.target_id)}">${esc(entityDisplayName(bundle, edge.target_id))}</button></dd>
            </div>
            ${
              edge.weight !== null
                ? `<div class="kv-item"><dt>WEIGHT</dt><dd class="mono">${edge.weight}</dd></div>`
                : ""
            }
          </dl>
        </div>
        ${renderEpistemic(bundle, edge.epistemic)}
      `;
    }
  } else {
    const root = bundle.roots.find((r) => r.id === selectedId);
    const clade = bundle.clades.find((c) => c.id === selectedId);
    const composite = bundle.composites.find((c) => c.id === selectedId);
    const condition = bundle.conditions.find((c) => c.id === selectedId);
    const appendix = bundle.appendices.find((a) => a.id === selectedId);

    if (root) {
      const originInfo =
        root.origin.origin_class === "SECONDARY_ENGINEERED_ORIGIN"
          ? `<button class="ref-link" data-ref-id="${esc(root.origin.creator_ref.entity_id)}">${esc(entityDisplayName(bundle, root.origin.creator_ref.entity_id))}</button>`
          : "Independent / non-engineered";
      const hostsHtml =
        root.host_ecology_refs.length > 0
          ? `<div class="kv-item"><dt>HOST ECOLOGY REFS (RFC 0001 §1)</dt><dd>${root.host_ecology_refs.map((id) => `<button class="ref-link" data-ref-id="${esc(id)}">${esc(entityDisplayName(bundle, id))}</button>`).join(", ")}</dd></div>`
          : "";
      html = `
        <div class="dossier-head">
          <div class="dossier-meta">
            <span class="dossier-kind">L1 OriginRoot</span>
            <span class="dossier-id">${esc(root.id)}</span>
          </div>
          <h2 class="dossier-title">${esc(root.name_zh ?? root.name)}</h2>
          <p class="dossier-subtitle">${esc(root.name)}</p>
          <p class="dossier-summary">${esc(root.summary)}</p>
          <div class="dossier-actions">
            <button class="btn btn-block dossier-locate-btn" id="btn-focus-entity" type="button">Locate on Graph (聚焦圖譜節點)</button>
          </div>
        </div>
        <section class="rail-section">
          <dl class="kv-list">
            <div class="kv-item"><dt>ORIGIN CLASS</dt><dd class="mono">${esc(root.origin.origin_class)}</dd></div>
            <div class="kv-item"><dt>CREATOR REF</dt><dd>${originInfo}</dd></div>
            ${hostsHtml}
          </dl>
        </section>
        ${renderSubstrateAndEnv(bundle, root.primary_substrate, root.native_environment)}
        ${renderEpistemic(bundle, root.epistemic)}
      `;
    } else if (clade) {
      const inMrca = mrcaSelection.has(clade.id);
      html = `
        <div class="dossier-head">
          <div class="dossier-meta">
            <span class="dossier-kind">L1 CladeNode</span>
            <span class="dossier-id">${esc(clade.id)}</span>
          </div>
          <h2 class="dossier-title">${esc(clade.name_zh ?? clade.name)}</h2>
          <p class="dossier-subtitle">${esc(clade.name)}</p>
          <p class="dossier-summary">${esc(clade.summary)}</p>
          <div class="dossier-actions">
            <button class="btn btn-block dossier-locate-btn" id="btn-focus-entity" type="button">Locate on Graph (聚焦圖譜節點)</button>
            <button class="btn btn-block" id="btn-trace-lineage" ${wasmReady ? "" : "disabled"}>
              Trace Backbone Lineage (Wasm)
            </button>
            <button class="btn btn-block ${inMrca ? "active" : ""}" id="btn-toggle-mrca">
              ${inMrca ? "Remove from Custom MRCA Set" : "Add to Custom MRCA Set"}
            </button>
          </div>
        </div>
        <section class="rail-section">
          <dl class="kv-list">
            <div class="kv-item">
              <dt>ORIGIN ROOT</dt>
              <dd><button class="ref-link" data-ref-id="${esc(clade.root_id)}">${esc(entityDisplayName(bundle, clade.root_id))}</button></dd>
            </div>
          </dl>
        </section>
        ${renderSubstrateAndEnv(bundle, clade.substrate, clade.environment)}
        ${renderLifeCriteria(clade.life_criteria)}
        ${renderGuilds(bundle, clade.guild_ids)}
        ${renderVernacularRefs(bundle, clade.id)}
        ${renderEpistemic(bundle, clade.epistemic)}
      `;
    } else if (composite) {
      html = `
        <div class="dossier-head">
          <div class="dossier-meta">
            <span class="dossier-kind">L2 Composite · ${esc(composite.kind)}</span>
            <span class="dossier-id">${esc(composite.id)}</span>
          </div>
          <h2 class="dossier-title">${esc(composite.name_zh ?? composite.name)}</h2>
          <p class="dossier-subtitle">${esc(composite.name)}</p>
          <p class="dossier-summary">${esc(composite.summary)}</p>
          <div class="dossier-actions">
            <button class="btn btn-block dossier-locate-btn" id="btn-focus-entity" type="button">Locate on Graph (聚焦圖譜節點)</button>
          </div>
        </div>
        <section class="rail-section">
          <div class="section-heading">
            <h3 class="section-title">Components</h3>
            <span class="section-kicker">MIN 2</span>
          </div>
          <dl class="kv-list">
            ${composite.components
              .map(
                (comp) => `
                <div class="kv-item">
                  <dt>${esc(comp.entity.component_type)} · ${esc(comp.status)}</dt>
                  <dd><button class="ref-link" data-ref-id="${esc(comp.entity.component_id)}">${esc(entityDisplayName(bundle, comp.entity.component_id))}</button> — ${esc(comp.role)}</dd>
                </div>
              `,
              )
              .join("")}
          </dl>
        </section>
        ${renderGuilds(bundle, composite.guild_ids)}
        ${renderVernacularRefs(bundle, composite.id)}
        ${renderEpistemic(bundle, composite.epistemic)}
      `;
    } else if (condition) {
      const kind = condition.kind;
      const agentHtml =
        kind.condition_type === "AGENT_INDUCED_STATE"
          ? `<div class="kv-item"><dt>CAUSAL AGENT</dt><dd>${esc(entityDisplayName(bundle, kind.causal_agent_id))} <span class="mono" style="color: var(--sage-dim);">(${esc(kind.causal_agent_id)})</span></dd></div>`
          : "";
      const triggerHtml =
        kind.condition_type === "PHENOTYPIC_PLASTICITY"
          ? `<div class="kv-item"><dt>TRIGGER</dt><dd>${esc(kind.trigger)}</dd></div>`
          : "";
      html = `
        <div class="dossier-head">
          <div class="dossier-meta">
            <span class="dossier-kind">L2 ConditionOverlay</span>
            <span class="dossier-id">${esc(condition.id)}</span>
          </div>
          <h2 class="dossier-title">${esc(condition.name_zh ?? condition.name)}</h2>
          <p class="dossier-subtitle">${esc(condition.name)}</p>
          <p class="dossier-summary">${esc(condition.summary)}</p>
          <div class="dossier-actions">
            <button class="btn btn-block dossier-locate-btn" id="btn-focus-entity" type="button">Locate on Graph (聚焦圖譜節點)</button>
          </div>
        </div>
        <section class="rail-section">
          <dl class="kv-list">
            <div class="kv-item"><dt>CONDITION TYPE</dt><dd class="mono">${esc(kind.condition_type)}</dd></div>
            ${agentHtml}
            ${triggerHtml}
            <div class="kv-item">
              <dt>ELIGIBLE HOST CLADES (NON-EMPTY)</dt>
              <dd>${kind.eligible_host_clade_ids.map((id) => `<button class="ref-link" data-ref-id="${esc(id)}">${esc(entityDisplayName(bundle, id))}</button>`).join(", ")}</dd>
            </div>
          </dl>
        </section>
        ${renderGuilds(bundle, condition.guild_ids)}
        ${renderVernacularRefs(bundle, condition.id)}
        ${renderEpistemic(bundle, condition.epistemic)}
      `;
    } else if (appendix) {
      html = `
        <div class="dossier-head">
          <div class="dossier-meta">
            <span class="dossier-kind">L2 AppendixRecord</span>
            <span class="dossier-id">${esc(appendix.id)}</span>
          </div>
          <h2 class="dossier-title">${esc(appendix.name_zh ?? appendix.name)}</h2>
          <p class="dossier-subtitle">${esc(appendix.name)}</p>
          <p class="dossier-summary">${esc(appendix.summary)}</p>
          <div class="dossier-actions">
            <button class="btn btn-block dossier-locate-btn" id="btn-focus-entity" type="button">Locate on Graph (聚焦圖譜節點)</button>
          </div>
        </div>
        <section class="rail-section">
          <dl class="kv-list">
            <div class="kv-item"><dt>CATEGORY</dt><dd class="mono">${esc(appendix.category)}</dd></div>
            ${
              appendix.derived_from_clade_id
                ? `<div class="kv-item"><dt>DERIVED FROM</dt><dd><button class="ref-link" data-ref-id="${esc(appendix.derived_from_clade_id)}">${esc(entityDisplayName(bundle, appendix.derived_from_clade_id))}</button></dd></div>`
                : ""
            }
          </dl>
        </section>
        ${renderSubstrateAndEnv(bundle, appendix.substrate, appendix.environment)}
        ${renderLifeCriteria(appendix.life_criteria)}
        ${renderVernacularRefs(bundle, appendix.id)}
        ${renderEpistemic(bundle, appendix.epistemic)}
      `;
    }
  }

  container.innerHTML = html || renderEmpty(bundle);

  container.querySelectorAll<HTMLButtonElement>("[data-ref-id]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const refId = btn.dataset.refId;
      if (refId) {
        callbacks.onSelectEntity(refId);
      }
    });
  });

  const focusBtn = container.querySelector<HTMLButtonElement>("#btn-focus-entity");
  if (focusBtn && selectedId) {
    focusBtn.addEventListener("click", () => callbacks.onFocusEntity(selectedId));
  }

  const traceBtn = container.querySelector<HTMLButtonElement>("#btn-trace-lineage");
  if (traceBtn && selectedId) {
    traceBtn.addEventListener("click", () => callbacks.onTraceLineage(selectedId));
  }

  const mrcaBtn = container.querySelector<HTMLButtonElement>("#btn-toggle-mrca");
  if (mrcaBtn && selectedId) {
    mrcaBtn.addEventListener("click", () => callbacks.onToggleMrcaClade(selectedId));
  }
}
