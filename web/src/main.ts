import "./styles/atlas.css";
import type { PhylogeneticGrade } from "./generated/PhylogeneticGrade";
import type { ResolvedBundle } from "./generated/ResolvedBundle";
import { ForestView } from "./graph/forestView";
import { renderInspector } from "./ui/inspector";
import {
  buildPermalinkUrl,
  copyTextToClipboard,
  parsePermalinkState,
  syncBrowserUrl,
} from "./ui/permalink";
import { mountPlayground } from "./ui/playground";
import {
  buildSearchIndex,
  searchAtlasIndex,
  type SearchEntry,
} from "./ui/search";
import {
  createAtlasFromBundle,
  loadWasmAtlas,
  type WasmAtlasHandle,
} from "./wasm";

interface AtlasState {
  canonicalBundle: ResolvedBundle;
  canonicalAtlas: WasmAtlasHandle | null;
  bundle: ResolvedBundle;
  atlas: WasmAtlasHandle | null;
  isSandboxPreview: boolean;
  sandboxSummary: string;
  showReticulate: boolean;
  showL2: boolean;
  selectedId: string | null;
  selectedKind: "node" | "edge" | "empty";
  vernacularId: string;
  eraMode: "all" | "year";
  year: number;
  substrateFilter: string;
  guildFilter: string;
  mrcaSelection: Set<string>;
  tracedAncestors: Set<string>;
}

function esc(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function formatYear(year: number): string {
  return year < 0 ? `${Math.abs(year)} BCE` : `${year} CE`;
}

function isL2Entity(bundle: ResolvedBundle, id: string): boolean {
  return (
    bundle.composites.some((c) => c.id === id) ||
    bundle.conditions.some((c) => c.id === id) ||
    bundle.appendices.some((a) => a.id === id)
  );
}

function gradeBadgeClass(grade: PhylogeneticGrade): string {
  return `badge badge-${grade.toLowerCase()}`;
}

function targetDisplay(bundle: ResolvedBundle, id: string): string {
  const clade = bundle.clades.find((c) => c.id === id);
  if (clade) {
    return clade.name_zh ?? clade.name;
  }
  const composite = bundle.composites.find((c) => c.id === id);
  if (composite) {
    return composite.name_zh ?? composite.name;
  }
  const condition = bundle.conditions.find((c) => c.id === id);
  if (condition) {
    return condition.name_zh ?? condition.name;
  }
  const appendix = bundle.appendices.find((a) => a.id === id);
  if (appendix) {
    return appendix.name_zh ?? appendix.name;
  }
  return id;
}

function mountShell(app: HTMLElement): void {
  app.innerHTML = `
    <header class="atlas-header">
      <div class="brand">
        <img class="brand-emblem" src="./emblem.jpg" alt="Forest of Origins Botanical Crest" />
        <div class="brand-copy">
          <h1 class="brand-title">《起源之林》 Forest of Origins</h1>
          <p class="brand-subtitle">Universal Naturalist Taxonomy &amp; Ontology Atlas · FOO-Spec</p>
        </div>
      </div>
      <div class="header-controls">
        <span class="engine-status" id="wasm-status">Wasm: loading…</span>
        <button class="btn active" id="toggle-reticulate" type="button">Reticulate Overlay</button>
        <button class="btn active" id="toggle-l2" type="button">L2 Layer</button>
        <button class="btn" id="btn-fit-forest" type="button">Fit Forest</button>
        <span class="header-divider" aria-hidden="true"></span>
        <button class="btn" id="btn-open-playground" type="button">Sandbox</button>
        <button class="btn" id="btn-copy-link" type="button">Copy Link</button>
        <div class="export-group" role="group" aria-label="Export graph">
          <button class="btn export-btn" id="btn-export-png" type="button">PNG</button>
          <button class="btn export-btn" id="btn-export-svg" type="button">SVG</button>
        </div>
      </div>
    </header>
    <div class="workbench">
      <aside class="rail rail-left" id="controls-rail">
        <section class="rail-section">
          <div class="section-heading">
            <h2 class="section-title">Atlas Search</h2>
            <span class="section-kicker">/ · CTRL+K</span>
          </div>
          <div class="search-box">
            <input
              class="search-input"
              id="atlas-search-input"
              type="search"
              placeholder="搜尋中/英名稱、ID、俗名、基底…"
              autocomplete="off"
              aria-label="Search atlas entities, vernaculars, guilds, and substrates"
            />
            <button
              class="search-clear"
              id="atlas-search-clear"
              type="button"
              aria-label="Clear search"
              hidden
            >×</button>
          </div>
          <div id="atlas-search-results"></div>
        </section>

        <section class="rail-section">
          <div class="section-heading">
            <h2 class="section-title">Vernacular &amp; Era Slicer</h2>
            <span class="section-kicker">L4 · WASM</span>
          </div>
          <label class="field-label" for="vernacular-select">Cross-Cultural Term</label>
          <select class="select-input" id="vernacular-select"></select>
          <div class="era-mode-row">
            <button class="btn active" id="btn-era-all" type="button">All Eras</button>
            <button class="btn" id="btn-era-year" type="button">Year Slice</button>
          </div>
          <div class="slider-block" id="year-controls">
            <div class="slider-header">
              <span class="resolution-label">Historical Year</span>
              <span class="year-readout" id="year-readout">All Eras</span>
            </div>
            <input
              class="year-slider"
              id="year-slider"
              type="range"
              min="-2000"
              max="2026"
              step="1"
              value="600"
              disabled
            />
            <div class="preset-row">
              <button class="btn preset-btn" data-year="-1000" id="preset-1000bce" type="button">1000 BCE</button>
              <button class="btn preset-btn" data-year="600" id="preset-600" type="button">600 CE</button>
              <button class="btn preset-btn" data-year="1400" id="preset-1400" type="button">1400 CE</button>
              <button class="btn preset-btn" data-year="2026" id="preset-2026" type="button">2026 CE</button>
            </div>
          </div>
          <div id="vernacular-readout"></div>
        </section>

        <section class="rail-section">
          <div class="section-heading">
            <h2 class="section-title">Physical Substrate</h2>
            <span class="section-kicker">L0 · AX-02</span>
          </div>
          <div class="chip-list" id="substrate-filters"></div>
        </section>

        <section class="rail-section">
          <div class="section-heading">
            <h2 class="section-title">Ecological Guild</h2>
            <span class="section-kicker">L3 · AX-07</span>
          </div>
          <div class="chip-list" id="guild-filters"></div>
        </section>

        <section class="rail-section">
          <div class="section-heading">
            <h2 class="section-title">Custom MRCA Calculator</h2>
            <button class="btn btn-subtle" id="btn-clear-mrca" type="button">Clear</button>
          </div>
          <div id="mrca-panel"></div>
        </section>
      </aside>

      <main class="stage">
        <div class="sandbox-banner" id="sandbox-banner" hidden>
          <div class="sandbox-banner-copy">
            <span class="badge badge-hypothetical">SANDBOX PREVIEW</span>
            <span id="sandbox-banner-text">Previewing local draft bundle</span>
          </div>
          <div class="sandbox-banner-actions">
            <button class="btn btn-subtle" id="btn-banner-edit-sandbox" type="button">Open Sandbox</button>
            <button class="btn" id="btn-reset-canonical" type="button">Reset to Canonical</button>
          </div>
        </div>
        <div id="forest-canvas" aria-label="Interactive phylogenetic forest graph"></div>
        <div class="stage-legend">
          <span class="legend-item"><span class="swatch swatch-root"></span>OriginRoot (L1)</span>
          <span class="legend-item"><span class="swatch swatch-clade"></span>CladeNode (L1)</span>
          <span class="legend-item"><span class="swatch swatch-composite"></span>Composite (L2)</span>
          <span class="legend-item"><span class="swatch swatch-condition"></span>Condition (L2)</span>
          <span class="legend-item"><span class="swatch swatch-appendix"></span>Appendix (L2)</span>
          <span class="legend-item"><span class="line-swatch line-backbone"></span>Backbone</span>
          <span class="legend-item"><span class="line-swatch line-reticulate"></span>Reticulate</span>
          <span class="legend-item"><span class="line-swatch line-structural"></span>L2 Link</span>
        </div>
      </main>

      <aside class="rail rail-right" id="specimen-inspector" aria-label="Specimen Inspector"></aside>
    </div>
    <div id="playground-root"></div>
  `;
}

function initAtlas(state: AtlasState): void {
  const canvasEl = document.querySelector<HTMLElement>("#forest-canvas");
  const inspectorEl = document.querySelector<HTMLElement>("#specimen-inspector");
  const wasmBadge = document.querySelector<HTMLElement>("#wasm-status");
  const searchInput = document.querySelector<HTMLInputElement>("#atlas-search-input");
  const searchClear = document.querySelector<HTMLButtonElement>("#atlas-search-clear");
  const searchResultsEl = document.querySelector<HTMLElement>("#atlas-search-results");
  const vernacularSelect = document.querySelector<HTMLSelectElement>("#vernacular-select");
  const btnEraAll = document.querySelector<HTMLButtonElement>("#btn-era-all");
  const btnEraYear = document.querySelector<HTMLButtonElement>("#btn-era-year");
  const yearSlider = document.querySelector<HTMLInputElement>("#year-slider");
  const yearReadout = document.querySelector<HTMLElement>("#year-readout");
  const vernacularReadout = document.querySelector<HTMLElement>("#vernacular-readout");
  const substrateFilters = document.querySelector<HTMLElement>("#substrate-filters");
  const guildFilters = document.querySelector<HTMLElement>("#guild-filters");
  const mrcaPanel = document.querySelector<HTMLElement>("#mrca-panel");
  const btnClearMrca = document.querySelector<HTMLButtonElement>("#btn-clear-mrca");
  const btnReticulate = document.querySelector<HTMLButtonElement>("#toggle-reticulate");
  const btnL2 = document.querySelector<HTMLButtonElement>("#toggle-l2");
  const btnFit = document.querySelector<HTMLButtonElement>("#btn-fit-forest");
  const btnOpenPlayground = document.querySelector<HTMLButtonElement>("#btn-open-playground");
  const btnBannerEditSandbox = document.querySelector<HTMLButtonElement>("#btn-banner-edit-sandbox");
  const btnResetCanonical = document.querySelector<HTMLButtonElement>("#btn-reset-canonical");
  const sandboxBanner = document.querySelector<HTMLElement>("#sandbox-banner");
  const sandboxBannerText = document.querySelector<HTMLElement>("#sandbox-banner-text");
  const btnCopyLink = document.querySelector<HTMLButtonElement>("#btn-copy-link");
  const btnExportPng = document.querySelector<HTMLButtonElement>("#btn-export-png");
  const btnExportSvg = document.querySelector<HTMLButtonElement>("#btn-export-svg");
  const playgroundRoot = document.querySelector<HTMLElement>("#playground-root");

  if (
    !canvasEl ||
    !inspectorEl ||
    !wasmBadge ||
    !searchInput ||
    !searchClear ||
    !searchResultsEl ||
    !vernacularSelect ||
    !btnEraAll ||
    !btnEraYear ||
    !yearSlider ||
    !yearReadout ||
    !vernacularReadout ||
    !substrateFilters ||
    !guildFilters ||
    !mrcaPanel ||
    !btnClearMrca ||
    !btnReticulate ||
    !btnL2 ||
    !btnFit ||
    !btnOpenPlayground ||
    !btnBannerEditSandbox ||
    !btnResetCanonical ||
    !sandboxBanner ||
    !sandboxBannerText ||
    !btnCopyLink ||
    !btnExportPng ||
    !btnExportSvg ||
    !playgroundRoot
  ) {
    return;
  }

  if (state.atlas) {
    wasmBadge.textContent = "Wasm: ready";
    wasmBadge.classList.add("ready");
  } else {
    wasmBadge.textContent = "Wasm: unavailable";
    wasmBadge.classList.add("fallback");
  }

  let searchIndex = buildSearchIndex(state.bundle);
  let activeSearchItems: SearchEntry[] = [];
  let activeSearchIdx = 0;
  const activeSubstrates = new Set<string>();

  function refreshBundleRegistries(): void {
    if (!vernacularSelect) {
      return;
    }
    searchIndex = buildSearchIndex(state.bundle);
    vernacularSelect.innerHTML = [
      `<option value="">— None (Show Full Forest) —</option>`,
      ...state.bundle.vernaculars.map(
        (v) =>
          `<option value="${esc(v.id)}">${esc(v.term)} [${esc(v.computed_phylogenetic_grade)}]</option>`,
      ),
    ].join("");
    activeSubstrates.clear();
    state.bundle.roots.forEach((r) => activeSubstrates.add(r.primary_substrate));
    state.bundle.clades.forEach((c) => activeSubstrates.add(c.substrate));
    state.bundle.appendices.forEach((a) => activeSubstrates.add(a.substrate));
  }

  refreshBundleRegistries();

  const view = new ForestView(canvasEl, state.bundle, (evt) => {
    if (evt.type === "node" && evt.id && evt.shiftKey) {
      const isClade = state.bundle.clades.some((c) => c.id === evt.id);
      if (isClade) {
        toggleMrcaClade(evt.id);
        return;
      }
    }
    state.tracedAncestors.clear();
    state.selectedId = evt.id;
    state.selectedKind = evt.type;
    syncAll();
  });

  function getActiveVernacularTargetIds(
    vernacularId: string,
    yearArg: number | null,
  ): string[] {
    const base = state.bundle.vernaculars.find((v) => v.id === vernacularId);
    if (!base) {
      return [];
    }
    if (state.atlas) {
      return state.atlas.resolveVernacularAtYear(vernacularId, yearArg).active_target_ids;
    }
    const active = new Set<string>();
    base.mappings.forEach((m) => {
      const afterStart =
        yearArg === null || m.era_span.start_year === null || yearArg >= m.era_span.start_year;
      const beforeEnd =
        yearArg === null || m.era_span.end_year === null || yearArg <= m.era_span.end_year;
      if (afterStart && beforeEnd) {
        active.add(m.target.target_id);
      }
    });
    return [...active];
  }

  function getFilterMatchingIds(): Set<string> {
    const ids = new Set<string>();
    state.bundle.clades.forEach((c) => {
      const subOk = !state.substrateFilter || c.substrate === state.substrateFilter;
      const guildOk = !state.guildFilter || c.guild_ids.includes(state.guildFilter);
      if (subOk && guildOk) {
        ids.add(c.id);
      }
    });
    state.bundle.composites.forEach((cp) => {
      const subOk = !state.substrateFilter;
      const guildOk = !state.guildFilter || cp.guild_ids.includes(state.guildFilter);
      if (subOk && guildOk) {
        ids.add(cp.id);
      }
    });
    state.bundle.conditions.forEach((cd) => {
      const subOk = !state.substrateFilter;
      const guildOk = !state.guildFilter || cd.guild_ids.includes(state.guildFilter);
      if (subOk && guildOk) {
        ids.add(cd.id);
      }
    });
    state.bundle.appendices.forEach((ap) => {
      const subOk = !state.substrateFilter || ap.substrate === state.substrateFilter;
      const guildOk = !state.guildFilter;
      if (subOk && guildOk) {
        ids.add(ap.id);
      }
    });
    return ids;
  }

  function renderSearchResults(): void {
    if (!searchInput || !searchClear || !searchResultsEl) {
      return;
    }
    const query = searchInput.value;
    const trimmed = query.trim();
    searchClear.hidden = query.length === 0;

    if (!trimmed) {
      activeSearchItems = [];
      activeSearchIdx = 0;
      searchResultsEl.innerHTML = "";
      return;
    }

    const result = searchAtlasIndex(searchIndex, query, 12);
    activeSearchItems = result.items;
    if (activeSearchIdx >= activeSearchItems.length) {
      activeSearchIdx = 0;
    }

    if (result.total === 0) {
      searchResultsEl.innerHTML = `<p class="search-meta">No matches for "${esc(trimmed)}"</p>`;
      return;
    }

    const metaText =
      result.total > result.items.length
        ? `Showing top ${result.items.length} of ${result.total} matches`
        : `${result.total} match${result.total === 1 ? "" : "es"}`;

    searchResultsEl.innerHTML = `
      <p class="search-meta">${esc(metaText)}</p>
      <ul class="search-results" role="listbox">
        ${result.items
          .map(
            (entry, idx) => `
            <li role="option" aria-selected="${idx === activeSearchIdx}">
              <button
                class="search-item ${idx === activeSearchIdx ? "active" : ""}"
                data-search-idx="${idx}"
                type="button"
              >
                <div class="search-item-head">
                  <span class="search-item-title">${esc(entry.title)}</span>
                  <span class="search-badge search-badge-${esc(entry.kind)}">${esc(entry.badge)}</span>
                </div>
                <span class="search-item-meta">${esc(entry.meta)}</span>
              </button>
            </li>
          `,
          )
          .join("")}
      </ul>
    `;

    searchResultsEl.querySelectorAll<HTMLButtonElement>("[data-search-idx]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const idx = Number(btn.dataset.searchIdx);
        const entry = activeSearchItems[idx];
        if (entry) {
          applySearchEntry(entry);
        }
      });
    });
  }

  function applySearchEntry(entry: SearchEntry): void {
    state.tracedAncestors.clear();
    if (
      entry.kind === "root" ||
      entry.kind === "clade" ||
      entry.kind === "composite" ||
      entry.kind === "condition" ||
      entry.kind === "appendix"
    ) {
      state.vernacularId = "";
      state.substrateFilter = "";
      state.guildFilter = "";
      if (entry.kind === "composite" || entry.kind === "condition" || entry.kind === "appendix") {
        state.showL2 = true;
      }
      state.selectedId = entry.id;
      state.selectedKind = "node";
      syncAll();
      view.focusElement(entry.id);
    } else if (entry.kind === "vernacular") {
      state.substrateFilter = "";
      state.guildFilter = "";
      state.vernacularId = entry.id;
      state.eraMode = "all";
      state.selectedId = null;
      state.selectedKind = "empty";
      const targets = getActiveVernacularTargetIds(entry.id, null);
      if (targets.some((id) => isL2Entity(state.bundle, id))) {
        state.showL2 = true;
      }
      syncAll();
      view.focusElements(targets);
    } else if (entry.kind === "guild") {
      state.vernacularId = "";
      state.substrateFilter = "";
      state.guildFilter = entry.id;
      state.showL2 = true;
      syncAll();
      view.focusElements(getFilterMatchingIds());
    } else if (entry.kind === "substrate") {
      state.vernacularId = "";
      state.guildFilter = "";
      state.substrateFilter = entry.id;
      state.showL2 = true;
      syncAll();
      view.focusElements(getFilterMatchingIds());
    }
  }

  function toggleMrcaClade(cladeId: string): void {
    state.tracedAncestors.clear();
    if (state.mrcaSelection.has(cladeId)) {
      state.mrcaSelection.delete(cladeId);
    } else {
      state.mrcaSelection.add(cladeId);
    }
    syncAll();
  }

  function renderSubstrateChips(): void {
    if (!substrateFilters) {
      return;
    }
    const items = state.bundle.substrates.filter((s) => activeSubstrates.has(s.code));
    substrateFilters.innerHTML = [
      `<button class="chip ${state.substrateFilter === "" ? "active" : ""}" data-substrate="" type="button">All</button>`,
      ...items.map(
        (s) =>
          `<button class="chip chip-mono ${state.substrateFilter === s.code ? "active" : ""}" data-substrate="${esc(s.code)}" title="${esc(s.label_zh)}: ${esc(s.description)}" type="button">${esc(s.code.replace("SUB:", ""))}</button>`,
      ),
    ].join("");
    substrateFilters.querySelectorAll<HTMLButtonElement>("[data-substrate]").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.tracedAncestors.clear();
        state.substrateFilter = btn.dataset.substrate ?? "";
        syncAll();
      });
    });
  }

  function renderGuildChips(): void {
    if (!guildFilters) {
      return;
    }
    guildFilters.innerHTML = [
      `<button class="chip ${state.guildFilter === "" ? "active" : ""}" data-guild="" type="button">All</button>`,
      ...state.bundle.guilds.map(
        (g) =>
          `<button class="chip ${state.guildFilter === g.id ? "active" : ""}" data-guild="${esc(g.id)}" title="${esc(g.description)}" type="button">${esc(g.label_zh ?? g.label)}</button>`,
      ),
    ].join("");
    guildFilters.querySelectorAll<HTMLButtonElement>("[data-guild]").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.tracedAncestors.clear();
        state.guildFilter = btn.dataset.guild ?? "";
        syncAll();
      });
    });
  }

  function computeVernacularHighlight(): { activeIds: Set<string>; mrcaIds: Set<string> } {
    const activeIds = new Set<string>();
    const mrcaIds = new Set<string>();
    if (!vernacularReadout) {
      return { activeIds, mrcaIds };
    }

    if (!state.vernacularId) {
      vernacularReadout.innerHTML = "";
      return { activeIds, mrcaIds };
    }

    const base = state.bundle.vernaculars.find((v) => v.id === state.vernacularId);
    if (!base) {
      vernacularReadout.innerHTML = "";
      return { activeIds, mrcaIds };
    }

    const yearArg = state.eraMode === "year" ? state.year : null;
    let grade: PhylogeneticGrade = base.computed_phylogenetic_grade;
    let mrcaList: string[] = base.mrca_clade_ids;

    if (state.atlas) {
      const res = state.atlas.resolveVernacularAtYear(state.vernacularId, yearArg);
      grade = res.resolved.computed_phylogenetic_grade;
      mrcaList = res.resolved.mrca_clade_ids;
      res.active_target_ids.forEach((id) => activeIds.add(id));
    } else {
      getActiveVernacularTargetIds(state.vernacularId, yearArg).forEach((id) =>
        activeIds.add(id),
      );
    }

    mrcaList.forEach((id) => mrcaIds.add(id));

    const mrcaText =
      mrcaList.length > 0
        ? mrcaList.map((id) => esc(targetDisplay(state.bundle, id))).join(", ")
        : "None (disjoint / non-clade)";

    const mappingHtml = base.mappings
      .map((m) => {
        const isActive = activeIds.has(m.target.target_id);
        return `
          <li class="mapping-item ${isActive ? "active" : "inactive"}">
            <span>${esc(targetDisplay(state.bundle, m.target.target_id))}</span>
            <span class="mono">${esc(m.era_span.label)}</span>
          </li>
        `;
      })
      .join("");

    vernacularReadout.innerHTML = `
      <div class="resolution-box">
        <div class="resolution-row">
          <span class="resolution-label">Computed Grade</span>
          <span class="${gradeBadgeClass(grade)}" id="vernacular-grade-badge">${esc(grade)}</span>
        </div>
        <div class="resolution-mrca">MRCA: ${mrcaText}</div>
        <ul class="mapping-list">${mappingHtml}</ul>
      </div>
    `;

    return { activeIds, mrcaIds };
  }

  function renderMrcaPanel(): { cladeIds: Set<string>; mrcaIds: Set<string> } {
    const cladeIds = new Set(state.mrcaSelection);
    const mrcaIds = new Set<string>();
    if (!mrcaPanel) {
      return { cladeIds, mrcaIds };
    }

    if (cladeIds.size === 0) {
      mrcaPanel.innerHTML = `<p class="mrca-hint">Shift+click any two or more CladeNodes on the graph (or use the Inspector button) to compute their live DAG MRCA via <code>foo-wasm</code>.</p>`;
      return { cladeIds, mrcaIds };
    }

    const tags = [...cladeIds]
      .map(
        (id) =>
          `<button class="chip active" data-remove-mrca="${esc(id)}" type="button">${esc(targetDisplay(state.bundle, id))} ×</button>`,
      )
      .join("");

    let resultHtml = `<p class="mrca-hint">Wasm engine unavailable for custom MRCA calculation.</p>`;
    if (state.atlas) {
      const calc = state.atlas.computeMrcaAndGrade([...cladeIds]);
      calc.mrca_clade_ids.forEach((id) => mrcaIds.add(id));
      const mrcaText =
        calc.mrca_clade_ids.length > 0
          ? calc.mrca_clade_ids.map((id) => esc(targetDisplay(state.bundle, id))).join(", ")
          : "None (cross-root / disjoint)";
      resultHtml = `
        <div class="resolution-box">
          <div class="resolution-row">
            <span class="resolution-label">Custom Grade</span>
            <span class="${gradeBadgeClass(calc.grade)}">${esc(calc.grade)}</span>
          </div>
          <div class="resolution-mrca">MRCA: ${mrcaText}</div>
        </div>
      `;
    }

    mrcaPanel.innerHTML = `<div class="mrca-tags">${tags}</div>${resultHtml}`;
    mrcaPanel.querySelectorAll<HTMLButtonElement>("[data-remove-mrca]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const id = btn.dataset.removeMrca;
        if (id) {
          state.mrcaSelection.delete(id);
          syncAll();
        }
      });
    });

    return { cladeIds, mrcaIds };
  }

  function syncAll(): void {
    if (
      !vernacularSelect ||
      !btnEraAll ||
      !btnEraYear ||
      !yearSlider ||
      !yearReadout ||
      !btnReticulate ||
      !btnL2 ||
      !inspectorEl
    ) {
      return;
    }

    vernacularSelect.value = state.vernacularId;
    btnEraAll.classList.toggle("active", state.eraMode === "all");
    btnEraYear.classList.toggle("active", state.eraMode === "year");
    yearSlider.disabled = state.eraMode === "all";
    yearSlider.value = String(state.year);
    yearReadout.textContent =
      state.eraMode === "all" ? "All Eras" : formatYear(state.year);

    btnReticulate.classList.toggle("active", state.showReticulate);
    btnL2.classList.toggle("active", state.showL2);
    view.setReticulateVisible(state.showReticulate);
    view.setL2Visible(state.showL2);

    renderSubstrateChips();
    renderGuildChips();

    const vHighlight = computeVernacularHighlight();
    const mHighlight = renderMrcaPanel();

    const primaryIds = new Set<string>();
    const mrcaIds = new Set<string>([...vHighlight.mrcaIds, ...mHighlight.mrcaIds]);
    let dimOthers = false;

    if (state.tracedAncestors.size > 0) {
      dimOthers = true;
      state.tracedAncestors.forEach((id) => primaryIds.add(id));
    } else if (state.vernacularId) {
      dimOthers = true;
      vHighlight.activeIds.forEach((id) => primaryIds.add(id));
    } else if (mHighlight.cladeIds.size > 0) {
      dimOthers = true;
      mHighlight.cladeIds.forEach((id) => primaryIds.add(id));
    } else if (state.substrateFilter || state.guildFilter) {
      dimOthers = true;
      getFilterMatchingIds().forEach((id) => primaryIds.add(id));
    }

    view.applyHighlight({
      primaryIds,
      mrcaIds,
      selectedId: state.selectedId,
      dimOthers,
    });

    renderInspector(
      inspectorEl,
      {
        bundle: state.bundle,
        selectedId: state.selectedId,
        selectedKind: state.selectedKind,
        mrcaSelection: state.mrcaSelection,
        wasmReady: Boolean(state.atlas),
      },
      {
        onSelectEntity(id) {
          state.tracedAncestors.clear();
          const isEdge = state.bundle.edges.some((e) => e.id === id);
          if (!isEdge && isL2Entity(state.bundle, id)) {
            state.showL2 = true;
          }
          state.selectedId = id;
          state.selectedKind = isEdge ? "edge" : "node";
          syncAll();
          if (!isEdge) {
            view.focusElement(id);
          }
        },
        onFocusEntity(id) {
          if (isL2Entity(state.bundle, id)) {
            state.showL2 = true;
            syncAll();
          }
          view.focusElement(id);
        },
        onShortcut(key) {
          state.tracedAncestors.clear();
          state.substrateFilter = "";
          state.guildFilter = "";
          if (key === "dragon-600") {
            state.vernacularId = "FOO-VN-000001";
            state.eraMode = "year";
            state.year = 600;
            syncAll();
            view.focusElements(getActiveVernacularTargetIds("FOO-VN-000001", 600));
          } else if (key === "dragon-1400") {
            state.vernacularId = "FOO-VN-000001";
            state.eraMode = "year";
            state.year = 1400;
            syncAll();
            view.focusElements(getActiveVernacularTargetIds("FOO-VN-000001", 1400));
          } else if (key === "fairy-paraphyletic") {
            state.vernacularId = "FOO-VN-000005";
            state.eraMode = "year";
            state.year = 1400;
            syncAll();
            view.focusElements(getActiveVernacularTargetIds("FOO-VN-000005", 1400));
          } else if (key === "deity-ax08") {
            state.vernacularId = "FOO-VN-000006";
            state.eraMode = "year";
            state.year = 2026;
            state.showL2 = true;
            syncAll();
            view.focusElements(getActiveVernacularTargetIds("FOO-VN-000006", 2026));
          } else if (key === "agi") {
            state.vernacularId = "";
            state.showReticulate = true;
            state.selectedId = "FOO-RT-000003";
            state.selectedKind = "node";
            syncAll();
            view.focusElement("FOO-RT-000003");
          } else if (key === "vampire") {
            state.vernacularId = "";
            state.showL2 = true;
            state.selectedId = "FOO-CD-000001";
            state.selectedKind = "node";
            syncAll();
            view.focusElement("FOO-CD-000001");
          } else if (key === "anomaly") {
            state.vernacularId = "";
            state.selectedId = "FOO-CL-000008";
            state.selectedKind = "node";
            syncAll();
            view.focusElement("FOO-CL-000008");
          }
        },
        onTraceLineage(cladeId) {
          if (!state.atlas) {
            return;
          }
          const ancestors = state.atlas.backboneAncestors(cladeId);
          state.tracedAncestors = new Set(ancestors);
          state.vernacularId = "";
          syncAll();
          view.focusElements(ancestors);
        },
        onToggleMrcaClade(cladeId) {
          toggleMrcaClade(cladeId);
        },
      },
    );
    if (sandboxBanner && sandboxBannerText) {
      sandboxBanner.hidden = !state.isSandboxPreview;
      if (state.isSandboxPreview) {
        sandboxBannerText.textContent = state.sandboxSummary;
      }
    }

    if (!state.isSandboxPreview) {
      syncBrowserUrl(state);
    }
  }

  function applySandboxBundle(result: import("./wasm").DraftValidationOk): void {
    const nextBundle = result.bundle;
    const nextAtlas = createAtlasFromBundle(JSON.stringify(nextBundle));
    if (nextAtlas) {
      state.atlas = nextAtlas;
    }
    state.bundle = nextBundle;
    state.isSandboxPreview = true;
    const nonZero = Object.entries(result.draft_counts).filter(([, c]) => c > 0);
    state.sandboxSummary =
      nonZero.length > 0
        ? `Draft applied (${result.format_used.toUpperCase()}): ${nonZero.map(([k, c]) => `${k} +${c}`).join(", ")}`
        : `Draft preview active (${result.format_used.toUpperCase()})`;

    state.tracedAncestors.clear();
    state.mrcaSelection.clear();
    state.substrateFilter = "";
    state.guildFilter = "";
    state.vernacularId = "";
    state.eraMode = "all";
    state.selectedId = null;
    state.selectedKind = "empty";

    const firstNodeId = result.draft_entity_ids.find((id) =>
      nextBundle.roots.some((r) => r.id === id) ||
      nextBundle.clades.some((c) => c.id === id) ||
      nextBundle.composites.some((c) => c.id === id) ||
      nextBundle.conditions.some((c) => c.id === id) ||
      nextBundle.appendices.some((a) => a.id === id),
    );
    if (firstNodeId) {
      if (isL2Entity(nextBundle, firstNodeId)) {
        state.showL2 = true;
      }
      state.selectedId = firstNodeId;
      state.selectedKind = "node";
    }

    refreshBundleRegistries();
    view.setBundle(state.bundle);
    renderSearchResults();
    syncAll();
    if (firstNodeId) {
      view.focusElement(firstNodeId);
    }
  }

  function resetToCanonicalBundle(): void {
    state.bundle = state.canonicalBundle;
    state.atlas = state.canonicalAtlas;
    state.isSandboxPreview = false;
    state.sandboxSummary = "";
    state.tracedAncestors.clear();
    state.mrcaSelection.clear();
    state.substrateFilter = "";
    state.guildFilter = "";
    state.vernacularId = "";
    state.eraMode = "all";
    state.selectedId = null;
    state.selectedKind = "empty";

    refreshBundleRegistries();
    view.setBundle(state.bundle);
    renderSearchResults();
    syncAll();
    requestAnimationFrame(() => view.fit());
  }

  const playground = mountPlayground(playgroundRoot, {
    onValidate(source, format, mergeWithBase) {
      if (!state.canonicalAtlas) {
        return null;
      }
      return state.canonicalAtlas.validateDraft(source, format, mergeWithBase);
    },
    onApplyBundle(result) {
      applySandboxBundle(result);
    },
  });

  // Wire search input and keyboard shortcuts.
  searchInput.addEventListener("input", () => {
    activeSearchIdx = 0;
    renderSearchResults();
  });

  searchInput.addEventListener("keydown", (evt) => {
    if (evt.key === "ArrowDown") {
      if (activeSearchItems.length > 0) {
        evt.preventDefault();
        activeSearchIdx = (activeSearchIdx + 1) % activeSearchItems.length;
        renderSearchResults();
      }
    } else if (evt.key === "ArrowUp") {
      if (activeSearchItems.length > 0) {
        evt.preventDefault();
        activeSearchIdx =
          (activeSearchIdx - 1 + activeSearchItems.length) % activeSearchItems.length;
        renderSearchResults();
      }
    } else if (evt.key === "Enter") {
      const entry = activeSearchItems[activeSearchIdx];
      if (entry) {
        evt.preventDefault();
        applySearchEntry(entry);
      }
    } else if (evt.key === "Escape") {
      evt.preventDefault();
      searchInput.value = "";
      activeSearchIdx = 0;
      renderSearchResults();
      searchInput.blur();
    }
  });

  searchClear.addEventListener("click", () => {
    searchInput.value = "";
    activeSearchIdx = 0;
    renderSearchResults();
    searchInput.focus();
  });

  window.addEventListener("keydown", (evt) => {
    if (playground.isOpen()) {
      return;
    }
    const target = evt.target as HTMLElement | null;
    const isTypingField =
      target !== null &&
      (target.tagName === "INPUT" ||
        target.tagName === "TEXTAREA" ||
        target.tagName === "SELECT" ||
        target.isContentEditable);

    if ((evt.metaKey || evt.ctrlKey) && evt.key.toLowerCase() === "k") {
      evt.preventDefault();
      searchInput.focus();
      searchInput.select();
    } else if (!isTypingField && evt.key === "/") {
      evt.preventDefault();
      searchInput.focus();
      searchInput.select();
    }
  });

  // Wire static controls.
  vernacularSelect.addEventListener("change", () => {
    state.tracedAncestors.clear();
    state.vernacularId = vernacularSelect.value;
    syncAll();
  });

  btnEraAll.addEventListener("click", () => {
    state.eraMode = "all";
    syncAll();
  });

  btnEraYear.addEventListener("click", () => {
    state.eraMode = "year";
    syncAll();
  });

  yearSlider.addEventListener("input", () => {
    state.eraMode = "year";
    state.year = Number(yearSlider.value);
    syncAll();
  });

  document.querySelectorAll<HTMLButtonElement>(".preset-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      const targetYear = Number(btn.dataset.year);
      if (Number.isFinite(targetYear)) {
        state.eraMode = "year";
        state.year = targetYear;
        syncAll();
      }
    });
  });

  btnClearMrca.addEventListener("click", () => {
    state.mrcaSelection.clear();
    state.tracedAncestors.clear();
    syncAll();
  });

  btnReticulate.addEventListener("click", () => {
    state.showReticulate = !state.showReticulate;
    syncAll();
  });

  btnL2.addEventListener("click", () => {
    state.showL2 = !state.showL2;
    syncAll();
  });

  btnFit.addEventListener("click", () => {
    view.fit();
  });

  btnOpenPlayground.addEventListener("click", () => {
    playground.open();
  });

  btnBannerEditSandbox.addEventListener("click", () => {
    playground.open();
  });

  btnResetCanonical.addEventListener("click", () => {
    resetToCanonicalBundle();
  });

  let copyTimer: number | null = null;
  btnCopyLink.addEventListener("click", () => {
    const shareUrl = buildPermalinkUrl(state, true);
    void copyTextToClipboard(shareUrl).then((ok) => {
      btnCopyLink.textContent = ok ? "Copied" : "Copy Failed";
      btnCopyLink.classList.toggle("btn-copy-ok", ok);
      if (copyTimer !== null) {
        window.clearTimeout(copyTimer);
      }
      copyTimer = window.setTimeout(() => {
        btnCopyLink.textContent = "Copy Link";
        btnCopyLink.classList.remove("btn-copy-ok");
        copyTimer = null;
      }, 1800);
    });
  });

  btnExportPng.addEventListener("click", () => {
    view.exportPng("forest-of-origins-atlas.png");
  });

  btnExportSvg.addEventListener("click", () => {
    view.exportSvg("forest-of-origins-atlas.svg");
  });

  syncAll();
  requestAnimationFrame(() => {
    if (state.selectedId && state.selectedKind === "node") {
      view.focusElement(state.selectedId);
    } else if (state.vernacularId) {
      const yearArg = state.eraMode === "year" ? state.year : null;
      view.focusElements(getActiveVernacularTargetIds(state.vernacularId, yearArg));
    } else if (state.substrateFilter || state.guildFilter) {
      view.focusElements(getFilterMatchingIds());
    } else if (state.mrcaSelection.size > 0) {
      view.focusElements(state.mrcaSelection);
    } else {
      view.fit();
    }
  });
}

async function boot(): Promise<void> {
  const app = document.querySelector<HTMLElement>("#app");
  if (!app) {
    return;
  }
  mountShell(app);

  let bundleJson: string;
  let bundle: ResolvedBundle;
  try {
    const response = await fetch("./bundle.json");
    if (!response.ok) {
      throw new Error(`HTTP ${response.status} fetching ./bundle.json`);
    }
    bundleJson = await response.text();
    bundle = JSON.parse(bundleJson) as ResolvedBundle;
  } catch (err) {
    const stage = document.querySelector<HTMLElement>(".stage");
    if (stage) {
      stage.insertAdjacentHTML(
        "beforeend",
        `<div class="stage-error">
          <strong>無法載入 <code>./bundle.json</code></strong>
          <p class="inspector-lead">請先執行 <code>pnpm --dir web run prepare-assets</code> 產生靜態資料包與 Wasm 模組。</p>
          <p class="mono" style="color: var(--terracotta);">${esc(String(err))}</p>
        </div>`,
      );
    }
    return;
  }

  let atlas: WasmAtlasHandle | null = null;
  try {
    atlas = await loadWasmAtlas(bundleJson);
  } catch (err) {
    console.warn("foo-wasm initialization skipped or failed:", err);
  }

  const initial = parsePermalinkState(window.location.search, bundle);
  const selectedId = initial.selectedId ?? null;
  const selectedKind = initial.selectedKind ?? "empty";
  const showL2 =
    initial.showL2 ?? true;

  initAtlas({
    canonicalBundle: bundle,
    canonicalAtlas: atlas,
    bundle,
    atlas,
    isSandboxPreview: false,
    sandboxSummary: "",
    showReticulate: initial.showReticulate ?? true,
    showL2:
      selectedId && selectedKind === "node" && isL2Entity(bundle, selectedId)
        ? true
        : showL2,
    selectedId,
    selectedKind,
    vernacularId: initial.vernacularId ?? "",
    eraMode: initial.eraMode ?? "all",
    year: initial.year ?? 600,
    substrateFilter: initial.substrateFilter ?? "",
    guildFilter: initial.guildFilter ?? "",
    mrcaSelection: new Set(initial.mrcaSelection ?? []),
    tracedAncestors: new Set(),
  });
}

void boot();
