import type { EpistemicProfile } from "../generated/EpistemicProfile";
import type { LifeCriteriaVector } from "../generated/LifeCriteriaVector";
import type { ResolvedBundle } from "../generated/ResolvedBundle";
import type { EvidenceCitationBundle, EvidenceEntityRef } from "./evidence";
import {
  type AtlasLocale,
  formatEntityPair,
  formatEntityPrimary,
  formatEntitySecondary,
  getStrings,
} from "./i18n";

export interface InspectorCallbacks {
  onSelectEntity(id: string): void;
  onFocusEntity(id: string): void;
  onFocusMultiple(ids: string[]): void;
  onSelectEvidence(id: string): void;
  onSelectVernacular(id: string): void;
  onShortcut(shortcut: string): void;
  onTraceLineage(cladeId: string): void;
  onToggleMrcaClade(cladeId: string): void;
}

export interface InspectorContext {
  bundle: ResolvedBundle;
  selectedId: string | null;
  selectedKind: "node" | "edge" | "evidence" | "empty";
  mrcaSelection: Set<string>;
  wasmReady: boolean;
  locale: AtlasLocale;
  evidenceIndex: Map<string, EvidenceCitationBundle>;
}

function esc(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function entityDisplayName(bundle: ResolvedBundle, id: string, locale: AtlasLocale): string {
  const root = bundle.roots.find((r) => r.id === id);
  if (root) {
    return formatEntityPair(root.name, root.name_zh, locale);
  }
  const clade = bundle.clades.find((c) => c.id === id);
  if (clade) {
    return formatEntityPair(clade.name, clade.name_zh, locale);
  }
  const comp = bundle.composites.find((c) => c.id === id);
  if (comp) {
    return formatEntityPair(comp.name, comp.name_zh, locale);
  }
  const cond = bundle.conditions.find((c) => c.id === id);
  if (cond) {
    return formatEntityPair(cond.name, cond.name_zh, locale);
  }
  const app = bundle.appendices.find((a) => a.id === id);
  if (app) {
    return formatEntityPair(app.name, app.name_zh, locale);
  }
  const agent = bundle.agents.find((a) => a.id === id);
  if (agent) {
    return formatEntityPair(agent.name, agent.name_zh, locale);
  }
  return id;
}

function renderLifeCriteria(vector: LifeCriteriaVector, locale: AtlasLocale): string {
  const strings = getStrings(locale);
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
        <h3 class="section-title">${esc(strings.lifeCriteriaTitle)}</h3>
        <span class="section-kicker">4-AXIS</span>
      </div>
      <div class="criteria-grid">${cells}</div>
    </section>
  `;
}

function renderEpistemic(
  bundle: ResolvedBundle,
  epistemic: EpistemicProfile,
  locale: AtlasLocale,
): string {
  const strings = getStrings(locale);
  const status = epistemic.status;
  const cls = `badge-${status.toLowerCase()}`;

  if (status === "SYNONYM_DEPRECATED") {
    return `
      <section class="rail-section">
        <div class="section-heading">
          <h3 class="section-title">${esc(strings.epistemicTitle)}</h3>
          <span class="badge ${cls}">${esc(status)}</span>
        </div>
        <p class="dossier-summary">${esc(epistemic.reason)}</p>
      </section>
    `;
  }

  const pct = Math.round(epistemic.confidence * 100);
  const gapHtml =
    status === "INCERTAE_SEDIS"
      ? `<div class="gap-callout"><strong>${esc(strings.bandwidthGap)}</strong> ${esc(epistemic.sensory_bandwidth_gap)}</div>`
      : "";

  const predictionsHtml =
    status === "HYPOTHETICAL" || status === "INCERTAE_SEDIS"
      ? `
        <div style="margin-top: 0.65rem;">
          <span class="field-label">${esc(strings.falsifiablePredictions)}</span>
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
          <span class="field-label">${esc(strings.evidenceRecordsLabel)}</span>
          ${evidenceRecords
            .map(
              (ev) => `
              <button
                class="evidence-item evidence-item-btn"
                data-evidence-id="${esc(ev.id)}"
                type="button"
              >
                <span class="evidence-title">${esc(ev.title)}</span>
                <span class="evidence-meta">${esc(ev.id)} · ${esc(ev.source_kind)}${ev.culture_or_region ? ` · ${esc(ev.culture_or_region)}` : ""}</span>
                <p class="evidence-summary">${esc(ev.summary)}</p>
                <span class="evidence-click-hint">${esc(strings.evidenceClickHint)}</span>
              </button>
            `,
            )
            .join("")}
        </div>
      `
      : "";

  return `
    <section class="rail-section">
      <div class="section-heading">
        <h3 class="section-title">${esc(strings.epistemicTitle)}</h3>
        <span class="badge ${cls}">${esc(status)}</span>
      </div>
      <div class="resolution-row">
        <span class="resolution-label">${esc(strings.confidenceLabel)}</span>
        <span class="mono" style="color: var(--gold);">${pct}%</span>
      </div>
      <div class="confidence-bar"><div class="confidence-fill" style="width: ${pct}%;"></div></div>
      ${gapHtml}
      ${predictionsHtml}
      ${evidenceHtml}
    </section>
  `;
}

function renderGuilds(
  bundle: ResolvedBundle,
  guildIds: string[],
  locale: AtlasLocale,
): string {
  if (guildIds.length === 0) {
    return "";
  }
  const strings = getStrings(locale);
  const tags = guildIds
    .map((id) => {
      const guild = bundle.guilds.find((g) => g.id === id);
      const label = guild
        ? formatEntityPrimary(guild.label, guild.label_zh, locale)
        : id;
      return `<span class="badge badge-partially_mapped" title="${esc(guild?.description ?? "")}">${esc(label)}</span>`;
    })
    .join("");
  return `
    <section class="rail-section">
      <div class="section-heading">
        <h3 class="section-title">${esc(strings.guildsLabel)}</h3>
        <span class="section-kicker">L3</span>
      </div>
      <div class="chip-list">${tags}</div>
    </section>
  `;
}

function renderVernacularRefs(
  bundle: ResolvedBundle,
  entityId: string,
  locale: AtlasLocale,
): string {
  const hits = bundle.vernaculars.filter((v) =>
    v.mappings.some((m) => m.target.target_id === entityId),
  );
  if (hits.length === 0) {
    return "";
  }
  const strings = getStrings(locale);
  return `
    <section class="rail-section">
      <div class="section-heading">
        <h3 class="section-title">${esc(strings.mappedVernaculars)}</h3>
        <span class="section-kicker">L4</span>
      </div>
      <div style="display: grid; gap: 0.4rem;">
        ${hits
          .map(
            (v) => `
            <div class="resolution-row">
              <button class="ref-link" data-vernacular-id="${esc(v.id)}" type="button" style="font-size: 0.8rem; text-align: left;">${esc(v.term)}</button>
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
  locale: AtlasLocale,
): string {
  const strings = getStrings(locale);
  const sub = bundle.substrates.find((s) => s.code === substrateCode);
  const env = bundle.environments.find((e) => e.code === envCode);
  const subLabel = sub ? (locale === "en" ? sub.code : sub.label_zh) : substrateCode;
  const envLabel = env ? (locale === "en" ? env.code : env.label_zh) : envCode;
  return `
    <section class="rail-section">
      <div class="section-heading">
        <h3 class="section-title">${esc(strings.physicalContext)}</h3>
        <span class="section-kicker">L0</span>
      </div>
      <dl class="kv-list">
        <div class="kv-item">
          <dt>${esc(strings.substrateField)} · ${esc(substrateCode)}</dt>
          <dd>${sub ? `${esc(subLabel)} — ${esc(sub.description)}` : esc(substrateCode)}</dd>
        </div>
        <div class="kv-item">
          <dt>${esc(strings.environmentField)} · ${esc(envCode)}</dt>
          <dd>${env ? `${esc(envLabel)} — ${esc(env.description)}` : esc(envCode)}</dd>
        </div>
      </dl>
    </section>
  `;
}

function renderCitationEntityGroup(
  title: string,
  kicker: string,
  refs: EvidenceEntityRef[],
  bundle: ResolvedBundle,
  locale: AtlasLocale,
): string {
  if (refs.length === 0) {
    return "";
  }
  const rows = refs
    .map((ref) => {
      if (ref.kind === "agent") {
        const agent = bundle.agents.find((a) => a.id === ref.id);
        const originLink = agent?.origin_clade_id
          ? `<button class="ref-link mono" data-ref-id="${esc(agent.origin_clade_id)}" type="button">${esc(agent.origin_clade_id)}</button>`
          : "";
        return `
          <div class="evidence-citation-row">
            <span class="evidence-citation-label">${esc(formatEntityPair(ref.name, ref.nameZh, locale))}</span>
            <span class="mono evidence-citation-id">${esc(ref.id)}${originLink ? ` · ${originLink}` : ""}</span>
          </div>
        `;
      }
      return `
        <button class="evidence-citation-row evidence-citation-btn" data-ref-id="${esc(ref.id)}" type="button">
          <span class="evidence-citation-label">${esc(formatEntityPair(ref.name, ref.nameZh, locale))}</span>
          <span class="mono evidence-citation-id">${esc(ref.id)} · ${esc(ref.kind.toUpperCase())}</span>
        </button>
      `;
    })
    .join("");
  return `
    <section class="rail-section evidence-citation-group">
      <div class="section-heading">
        <h3 class="section-title">${esc(title)}</h3>
        <span class="section-kicker">${esc(kicker)} · ${refs.length}</span>
      </div>
      <div class="evidence-citation-list">${rows}</div>
    </section>
  `;
}

function renderEvidenceDossier(
  entry: EvidenceCitationBundle,
  bundle: ResolvedBundle,
  locale: AtlasLocale,
): string {
  const strings = getStrings(locale);
  const ev = entry.record;
  const l1Nodes = [...entry.roots, ...entry.clades];
  const l2Entities = [
    ...entry.composites,
    ...entry.agents,
    ...entry.conditions,
    ...entry.appendices,
  ];
  const focusDisabled = entry.graphNodeIds.length === 0 ? "disabled" : "";

  const vernHtml =
    entry.vernacularMappings.length > 0
      ? `
        <section class="rail-section evidence-citation-group">
          <div class="section-heading">
            <h3 class="section-title">${esc(strings.evidenceVernaculars)}</h3>
            <span class="section-kicker">L4 · ${entry.vernacularMappings.length}</span>
          </div>
          <div class="evidence-citation-list">
            ${entry.vernacularMappings
              .map(
                (m) => `
                <div class="evidence-citation-row">
                  <button class="ref-link" data-vernacular-id="${esc(m.vernacularId)}" type="button" style="text-align: left; font-weight: 600;">${esc(m.term)}</button>
                  <span class="mono evidence-citation-id">${esc(m.eraLabel)} → <button class="ref-link mono" data-ref-id="${esc(m.targetId)}" type="button">${esc(entityDisplayName(bundle, m.targetId, locale))}</button></span>
                </div>
              `,
              )
              .join("")}
          </div>
        </section>
      `
      : "";

  const emptyHint =
    entry.totalCitations === 0
      ? `<section class="rail-section"><p class="mrca-hint">${esc(strings.evidenceNoCitations)}</p></section>`
      : "";

  return `
    <div class="dossier-head">
      <div class="dossier-meta">
        <span class="dossier-kind">${esc(strings.evidenceDossierKind)}</span>
        <span class="dossier-id">${esc(ev.id)}</span>
      </div>
      <h2 class="dossier-title">${esc(ev.title)}</h2>
      <div style="margin-top: 0.45rem; display: flex; flex-wrap: wrap; gap: 0.35rem; align-items: center;">
        <span class="evidence-count-pill">${esc(strings.evidenceTotalBadge(entry.totalCitations))}</span>
        <span class="badge badge-partially_mapped">${esc(ev.source_kind)}</span>
      </div>
      <p class="dossier-summary">${esc(ev.summary)}</p>
      <div class="dossier-actions">
        <button class="btn btn-block dossier-locate-btn" id="btn-focus-evidence-nodes" type="button" ${focusDisabled}>
          ${esc(strings.evidenceFocusAll)} (${entry.graphNodeIds.length})
        </button>
      </div>
    </div>
    <section class="rail-section">
      <dl class="kv-list">
        <div class="kv-item"><dt>${esc(strings.evidenceSourceKind)}</dt><dd class="mono">${esc(ev.source_kind)}</dd></div>
        ${
          ev.culture_or_region
            ? `<div class="kv-item"><dt>${esc(strings.evidenceRegion)}</dt><dd>${esc(ev.culture_or_region)}</dd></div>`
            : ""
        }
        ${
          ev.citation
            ? `<div class="kv-item"><dt>${esc(strings.evidenceCitation)}</dt><dd>${esc(ev.citation)}</dd></div>`
            : ""
        }
      </dl>
    </section>
    ${emptyHint}
    ${renderCitationEntityGroup(strings.evidenceL1Nodes, "L1", l1Nodes, bundle, locale)}
    ${renderCitationEntityGroup(strings.evidenceL1Edges, "L1 EDGE", entry.edges, bundle, locale)}
    ${renderCitationEntityGroup(strings.evidenceL2Entities, "L2", l2Entities, bundle, locale)}
    ${vernHtml}
  `;
}

function renderEmpty(bundle: ResolvedBundle, locale: AtlasLocale): string {
  const strings = getStrings(locale);
  const shortcutsHtml = strings.shortcuts
    .map(
      (sc) => `
      <button class="shortcut-btn" data-shortcut="${esc(sc.key)}" id="shortcut-${esc(sc.key)}" type="button">
        <span class="shortcut-title">${esc(sc.title)}</span>
        <span class="shortcut-desc">${esc(sc.desc)}</span>
      </button>
    `,
    )
    .join("");

  return `
    <div class="inspector-empty">
      <h2 class="section-title" style="font-size: 1.2rem;">${esc(strings.inspectorTitle)}</h2>
      <p class="inspector-lead">${strings.inspectorLead}</p>
      <div class="shortcut-list">${shortcutsHtml}</div>
      <div class="stats-strip stats-strip-compact">
        <div class="stat-cell"><strong>${bundle.roots.length}</strong><span>${esc(strings.statRoots)}</span></div>
        <div class="stat-cell"><strong>${bundle.clades.length}</strong><span>${esc(strings.statClades)}</span></div>
        <div class="stat-cell"><strong>${bundle.edges.length}</strong><span>${esc(strings.statEdges)}</span></div>
        <div class="stat-cell"><strong>${bundle.composites.length + bundle.conditions.length + bundle.appendices.length}</strong><span>${esc(strings.statL2)}</span></div>
        <div class="stat-cell"><strong>${bundle.guilds.length}</strong><span>${esc(strings.statGuilds)}</span></div>
        <div class="stat-cell"><strong>${bundle.evidence.length}</strong><span>${esc(strings.statEvidence)}</span></div>
        <div class="stat-cell"><strong>${bundle.vernaculars.length}</strong><span>${esc(strings.statTerms)}</span></div>
      </div>
    </div>
  `;
}

export function renderInspector(
  container: HTMLElement,
  ctx: InspectorContext,
  callbacks: InspectorCallbacks,
): void {
  const { bundle, selectedId, selectedKind, mrcaSelection, wasmReady, locale, evidenceIndex } =
    ctx;
  const strings = getStrings(locale);

  if (!selectedId || selectedKind === "empty") {
    container.innerHTML = renderEmpty(bundle, locale);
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

  if (selectedKind === "evidence") {
    const entry = evidenceIndex.get(selectedId);
    if (entry) {
      html = renderEvidenceDossier(entry, bundle, locale);
    }
  } else if (selectedKind === "edge") {
    const edge = bundle.edges.find((e) => e.id === selectedId);
    if (edge) {
      const isBackbone =
        edge.edge_type === "VERTICAL_DESCENT" ||
        edge.edge_type === "HYBRID_ORIGIN" ||
        edge.edge_type === "MEMETIC_BRANCH";
      html = `
        <div class="dossier-head">
          <div class="dossier-meta">
            <span class="dossier-kind">L1 Edge · ${esc(isBackbone ? strings.edgeBackbone : strings.edgeReticulate)}</span>
            <span class="dossier-id">${esc(edge.id)}</span>
          </div>
          <h2 class="dossier-title">${esc(edge.edge_type)}</h2>
          <dl class="kv-list" style="margin-top: 0.7rem;">
            <div class="kv-item">
              <dt>${esc(strings.edgeSourceField)} (${esc(edge.source.source_type)})</dt>
              <dd><button class="ref-link" data-ref-id="${esc(edge.source.source_id)}" type="button">${esc(entityDisplayName(bundle, edge.source.source_id, locale))}</button></dd>
            </div>
            <div class="kv-item">
              <dt>${esc(strings.edgeTargetField)}</dt>
              <dd><button class="ref-link" data-ref-id="${esc(edge.target_id)}" type="button">${esc(entityDisplayName(bundle, edge.target_id, locale))}</button></dd>
            </div>
            ${
              edge.weight !== null
                ? `<div class="kv-item"><dt>${esc(strings.edgeWeightField)}</dt><dd class="mono">${edge.weight}</dd></div>`
                : ""
            }
          </dl>
        </div>
        ${renderEpistemic(bundle, edge.epistemic, locale)}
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
          ? `<button class="ref-link" data-ref-id="${esc(root.origin.creator_ref.entity_id)}" type="button">${esc(entityDisplayName(bundle, root.origin.creator_ref.entity_id, locale))}</button>`
          : esc(strings.nonEngineered);
      const hostsHtml =
        root.host_ecology_refs.length > 0
          ? `<div class="kv-item"><dt>${esc(strings.hostEcologyField)}</dt><dd>${root.host_ecology_refs.map((id) => `<button class="ref-link" data-ref-id="${esc(id)}" type="button">${esc(entityDisplayName(bundle, id, locale))}</button>`).join(", ")}</dd></div>`
          : "";
      const sub = formatEntitySecondary(root.name, root.name_zh, locale);
      html = `
        <div class="dossier-head">
          <div class="dossier-meta">
            <span class="dossier-kind">L1 OriginRoot</span>
            <span class="dossier-id">${esc(root.id)}</span>
          </div>
          <h2 class="dossier-title">${esc(formatEntityPrimary(root.name, root.name_zh, locale))}</h2>
          ${sub ? `<p class="dossier-subtitle">${esc(sub)}</p>` : ""}
          <p class="dossier-summary">${esc(root.summary)}</p>
          <div class="dossier-actions">
            <button class="btn btn-block dossier-locate-btn" id="btn-focus-entity" type="button">${esc(strings.locateOnGraph)}</button>
          </div>
        </div>
        <section class="rail-section">
          <dl class="kv-list">
            <div class="kv-item"><dt>${esc(strings.originClassField)}</dt><dd class="mono">${esc(root.origin.origin_class)}</dd></div>
            <div class="kv-item"><dt>${esc(strings.creatorRefField)}</dt><dd>${originInfo}</dd></div>
            ${hostsHtml}
          </dl>
        </section>
        ${renderSubstrateAndEnv(bundle, root.primary_substrate, root.native_environment, locale)}
        ${renderEpistemic(bundle, root.epistemic, locale)}
      `;
    } else if (clade) {
      const inMrca = mrcaSelection.has(clade.id);
      const sub = formatEntitySecondary(clade.name, clade.name_zh, locale);
      html = `
        <div class="dossier-head">
          <div class="dossier-meta">
            <span class="dossier-kind">L1 CladeNode</span>
            <span class="dossier-id">${esc(clade.id)}</span>
          </div>
          <h2 class="dossier-title">${esc(formatEntityPrimary(clade.name, clade.name_zh, locale))}</h2>
          ${sub ? `<p class="dossier-subtitle">${esc(sub)}</p>` : ""}
          <p class="dossier-summary">${esc(clade.summary)}</p>
          <div class="dossier-actions">
            <button class="btn btn-block dossier-locate-btn" id="btn-focus-entity" type="button">${esc(strings.locateOnGraph)}</button>
            <button class="btn btn-block" id="btn-trace-lineage" type="button" ${wasmReady ? "" : "disabled"}>
              ${esc(strings.traceLineage)}
            </button>
            <button class="btn btn-block ${inMrca ? "active" : ""}" id="btn-toggle-mrca" type="button">
              ${esc(inMrca ? strings.removeMrca : strings.addMrca)}
            </button>
          </div>
        </div>
        <section class="rail-section">
          <dl class="kv-list">
            <div class="kv-item">
              <dt>${esc(strings.originRootField)}</dt>
              <dd><button class="ref-link" data-ref-id="${esc(clade.root_id)}" type="button">${esc(entityDisplayName(bundle, clade.root_id, locale))}</button></dd>
            </div>
          </dl>
        </section>
        ${renderSubstrateAndEnv(bundle, clade.substrate, clade.environment, locale)}
        ${renderLifeCriteria(clade.life_criteria, locale)}
        ${renderGuilds(bundle, clade.guild_ids, locale)}
        ${renderVernacularRefs(bundle, clade.id, locale)}
        ${renderEpistemic(bundle, clade.epistemic, locale)}
      `;
    } else if (composite) {
      const sub = formatEntitySecondary(composite.name, composite.name_zh, locale);
      html = `
        <div class="dossier-head">
          <div class="dossier-meta">
            <span class="dossier-kind">L2 Composite · ${esc(composite.kind)}</span>
            <span class="dossier-id">${esc(composite.id)}</span>
          </div>
          <h2 class="dossier-title">${esc(formatEntityPrimary(composite.name, composite.name_zh, locale))}</h2>
          ${sub ? `<p class="dossier-subtitle">${esc(sub)}</p>` : ""}
          <p class="dossier-summary">${esc(composite.summary)}</p>
          <div class="dossier-actions">
            <button class="btn btn-block dossier-locate-btn" id="btn-focus-entity" type="button">${esc(strings.locateOnGraph)}</button>
          </div>
        </div>
        <section class="rail-section">
          <div class="section-heading">
            <h3 class="section-title">${esc(strings.componentsTitle)}</h3>
            <span class="section-kicker">MIN 2</span>
          </div>
          <dl class="kv-list">
            ${composite.components
              .map(
                (comp) => `
                <div class="kv-item">
                  <dt>${esc(comp.entity.component_type)} · ${esc(comp.status)}</dt>
                  <dd><button class="ref-link" data-ref-id="${esc(comp.entity.component_id)}" type="button">${esc(entityDisplayName(bundle, comp.entity.component_id, locale))}</button> — ${esc(comp.role)}</dd>
                </div>
              `,
              )
              .join("")}
          </dl>
        </section>
        ${renderGuilds(bundle, composite.guild_ids, locale)}
        ${renderVernacularRefs(bundle, composite.id, locale)}
        ${renderEpistemic(bundle, composite.epistemic, locale)}
      `;
    } else if (condition) {
      const kind = condition.kind;
      const agentHtml =
        kind.condition_type === "AGENT_INDUCED_STATE"
          ? `<div class="kv-item"><dt>${esc(strings.causalAgentField)}</dt><dd>${esc(entityDisplayName(bundle, kind.causal_agent_id, locale))} <span class="mono" style="color: var(--sage-dim);">(${esc(kind.causal_agent_id)})</span></dd></div>`
          : "";
      const triggerHtml =
        kind.condition_type === "PHENOTYPIC_PLASTICITY"
          ? `<div class="kv-item"><dt>${esc(strings.triggerField)}</dt><dd>${esc(kind.trigger)}</dd></div>`
          : "";
      const sub = formatEntitySecondary(condition.name, condition.name_zh, locale);
      html = `
        <div class="dossier-head">
          <div class="dossier-meta">
            <span class="dossier-kind">L2 ConditionOverlay</span>
            <span class="dossier-id">${esc(condition.id)}</span>
          </div>
          <h2 class="dossier-title">${esc(formatEntityPrimary(condition.name, condition.name_zh, locale))}</h2>
          ${sub ? `<p class="dossier-subtitle">${esc(sub)}</p>` : ""}
          <p class="dossier-summary">${esc(condition.summary)}</p>
          <div class="dossier-actions">
            <button class="btn btn-block dossier-locate-btn" id="btn-focus-entity" type="button">${esc(strings.locateOnGraph)}</button>
          </div>
        </div>
        <section class="rail-section">
          <dl class="kv-list">
            <div class="kv-item"><dt>${esc(strings.conditionTypeField)}</dt><dd class="mono">${esc(kind.condition_type)}</dd></div>
            ${agentHtml}
            ${triggerHtml}
            <div class="kv-item">
              <dt>${esc(strings.eligibleHostsField)}</dt>
              <dd>${kind.eligible_host_clade_ids.map((id) => `<button class="ref-link" data-ref-id="${esc(id)}" type="button">${esc(entityDisplayName(bundle, id, locale))}</button>`).join(", ")}</dd>
            </div>
          </dl>
        </section>
        ${renderGuilds(bundle, condition.guild_ids, locale)}
        ${renderVernacularRefs(bundle, condition.id, locale)}
        ${renderEpistemic(bundle, condition.epistemic, locale)}
      `;
    } else if (appendix) {
      const sub = formatEntitySecondary(appendix.name, appendix.name_zh, locale);
      html = `
        <div class="dossier-head">
          <div class="dossier-meta">
            <span class="dossier-kind">L2 AppendixRecord</span>
            <span class="dossier-id">${esc(appendix.id)}</span>
          </div>
          <h2 class="dossier-title">${esc(formatEntityPrimary(appendix.name, appendix.name_zh, locale))}</h2>
          ${sub ? `<p class="dossier-subtitle">${esc(sub)}</p>` : ""}
          <p class="dossier-summary">${esc(appendix.summary)}</p>
          <div class="dossier-actions">
            <button class="btn btn-block dossier-locate-btn" id="btn-focus-entity" type="button">${esc(strings.locateOnGraph)}</button>
          </div>
        </div>
        <section class="rail-section">
          <dl class="kv-list">
            <div class="kv-item"><dt>${esc(strings.categoryField)}</dt><dd class="mono">${esc(appendix.category)}</dd></div>
            ${
              appendix.derived_from_clade_id
                ? `<div class="kv-item"><dt>${esc(strings.derivedFromField)}</dt><dd><button class="ref-link" data-ref-id="${esc(appendix.derived_from_clade_id)}" type="button">${esc(entityDisplayName(bundle, appendix.derived_from_clade_id, locale))}</button></dd></div>`
                : ""
            }
          </dl>
        </section>
        ${renderSubstrateAndEnv(bundle, appendix.substrate, appendix.environment, locale)}
        ${renderLifeCriteria(appendix.life_criteria, locale)}
        ${renderVernacularRefs(bundle, appendix.id, locale)}
        ${renderEpistemic(bundle, appendix.epistemic, locale)}
      `;
    }
  }

  container.innerHTML = html || renderEmpty(bundle, locale);

  container.querySelectorAll<HTMLButtonElement>("[data-ref-id]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const refId = btn.dataset.refId;
      if (refId) {
        callbacks.onSelectEntity(refId);
      }
    });
  });

  container.querySelectorAll<HTMLButtonElement>("[data-evidence-id]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const evId = btn.dataset.evidenceId;
      if (evId) {
        callbacks.onSelectEvidence(evId);
      }
    });
  });

  container.querySelectorAll<HTMLButtonElement>("[data-vernacular-id]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const vId = btn.dataset.vernacularId;
      if (vId) {
        callbacks.onSelectVernacular(vId);
      }
    });
  });

  const focusBtn = container.querySelector<HTMLButtonElement>("#btn-focus-entity");
  if (focusBtn && selectedId) {
    focusBtn.addEventListener("click", () => callbacks.onFocusEntity(selectedId));
  }

  const focusEvidenceBtn = container.querySelector<HTMLButtonElement>(
    "#btn-focus-evidence-nodes",
  );
  if (focusEvidenceBtn && selectedKind === "evidence" && selectedId) {
    const entry = evidenceIndex.get(selectedId);
    if (entry && entry.graphNodeIds.length > 0) {
      focusEvidenceBtn.addEventListener("click", () =>
        callbacks.onFocusMultiple(entry.graphNodeIds),
      );
    }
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
