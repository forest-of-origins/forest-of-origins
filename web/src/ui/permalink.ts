import type { ResolvedBundle } from "../generated/ResolvedBundle";
import type { AtlasLocale } from "./i18n";

export interface PermalinkState {
  selectedId: string | null;
  selectedKind: "node" | "edge" | "evidence" | "empty";
  vernacularId: string;
  evidenceId: string;
  locale: AtlasLocale;
  eraMode: "all" | "year";
  year: number;
  substrateFilter: string;
  guildFilter: string;
  mrcaSelection: string[];
  showReticulate: boolean;
  showL2: boolean;
}

const MIN_YEAR = -2000;
const MAX_YEAR = 2026;

function isValidNodeId(bundle: ResolvedBundle, id: string): boolean {
  return (
    bundle.roots.some((r) => r.id === id) ||
    bundle.clades.some((c) => c.id === id) ||
    bundle.composites.some((c) => c.id === id) ||
    bundle.conditions.some((c) => c.id === id) ||
    bundle.appendices.some((a) => a.id === id)
  );
}

/**
 * Parses URL query parameters against the canonical bundle, ignoring unknown IDs.
 */
export function parsePermalinkState(
  search: string,
  bundle: ResolvedBundle,
): Partial<PermalinkState> {
  const params = new URLSearchParams(search);
  const parsed: Partial<PermalinkState> = {};

  const nodeParam = params.get("node");
  const edgeParam = params.get("edge");
  const evParam = params.get("ev");
  if (evParam && bundle.evidence.some((e) => e.id === evParam)) {
    parsed.evidenceId = evParam;
  }

  if (nodeParam && isValidNodeId(bundle, nodeParam)) {
    parsed.selectedId = nodeParam;
    parsed.selectedKind = "node";
  } else if (edgeParam && bundle.edges.some((e) => e.id === edgeParam)) {
    parsed.selectedId = edgeParam;
    parsed.selectedKind = "edge";
  } else if (parsed.evidenceId) {
    parsed.selectedId = parsed.evidenceId;
    parsed.selectedKind = "evidence";
  }

  const termParam = params.get("term");
  if (termParam && bundle.vernaculars.some((v) => v.id === termParam)) {
    parsed.vernacularId = termParam;
  }

  const langParam = params.get("lang")?.trim().toLowerCase();
  if (langParam === "en") {
    parsed.locale = "en";
  } else if (langParam === "zh-hant" || langParam === "zh") {
    parsed.locale = "zh-Hant";
  }

  const yearParam = params.get("year");
  if (yearParam !== null && /^-?\d+$/.test(yearParam.trim())) {
    const rawYear = Number.parseInt(yearParam.trim(), 10);
    if (Number.isFinite(rawYear)) {
      parsed.eraMode = "year";
      parsed.year = Math.min(MAX_YEAR, Math.max(MIN_YEAR, rawYear));
    }
  }

  const subParam = params.get("sub");
  if (subParam && bundle.substrates.some((s) => s.code === subParam)) {
    parsed.substrateFilter = subParam;
  }

  const guildParam = params.get("guild");
  if (guildParam && bundle.guilds.some((g) => g.id === guildParam)) {
    parsed.guildFilter = guildParam;
  }

  const mrcaParam = params.get("mrca");
  if (mrcaParam) {
    const validIds = [
      ...new Set(
        mrcaParam
          .split(",")
          .map((s) => s.trim())
          .filter((id) => bundle.clades.some((c) => c.id === id)),
      ),
    ];
    if (validIds.length > 0) {
      parsed.mrcaSelection = validIds;
    }
  }

  if (params.get("ret") === "0") {
    parsed.showReticulate = false;
  }
  if (params.get("l2") === "0") {
    parsed.showL2 = false;
  }

  return parsed;
}

export function buildPermalinkUrl(
  state: Omit<PermalinkState, "mrcaSelection"> & { mrcaSelection: Set<string> },
  absolute = false,
): string {
  const params = new URLSearchParams();

  if (state.selectedId && state.selectedKind === "node") {
    params.set("node", state.selectedId);
  } else if (state.selectedId && state.selectedKind === "edge") {
    params.set("edge", state.selectedId);
  }
  if (state.evidenceId) {
    params.set("ev", state.evidenceId);
  }

  if (state.vernacularId) {
    params.set("term", state.vernacularId);
  }
  if (state.eraMode === "year") {
    params.set("year", String(Math.round(state.year)));
  }
  if (state.substrateFilter) {
    params.set("sub", state.substrateFilter);
  }
  if (state.guildFilter) {
    params.set("guild", state.guildFilter);
  }
  if (state.mrcaSelection.size > 0) {
    params.set("mrca", [...state.mrcaSelection].sort().join(","));
  }
  if (!state.showReticulate) {
    params.set("ret", "0");
  }
  if (!state.showL2) {
    params.set("l2", "0");
  }
  if (state.locale === "en") {
    params.set("lang", "en");
  }

  const query = params.toString();
  const basePath = absolute
    ? `${window.location.origin}${window.location.pathname}`
    : window.location.pathname;
  return query ? `${basePath}?${query}` : basePath;
}

export function syncBrowserUrl(
  state: Omit<PermalinkState, "mrcaSelection"> & { mrcaSelection: Set<string> },
): void {
  const nextUrl = buildPermalinkUrl(state, false);
  const currentUrl = `${window.location.pathname}${window.location.search}`;
  if (nextUrl !== currentUrl) {
    window.history.replaceState(null, "", nextUrl);
  }
}

export async function copyTextToClipboard(text: string): Promise<boolean> {
  if (navigator.clipboard && typeof navigator.clipboard.writeText === "function") {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch {
      // Fallback below when Clipboard API is blocked (e.g., restricted context).
    }
  }
  try {
    const textarea = document.createElement("textarea");
    textarea.value = text;
    textarea.setAttribute("readonly", "");
    textarea.style.position = "fixed";
    textarea.style.opacity = "0";
    document.body.appendChild(textarea);
    textarea.select();
    const ok = document.execCommand("copy");
    textarea.remove();
    return ok;
  } catch {
    return false;
  }
}
