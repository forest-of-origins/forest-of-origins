import "./styles/atlas.css";
import type { PhylogeneticGrade } from "./generated/PhylogeneticGrade";
import type { ResolvedBundle } from "./generated/ResolvedBundle";
import { ForestView } from "./graph/forestView";
import {
  buildEvidenceReverseIndex,
  type EvidenceCitationBundle,
} from "./ui/evidence";
import {
  type AtlasLocale,
  formatEntityPrimary,
  getStrings,
  loadInitialLocale,
  saveLocale,
} from "./ui/i18n";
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
  selectedKind: "node" | "edge" | "evidence" | "empty";
  vernacularId: string;
  evidenceId: string;
  locale: AtlasLocale;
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

function targetDisplay(
  bundle: ResolvedBundle,
  id: string,
  locale: AtlasLocale,
): string {
  const clade = bundle.clades.find((c) => c.id === id);
  if (clade) {
    return formatEntityPrimary(clade.name, clade.name_zh, locale);
  }
  const composite = bundle.composites.find((c) => c.id === id);
  if (composite) {
    return formatEntityPrimary(composite.name, composite.name_zh, locale);
  }
  const condition = bundle.conditions.find((c) => c.id === id);
  if (condition) {
    return formatEntityPrimary(condition.name, condition.name_zh, locale);
  }
  const appendix = bundle.appendices.find((a) => a.id === id);
  if (appendix) {
    return formatEntityPrimary(appendix.name, appendix.name_zh, locale);
  }
  return id;
}

function mountShell(app: HTMLElement, locale: AtlasLocale): void {
  const s = getStrings(locale);
  app.innerHTML = `
    <header class="atlas-header">
      <div class="brand">
        <img class="brand-emblem" src="./emblem.jpg" alt="Forest of Origins Botanical Crest" />
        <div class="brand-copy">
          <h1 class="brand-title" id="brand-title">${esc(s.brandTitle)}</h1>
          <p class="brand-subtitle" id="brand-subtitle">${esc(s.brandSubtitle)}</p>
        </div>
      </div>
      <div class="header-controls">
        <span class="engine-status" id="wasm-status">${esc(s.wasmLoading)}</span>
        <div class="lang-switch" role="group" aria-label="Language switch">
          <button class="lang-btn ${locale === "zh-Hant" ? "active" : ""}" id="btn-lang-zh" type="button">繁中</button>
          <button class="lang-btn ${locale === "en" ? "active" : ""}" id="btn-lang-en" type="button">EN</button>
        </div>
        <button class="btn active" id="toggle-reticulate" type="button">${esc(s.toggleReticulate)}</button>
        <button class="btn active" id="toggle-l2" type="button">${esc(s.toggleL2)}</button>
        <button class="btn" id="btn-fit-forest" type="button">${esc(s.fitForest)}</button>
        <span class="header-divider" aria-hidden="true"></span>
        <button class="btn" id="btn-open-playground" type="button">${esc(s.sandbox)}</button>
        <button class="btn" id="btn-copy-link" type="button">${esc(s.copyLink)}</button>
        <div class="export-group" id="export-group" role="group" aria-label="${esc(s.exportGroupAria)}">
          <button class="btn export-btn" id="btn-export-png" type="button">PNG</button>
          <button class="btn export-btn" id="btn-export-svg" type="button">SVG</button>
        </div>
      </div>
    </header>
    <div class="workbench">
      <aside class="rail rail-left" id="controls-rail">
        <section class="rail-section">
          <div class="section-heading">
            <h2 class="section-title" id="heading-search">${esc(s.searchTitle)}</h2>
            <span class="section-kicker">/ · CTRL+K</span>
          </div>
          <div class="search-box">
            <input
              class="search-input"
              id="atlas-search-input"
              type="search"
              placeholder="${esc(s.searchPlaceholder)}"
              autocomplete="off"
              aria-label="${esc(s.searchPlaceholder)}"
            />
            <button
              class="search-clear"
              id="atlas-search-clear"
              type="button"
              aria-label="${esc(s.searchClearAria)}"
              hidden
            >×</button>
          </div>
          <div id="atlas-search-results"></div>
        </section>

        <section class="rail-section">
          <div class="section-heading">
            <h2 class="section-title" id="heading-vernacular">${esc(s.vernacularTitle)}</h2>
            <span class="section-kicker">L4 · WASM</span>
          </div>
          <label class="field-label" for="vernacular-select" id="label-vernacular">${esc(s.vernacularLabel)}</label>
          <select class="select-input" id="vernacular-select"></select>
          <div class="era-mode-row">
            <button class="btn active" id="btn-era-all" type="button">${esc(s.allEras)}</button>
            <button class="btn" id="btn-era-year" type="button">${esc(s.yearSlice)}</button>
          </div>
          <div class="slider-block" id="year-controls">
            <div class="slider-header">
              <span class="resolution-label" id="label-historical-year">${esc(s.historicalYear)}</span>
              <span class="year-readout" id="year-readout">${esc(s.allEras)}</span>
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
            <h2 class="section-title" id="heading-evidence">${esc(s.evidenceTitle)}</h2>
            <span class="section-kicker">L4 · CIT</span>
          </div>
          <label class="field-label" for="evidence-select" id="label-evidence">${esc(s.evidenceLabel)}</label>
          <select class="select-input" id="evidence-select"></select>
          <div id="evidence-readout"></div>
        </section>

        <section class="rail-section">
          <div class="section-heading">
            <h2 class="section-title" id="heading-substrate">${esc(s.substrateTitle)}</h2>
            <span class="section-kicker">L0 · AX-02</span>
          </div>
          <div class="chip-list" id="substrate-filters"></div>
        </section>

        <section class="rail-section">
          <div class="section-heading">
            <h2 class="section-title" id="heading-guild">${esc(s.guildTitle)}</h2>
            <span class="section-kicker">L3 · AX-07</span>
          </div>
          <div class="chip-list" id="guild-filters"></div>
        </section>

        <section class="rail-section">
          <div class="section-heading">
            <h2 class="section-title" id="heading-mrca">${esc(s.mrcaTitle)}</h2>
            <button class="btn btn-subtle" id="btn-clear-mrca" type="button">${esc(s.mrcaClear)}</button>
          </div>
          <div id="mrca-panel"></div>
        </section>
      </aside>

      <main class="stage">
        <div class="sandbox-banner" id="sandbox-banner" hidden>
          <div class="sandbox-banner-copy">
            <span class="badge badge-hypothetical" id="sandbox-banner-badge">${esc(s.sandboxPreviewBadge)}</span>
            <span id="sandbox-banner-text">${esc(s.sandboxPreviewDefault)}</span>
          </div>
          <div class="sandbox-banner-actions">
            <button class="btn btn-subtle" id="btn-banner-edit-sandbox" type="button">${esc(s.openSandbox)}</button>
            <button class="btn" id="btn-reset-canonical" type="button">${esc(s.resetCanonical)}</button>
          </div>
        </div>
        <div id="forest-canvas" aria-label="Interactive phylogenetic forest graph"></div>
        <div class="stage-legend">
          <span class="legend-item"><span class="swatch swatch-root"></span><span id="legend-root">${esc(s.legendRoot)}</span></span>
          <span class="legend-item"><span class="swatch swatch-clade"></span><span id="legend-clade">${esc(s.legendClade)}</span></span>
          <span class="legend-item"><span class="swatch swatch-composite"></span><span id="legend-composite">${esc(s.legendComposite)}</span></span>
          <span class="legend-item"><span class="swatch swatch-condition"></span><span id="legend-condition">${esc(s.legendCondition)}</span></span>
          <span class="legend-item"><span class="swatch swatch-appendix"></span><span id="legend-appendix">${esc(s.legendAppendix)}</span></span>
          <span class="legend-item"><span class="line-swatch line-backbone"></span><span id="legend-backbone">${esc(s.legendBackbone)}</span></span>
          <span class="legend-item"><span class="line-swatch line-reticulate"></span><span id="legend-reticulate">${esc(s.legendReticulate)}</span></span>
          <span class="legend-item"><span class="line-swatch line-structural"></span><span id="legend-l2-link">${esc(s.legendL2Link)}</span></span>
        </div>
      </main>

      <aside class="rail rail-right" id="specimen-inspector" aria-label="Specimen Inspector"></aside>
    </div>
    <div id="playground-root"></div>
  `;
}

function initAtlas(state: AtlasState): void {
  const brandTitle = document.querySelector<HTMLElement>("#brand-title");
  const brandSubtitle = document.querySelector<HTMLElement>("#brand-subtitle");
  const btnLangZh = document.querySelector<HTMLButtonElement>("#btn-lang-zh");
  const btnLangEn = document.querySelector<HTMLButtonElement>("#btn-lang-en");
  const canvasEl = document.querySelector<HTMLElement>("#forest-canvas");
  const inspectorEl = document.querySelector<HTMLElement>("#specimen-inspector");
  const wasmBadge = document.querySelector<HTMLElement>("#wasm-status");
  const exportGroup = document.querySelector<HTMLElement>("#export-group");
  const headingSearch = document.querySelector<HTMLElement>("#heading-search");
  const searchInput = document.querySelector<HTMLInputElement>("#atlas-search-input");
  const searchClear = document.querySelector<HTMLButtonElement>("#atlas-search-clear");
  const searchResultsEl = document.querySelector<HTMLElement>("#atlas-search-results");
  const headingVernacular = document.querySelector<HTMLElement>("#heading-vernacular");
  const labelVernacular = document.querySelector<HTMLElement>("#label-vernacular");
  const vernacularSelect = document.querySelector<HTMLSelectElement>("#vernacular-select");
  const btnEraAll = document.querySelector<HTMLButtonElement>("#btn-era-all");
  const btnEraYear = document.querySelector<HTMLButtonElement>("#btn-era-year");
  const labelHistoricalYear = document.querySelector<HTMLElement>("#label-historical-year");
  const yearSlider = document.querySelector<HTMLInputElement>("#year-slider");
  const yearReadout = document.querySelector<HTMLElement>("#year-readout");
  const vernacularReadout = document.querySelector<HTMLElement>("#vernacular-readout");
  const headingEvidence = document.querySelector<HTMLElement>("#heading-evidence");
  const labelEvidence = document.querySelector<HTMLElement>("#label-evidence");
  const evidenceSelect = document.querySelector<HTMLSelectElement>("#evidence-select");
  const evidenceReadout = document.querySelector<HTMLElement>("#evidence-readout");
  const headingSubstrate = document.querySelector<HTMLElement>("#heading-substrate");
  const substrateFilters = document.querySelector<HTMLElement>("#substrate-filters");
  const headingGuild = document.querySelector<HTMLElement>("#heading-guild");
  const guildFilters = document.querySelector<HTMLElement>("#guild-filters");
  const headingMrca = document.querySelector<HTMLElement>("#heading-mrca");
  const mrcaPanel = document.querySelector<HTMLElement>("#mrca-panel");
  const btnClearMrca = document.querySelector<HTMLButtonElement>("#btn-clear-mrca");
  const btnReticulate = document.querySelector<HTMLButtonElement>("#toggle-reticulate");
  const btnL2 = document.querySelector<HTMLButtonElement>("#toggle-l2");
  const btnFit = document.querySelector<HTMLButtonElement>("#btn-fit-forest");
  const btnOpenPlayground = document.querySelector<HTMLButtonElement>("#btn-open-playground");
  const btnBannerEditSandbox = document.querySelector<HTMLButtonElement>("#btn-banner-edit-sandbox");
  const btnResetCanonical = document.querySelector<HTMLButtonElement>("#btn-reset-canonical");
  const sandboxBanner = document.querySelector<HTMLElement>("#sandbox-banner");
  const sandboxBannerBadge = document.querySelector<HTMLElement>("#sandbox-banner-badge");
  const sandboxBannerText = document.querySelector<HTMLElement>("#sandbox-banner-text");
  const btnCopyLink = document.querySelector<HTMLButtonElement>("#btn-copy-link");
  const btnExportPng = document.querySelector<HTMLButtonElement>("#btn-export-png");
  const btnExportSvg = document.querySelector<HTMLButtonElement>("#btn-export-svg");
  const playgroundRoot = document.querySelector<HTMLElement>("#playground-root");

  const legendMap: Array<[string, keyof ReturnType<typeof getStrings>]> = [
    ["#legend-root", "legendRoot"],
    ["#legend-clade", "legendClade"],
    ["#legend-composite", "legendComposite"],
    ["#legend-condition", "legendCondition"],
    ["#legend-appendix", "legendAppendix"],
    ["#legend-backbone", "legendBackbone"],
    ["#legend-reticulate", "legendReticulate"],
    ["#legend-l2-link", "legendL2Link"],
  ];

  if (
    !canvasEl ||
    !inspectorEl ||
    !wasmBadge ||
    !btnLangZh ||
    !btnLangEn ||
    !searchInput ||
    !searchClear ||
    !searchResultsEl ||
    !vernacularSelect ||
    !evidenceSelect ||
    !evidenceReadout ||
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

  let searchIndex = buildSearchIndex(state.bundle);
  let evidenceIndex: Map<string, EvidenceCitationBundle> = buildEvidenceReverseIndex(
    state.bundle,
  );
  let activeSearchItems: SearchEntry[] = [];
  let activeSearchIdx = 0;
  const activeSubstrates = new Set<string>();

  function populateSelectors(): void {
    if (!vernacularSelect || !evidenceSelect) {
      return;
    }
    const s = getStrings(state.locale);
    const prevVern = state.vernacularId;
    const prevEv = state.evidenceId;
    vernacularSelect.innerHTML = [
      `<option value="">${esc(s.vernacularNone)}</option>`,
      ...state.bundle.vernaculars.map(
        (v) =>
          `<option value="${esc(v.id)}">${esc(v.term)} [${esc(v.computed_phylogenetic_grade)}]</option>`,
      ),
    ].join("");
    vernacularSelect.value = prevVern;

    const sortedEvidence = [...evidenceIndex.values()].sort((a, b) =>
      a.record.id.localeCompare(b.record.id),
    );
    evidenceSelect.innerHTML = [
      `<option value="">${esc(s.evidenceNone)}</option>`,
      ...sortedEvidence.map(
        (entry) =>
          `<option value="${esc(entry.record.id)}">${esc(entry.record.id)} · ${esc(entry.record.title)} (${entry.totalCitations})</option>`,
      ),
    ].join("");
    evidenceSelect.value = prevEv;
  }

  function refreshBundleRegistries(): void {
    searchIndex = buildSearchIndex(state.bundle);
    evidenceIndex = buildEvidenceReverseIndex(state.bundle);
    populateSelectors();
    activeSubstrates.clear();
    state.bundle.roots.forEach((r) => activeSubstrates.add(r.primary_substrate));
    state.bundle.clades.forEach((c) => activeSubstrates.add(c.substrate));
    state.bundle.appendices.forEach((a) => activeSubstrates.add(a.substrate));
  }

  function applyLocaleCopy(): void {
    const s = getStrings(state.locale);
    saveLocale(state.locale);
    if (brandTitle) {
      brandTitle.textContent = s.brandTitle;
    }
    if (brandSubtitle) {
      brandSubtitle.textContent = s.brandSubtitle;
    }
    if (btnLangZh && btnLangEn) {
      btnLangZh.classList.toggle("active", state.locale === "zh-Hant");
      btnLangEn.classList.toggle("active", state.locale === "en");
    }
    if (wasmBadge) {
      wasmBadge.textContent = state.atlas ? s.wasmReady : s.wasmUnavailable;
      wasmBadge.classList.toggle("ready", Boolean(state.atlas));
      wasmBadge.classList.toggle("fallback", !state.atlas);
    }
    if (btnReticulate) {
      btnReticulate.textContent = s.toggleReticulate;
    }
    if (btnL2) {
      btnL2.textContent = s.toggleL2;
    }
    if (btnFit) {
      btnFit.textContent = s.fitForest;
    }
    if (btnOpenPlayground) {
      btnOpenPlayground.textContent = s.sandbox;
    }
    if (btnCopyLink && !btnCopyLink.classList.contains("btn-copy-ok")) {
      btnCopyLink.textContent = s.copyLink;
    }
    if (exportGroup) {
      exportGroup.setAttribute("aria-label", s.exportGroupAria);
    }
    if (headingSearch) {
      headingSearch.textContent = s.searchTitle;
    }
    if (searchInput) {
      searchInput.placeholder = s.searchPlaceholder;
      searchInput.setAttribute("aria-label", s.searchPlaceholder);
    }
    if (searchClear) {
      searchClear.setAttribute("aria-label", s.searchClearAria);
    }
    if (headingVernacular) {
      headingVernacular.textContent = s.vernacularTitle;
    }
    if (labelVernacular) {
      labelVernacular.textContent = s.vernacularLabel;
    }
    if (btnEraAll) {
      btnEraAll.textContent = s.allEras;
    }
    if (btnEraYear) {
      btnEraYear.textContent = s.yearSlice;
    }
    if (labelHistoricalYear) {
      labelHistoricalYear.textContent = s.historicalYear;
    }
    if (headingEvidence) {
      headingEvidence.textContent = s.evidenceTitle;
    }
    if (labelEvidence) {
      labelEvidence.textContent = s.evidenceLabel;
    }
    if (headingSubstrate) {
      headingSubstrate.textContent = s.substrateTitle;
    }
    if (headingGuild) {
      headingGuild.textContent = s.guildTitle;
    }
    if (headingMrca) {
      headingMrca.textContent = s.mrcaTitle;
    }
    if (btnClearMrca) {
      btnClearMrca.textContent = s.mrcaClear;
    }
    if (sandboxBannerBadge) {
      sandboxBannerBadge.textContent = s.sandboxPreviewBadge;
    }
    if (btnBannerEditSandbox) {
      btnBannerEditSandbox.textContent = s.openSandbox;
    }
    if (btnResetCanonical) {
      btnResetCanonical.textContent = s.resetCanonical;
    }
    for (const [selector, key] of legendMap) {
      const el = document.querySelector<HTMLElement>(selector);
      const val = s[key];
      if (el && typeof val === "string") {
        el.textContent = val;
      }
    }
    populateSelectors();
  }

  refreshBundleRegistries();
  if (state.evidenceId && evidenceIndex.get(state.evidenceId)?.hasL2Target) {
    state.showL2 = true;
  }

  const view = new ForestView(canvasEl, state.bundle, (evt) => {
    if (evt.type === "node" && evt.id && evt.shiftKey) {
      const isClade = state.bundle.clades.some((c) => c.id === evt.id);
      if (isClade) {
        toggleMrcaClade(evt.id);
        return;
      }
    }
    state.tracedAncestors.clear();
    if (evt.type === "empty") {
      state.evidenceId = "";
    }
    state.selectedId = evt.id;
    state.selectedKind = evt.type;
    syncAll();
  });

  function selectEvidence(evId: string): void {
    const entry = evidenceIndex.get(evId);
    if (!entry) {
      return;
    }
    state.tracedAncestors.clear();
    state.vernacularId = "";
    state.substrateFilter = "";
    state.guildFilter = "";
    state.evidenceId = evId;
    if (entry.hasL2Target) {
      state.showL2 = true;
    }
    state.selectedId = evId;
    state.selectedKind = "evidence";
    syncAll();
    if (entry.graphNodeIds.length > 0) {
      view.focusElements(entry.graphNodeIds);
    }
  }

  function selectVernacular(vId: string): void {
    state.tracedAncestors.clear();
    state.substrateFilter = "";
    state.guildFilter = "";
    state.evidenceId = "";
    state.vernacularId = vId;
    state.eraMode = "all";
    state.selectedId = null;
    state.selectedKind = "empty";
    const targets = getActiveVernacularTargetIds(vId, null);
    if (targets.some((id) => isL2Entity(state.bundle, id))) {
      state.showL2 = true;
    }
    syncAll();
    view.focusElements(targets);
  }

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
    const s = getStrings(state.locale);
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
      searchResultsEl.innerHTML = `<p class="search-meta">${esc(s.searchNoMatches(trimmed))}</p>`;
      return;
    }

    const metaText =
      result.total > result.items.length
        ? s.searchTopMatches(result.items.length, result.total)
        : s.searchMatchCount(result.total);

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
      state.evidenceId = "";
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
      selectVernacular(entry.id);
    } else if (entry.kind === "evidence") {
      selectEvidence(entry.id);
    } else if (entry.kind === "guild") {
      state.vernacularId = "";
      state.evidenceId = "";
      state.substrateFilter = "";
      state.guildFilter = entry.id;
      state.showL2 = true;
      syncAll();
      view.focusElements(getFilterMatchingIds());
    } else if (entry.kind === "substrate") {
      state.vernacularId = "";
      state.evidenceId = "";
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
    const s = getStrings(state.locale);
    const items = state.bundle.substrates.filter((sub) => activeSubstrates.has(sub.code));
    substrateFilters.innerHTML = [
      `<button class="chip ${state.substrateFilter === "" ? "active" : ""}" data-substrate="" type="button">${esc(s.filterAll)}</button>`,
      ...items.map(
        (sub) =>
          `<button class="chip chip-mono ${state.substrateFilter === sub.code ? "active" : ""}" data-substrate="${esc(sub.code)}" title="${esc(sub.label_zh)}: ${esc(sub.description)}" type="button">${esc(sub.code.replace("SUB:", ""))}</button>`,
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
    const s = getStrings(state.locale);
    guildFilters.innerHTML = [
      `<button class="chip ${state.guildFilter === "" ? "active" : ""}" data-guild="" type="button">${esc(s.filterAll)}</button>`,
      ...state.bundle.guilds.map(
        (g) =>
          `<button class="chip ${state.guildFilter === g.id ? "active" : ""}" data-guild="${esc(g.id)}" title="${esc(g.description)}" type="button">${esc(formatEntityPrimary(g.label, g.label_zh, state.locale))}</button>`,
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

    const s = getStrings(state.locale);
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
        ? mrcaList.map((id) => esc(targetDisplay(state.bundle, id, state.locale))).join(", ")
        : esc(s.mrcaNone);

    const mappingHtml = base.mappings
      .map((m) => {
        const isActive = activeIds.has(m.target.target_id);
        return `
          <li class="mapping-item ${isActive ? "active" : "inactive"}">
            <span>${esc(targetDisplay(state.bundle, m.target.target_id, state.locale))}</span>
            <span class="mono">${esc(m.era_span.label)}</span>
          </li>
        `;
      })
      .join("");

    vernacularReadout.innerHTML = `
      <div class="resolution-box">
        <div class="resolution-row">
          <span class="resolution-label">${esc(s.computedGrade)}</span>
          <span class="${gradeBadgeClass(grade)}" id="vernacular-grade-badge">${esc(grade)}</span>
        </div>
        <div class="resolution-mrca">${esc(s.mrcaLabel)}: ${mrcaText}</div>
        <ul class="mapping-list">${mappingHtml}</ul>
      </div>
    `;

    return { activeIds, mrcaIds };
  }

  function renderEvidenceReadout(): Set<string> {
    const citedIds = new Set<string>();
    if (!evidenceReadout) {
      return citedIds;
    }
    if (!state.evidenceId) {
      evidenceReadout.innerHTML = "";
      return citedIds;
    }
    const entry = evidenceIndex.get(state.evidenceId);
    if (!entry) {
      evidenceReadout.innerHTML = "";
      return citedIds;
    }
    entry.graphNodeIds.forEach((id) => citedIds.add(id));
    const s = getStrings(state.locale);
    evidenceReadout.innerHTML = `
      <div class="resolution-box">
        <div class="resolution-row">
          <span class="mono" style="color: var(--gold);">${esc(entry.record.id)}</span>
          <span class="evidence-count-pill">${esc(s.evidenceCitations(entry.totalCitations))}</span>
        </div>
        <div class="resolution-mrca">${esc(entry.record.title)}</div>
        <div class="evidence-quick-actions">
          <button class="btn btn-subtle" id="btn-evidence-open-dossier" type="button">${esc(s.evidenceOpenDossier)}</button>
          <button class="btn btn-subtle" id="btn-evidence-clear" type="button">${esc(s.evidenceClear)}</button>
        </div>
      </div>
    `;
    const openBtn = evidenceReadout.querySelector<HTMLButtonElement>(
      "#btn-evidence-open-dossier",
    );
    if (openBtn) {
      openBtn.addEventListener("click", () => {
        selectEvidence(entry.record.id);
      });
    }
    const clearBtn = evidenceReadout.querySelector<HTMLButtonElement>(
      "#btn-evidence-clear",
    );
    if (clearBtn) {
      clearBtn.addEventListener("click", () => {
        state.evidenceId = "";
        if (state.selectedKind === "evidence") {
          state.selectedId = null;
          state.selectedKind = "empty";
        }
        syncAll();
      });
    }
    return citedIds;
  }

  function renderMrcaPanel(): { cladeIds: Set<string>; mrcaIds: Set<string> } {
    const cladeIds = new Set(state.mrcaSelection);
    const mrcaIds = new Set<string>();
    if (!mrcaPanel) {
      return { cladeIds, mrcaIds };
    }
    const s = getStrings(state.locale);

    if (cladeIds.size === 0) {
      mrcaPanel.innerHTML = `<p class="mrca-hint">${s.mrcaHint}</p>`;
      return { cladeIds, mrcaIds };
    }

    const tags = [...cladeIds]
      .map(
        (id) =>
          `<button class="chip active" data-remove-mrca="${esc(id)}" type="button">${esc(targetDisplay(state.bundle, id, state.locale))} ×</button>`,
      )
      .join("");

    let resultHtml = `<p class="mrca-hint">${esc(s.mrcaUnavailable)}</p>`;
    if (state.atlas) {
      const calc = state.atlas.computeMrcaAndGrade([...cladeIds]);
      calc.mrca_clade_ids.forEach((id) => mrcaIds.add(id));
      const mrcaText =
        calc.mrca_clade_ids.length > 0
          ? calc.mrca_clade_ids
              .map((id) => esc(targetDisplay(state.bundle, id, state.locale)))
              .join(", ")
          : esc(s.mrcaNoneCrossRoot);
      resultHtml = `
        <div class="resolution-box">
          <div class="resolution-row">
            <span class="resolution-label">${esc(s.customGrade)}</span>
            <span class="${gradeBadgeClass(calc.grade)}">${esc(calc.grade)}</span>
          </div>
          <div class="resolution-mrca">${esc(s.mrcaLabel)}: ${mrcaText}</div>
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
      !evidenceSelect ||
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

    const s = getStrings(state.locale);
    vernacularSelect.value = state.vernacularId;
    evidenceSelect.value = state.evidenceId;
    btnEraAll.classList.toggle("active", state.eraMode === "all");
    btnEraYear.classList.toggle("active", state.eraMode === "year");
    yearSlider.disabled = state.eraMode === "all";
    yearSlider.value = String(state.year);
    yearReadout.textContent =
      state.eraMode === "all" ? s.allEras : formatYear(state.year);

    btnReticulate.classList.toggle("active", state.showReticulate);
    btnL2.classList.toggle("active", state.showL2);
    view.setReticulateVisible(state.showReticulate);
    view.setL2Visible(state.showL2);

    renderSubstrateChips();
    renderGuildChips();

    const vHighlight = computeVernacularHighlight();
    const evCitedIds = renderEvidenceReadout();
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
    } else if (state.evidenceId && evCitedIds.size > 0) {
      dimOthers = true;
      evCitedIds.forEach((id) => primaryIds.add(id));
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
      selectedId: state.selectedKind === "evidence" ? null : state.selectedId,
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
        locale: state.locale,
        evidenceIndex,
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
        onFocusMultiple(ids) {
          if (ids.some((id) => isL2Entity(state.bundle, id))) {
            state.showL2 = true;
            syncAll();
          }
          view.focusElements(ids);
        },
        onSelectEvidence(id) {
          selectEvidence(id);
        },
        onSelectVernacular(id) {
          selectVernacular(id);
        },
        onShortcut(key) {
          state.tracedAncestors.clear();
          state.substrateFilter = "";
          state.guildFilter = "";
          if (key === "dragon-600") {
            state.evidenceId = "";
            state.vernacularId = "FOO-VN-000001";
            state.eraMode = "year";
            state.year = 600;
            state.selectedId = null;
            state.selectedKind = "empty";
            syncAll();
            view.focusElements(getActiveVernacularTargetIds("FOO-VN-000001", 600));
          } else if (key === "dragon-1400") {
            state.evidenceId = "";
            state.vernacularId = "FOO-VN-000001";
            state.eraMode = "year";
            state.year = 1400;
            state.selectedId = null;
            state.selectedKind = "empty";
            syncAll();
            view.focusElements(getActiveVernacularTargetIds("FOO-VN-000001", 1400));
          } else if (key === "naga-drift") {
            state.evidenceId = "";
            state.vernacularId = "FOO-VN-000011";
            state.eraMode = "year";
            state.year = -500;
            state.showL2 = true;
            state.selectedId = null;
            state.selectedKind = "empty";
            syncAll();
            view.focusElements(getActiveVernacularTargetIds("FOO-VN-000011", -500));
          } else if (key === "evidence-quetzal") {
            selectEvidence("FOO-EV-000015");
          } else if (key === "fairy-paraphyletic") {
            state.evidenceId = "";
            state.vernacularId = "FOO-VN-000005";
            state.eraMode = "year";
            state.year = 1400;
            state.selectedId = null;
            state.selectedKind = "empty";
            syncAll();
            view.focusElements(getActiveVernacularTargetIds("FOO-VN-000005", 1400));
          } else if (key === "deity-ax08") {
            state.evidenceId = "";
            state.vernacularId = "FOO-VN-000006";
            state.eraMode = "year";
            state.year = 2026;
            state.showL2 = true;
            state.selectedId = null;
            state.selectedKind = "empty";
            syncAll();
            view.focusElements(getActiveVernacularTargetIds("FOO-VN-000006", 2026));
          } else if (key === "agi") {
            state.evidenceId = "";
            state.vernacularId = "";
            state.showReticulate = true;
            state.selectedId = "FOO-RT-000003";
            state.selectedKind = "node";
            syncAll();
            view.focusElement("FOO-RT-000003");
          } else if (key === "vampire") {
            state.evidenceId = "";
            state.vernacularId = "";
            state.showL2 = true;
            state.selectedId = "FOO-CD-000001";
            state.selectedKind = "node";
            syncAll();
            view.focusElement("FOO-CD-000001");
          } else if (key === "anomaly") {
            state.evidenceId = "";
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
          state.evidenceId = "";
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
    state.evidenceId = "";
    state.eraMode = "all";
    state.selectedId = null;
    state.selectedKind = "empty";

    const firstNodeId = result.draft_entity_ids.find(
      (id) =>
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
    state.evidenceId = "";
    state.eraMode = "all";
    state.selectedId = null;
    state.selectedKind = "empty";

    refreshBundleRegistries();
    view.setBundle(state.bundle);
    renderSearchResults();
    syncAll();
    requestAnimationFrame(() => view.fit());
  }

  const playground = mountPlayground(
    playgroundRoot,
    {
      onValidate(source, format, mergeWithBase) {
        if (!state.canonicalAtlas) {
          return null;
        }
        return state.canonicalAtlas.validateDraft(source, format, mergeWithBase);
      },
      onApplyBundle(result) {
        applySandboxBundle(result);
      },
    },
    state.locale,
  );

  function switchLocale(next: AtlasLocale): void {
    if (state.locale === next) {
      return;
    }
    state.locale = next;
    applyLocaleCopy();
    playground.setLocale(next);
    renderSearchResults();
    syncAll();
  }

  btnLangZh.addEventListener("click", () => switchLocale("zh-Hant"));
  btnLangEn.addEventListener("click", () => switchLocale("en"));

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
    if (state.vernacularId) {
      state.evidenceId = "";
    }
    syncAll();
  });

  evidenceSelect.addEventListener("change", () => {
    const val = evidenceSelect.value;
    if (val) {
      selectEvidence(val);
    } else {
      state.evidenceId = "";
      if (state.selectedKind === "evidence") {
        state.selectedId = null;
        state.selectedKind = "empty";
      }
      syncAll();
    }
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
      const s = getStrings(state.locale);
      btnCopyLink.textContent = ok ? s.copied : s.copyFailed;
      btnCopyLink.classList.toggle("btn-copy-ok", ok);
      if (copyTimer !== null) {
        window.clearTimeout(copyTimer);
      }
      copyTimer = window.setTimeout(() => {
        btnCopyLink.textContent = getStrings(state.locale).copyLink;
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

  applyLocaleCopy();
  syncAll();
  requestAnimationFrame(() => {
    if (state.selectedId && state.selectedKind === "node") {
      view.focusElement(state.selectedId);
    } else if (state.selectedKind === "evidence" && state.evidenceId) {
      const ids = evidenceIndex.get(state.evidenceId)?.graphNodeIds ?? [];
      if (ids.length > 0) {
        view.focusElements(ids);
      } else {
        view.fit();
      }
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
  const initialLocale = loadInitialLocale(window.location.search);
  saveLocale(initialLocale);
  mountShell(app, initialLocale);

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
  const showL2 = initial.showL2 ?? true;
  const locale = initial.locale ?? initialLocale;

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
    evidenceId: initial.evidenceId ?? "",
    locale,
    eraMode: initial.eraMode ?? "all",
    year: initial.year ?? 600,
    substrateFilter: initial.substrateFilter ?? "",
    guildFilter: initial.guildFilter ?? "",
    mrcaSelection: new Set(initial.mrcaSelection ?? []),
    tracedAncestors: new Set(),
  });
}

void boot();
