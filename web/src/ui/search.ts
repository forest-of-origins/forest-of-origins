import type { ResolvedBundle } from "../generated/ResolvedBundle";
import { buildEvidenceReverseIndex } from "./evidence";

export type SearchEntryKind =
  | "root"
  | "clade"
  | "composite"
  | "condition"
  | "appendix"
  | "vernacular"
  | "evidence"
  | "guild"
  | "substrate";

export interface SearchEntry {
  id: string;
  kind: SearchEntryKind;
  badge: string;
  title: string;
  subtitle: string;
  meta: string;
  normalizedPrimary: string;
  normalizedId: string;
  normalizedHaystack: string;
}

export interface SearchResultSet {
  total: number;
  items: SearchEntry[];
}

export function normalizeText(value: string): string {
  return value
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase()
    .trim();
}

function buildEntry(params: {
  id: string;
  kind: SearchEntryKind;
  badge: string;
  title: string;
  subtitle: string;
  meta: string;
  extra: string[];
}): SearchEntry {
  const { id, kind, badge, title, subtitle, meta, extra } = params;
  return {
    id,
    kind,
    badge,
    title,
    subtitle,
    meta,
    normalizedPrimary: normalizeText(`${title} ${subtitle}`),
    normalizedId: normalizeText(id),
    normalizedHaystack: normalizeText([id, badge, title, subtitle, meta, ...extra].join(" ")),
  };
}

export function buildSearchIndex(bundle: ResolvedBundle): SearchEntry[] {
  const entries: SearchEntry[] = [];
  const guildMap = new Map(bundle.guilds.map((g) => [g.id, g]));
  const agentMap = new Map(bundle.agents.map((a) => [a.id, a]));
  const substrateMap = new Map(bundle.substrates.map((s) => [s.code, s]));

  const activeSubstrates = new Set<string>();
  bundle.roots.forEach((r) => activeSubstrates.add(r.primary_substrate));
  bundle.clades.forEach((c) => activeSubstrates.add(c.substrate));
  bundle.appendices.forEach((a) => activeSubstrates.add(a.substrate));

  for (const root of bundle.roots) {
    entries.push(
      buildEntry({
        id: root.id,
        kind: "root",
        badge: "ROOT",
        title: root.name_zh ?? root.name,
        subtitle: root.name,
        meta: `${root.id} · ${root.primary_substrate}`,
        extra: [root.native_environment, root.origin.origin_class, root.epistemic.status, root.summary],
      }),
    );
  }

  for (const clade of bundle.clades) {
    const guildTexts = clade.guild_ids.flatMap((gid) => {
      const g = guildMap.get(gid);
      return g ? [g.label, g.label_zh ?? ""] : [gid];
    });
    const sub = substrateMap.get(clade.substrate);
    entries.push(
      buildEntry({
        id: clade.id,
        kind: "clade",
        badge: "CLADE",
        title: clade.name_zh ?? clade.name,
        subtitle: clade.name,
        meta: `${clade.id} · ${clade.substrate}`,
        extra: [
          clade.root_id,
          clade.environment,
          clade.epistemic.status,
          sub?.label_zh ?? "",
          clade.summary,
          ...guildTexts,
        ],
      }),
    );
  }

  for (const composite of bundle.composites) {
    const guildTexts = composite.guild_ids.flatMap((gid) => {
      const g = guildMap.get(gid);
      return g ? [g.label, g.label_zh ?? ""] : [gid];
    });
    entries.push(
      buildEntry({
        id: composite.id,
        kind: "composite",
        badge: "COMP",
        title: composite.name_zh ?? composite.name,
        subtitle: composite.name,
        meta: `${composite.id} · ${composite.kind}`,
        extra: [
          composite.epistemic.status,
          composite.summary,
          ...composite.components.map((c) => `${c.entity.component_id} ${c.role}`),
          ...guildTexts,
        ],
      }),
    );
  }

  for (const condition of bundle.conditions) {
    const guildTexts = condition.guild_ids.flatMap((gid) => {
      const g = guildMap.get(gid);
      return g ? [g.label, g.label_zh ?? ""] : [gid];
    });
    const kindExtras: string[] = [condition.kind.condition_type];
    if (condition.kind.condition_type === "AGENT_INDUCED_STATE") {
      const agent = agentMap.get(condition.kind.causal_agent_id);
      kindExtras.push(condition.kind.causal_agent_id);
      if (agent) {
        kindExtras.push(agent.name, agent.name_zh ?? "", agent.mechanism);
      }
    } else if (condition.kind.condition_type === "PHENOTYPIC_PLASTICITY") {
      kindExtras.push(condition.kind.trigger);
    }

    entries.push(
      buildEntry({
        id: condition.id,
        kind: "condition",
        badge: "COND",
        title: condition.name_zh ?? condition.name,
        subtitle: condition.name,
        meta: `${condition.id} · ${condition.kind.condition_type}`,
        extra: [condition.epistemic.status, condition.summary, ...kindExtras, ...guildTexts],
      }),
    );
  }

  for (const appendix of bundle.appendices) {
    const sub = substrateMap.get(appendix.substrate);
    entries.push(
      buildEntry({
        id: appendix.id,
        kind: "appendix",
        badge: "APDX",
        title: appendix.name_zh ?? appendix.name,
        subtitle: appendix.name,
        meta: `${appendix.id} · ${appendix.category}`,
        extra: [
          appendix.substrate,
          appendix.environment,
          appendix.epistemic.status,
          sub?.label_zh ?? "",
          appendix.summary,
        ],
      }),
    );
  }

  for (const v of bundle.vernaculars) {
    entries.push(
      buildEntry({
        id: v.id,
        kind: "vernacular",
        badge: "TERM",
        title: v.term,
        subtitle: v.language_or_culture,
        meta: `${v.id} · ${v.computed_phylogenetic_grade}`,
        extra: v.mappings.flatMap((m) => [
          m.target.target_id,
          m.era_span.label,
          m.notes ?? "",
        ]),
      }),
    );
  }

  const evidenceIndex = buildEvidenceReverseIndex(bundle);
  for (const ev of bundle.evidence) {
    const rev = evidenceIndex.get(ev.id);
    const count = rev?.totalCitations ?? 0;
    entries.push(
      buildEntry({
        id: ev.id,
        kind: "evidence",
        badge: "EVID",
        title: ev.title,
        subtitle: ev.culture_or_region ?? ev.source_kind,
        meta: `${ev.id} · ${ev.source_kind} · ${count} refs`,
        extra: [
          ev.citation ?? "",
          ev.summary,
          ev.culture_or_region ?? "",
          ...(rev?.graphNodeIds ?? []),
        ],
      }),
    );
  }

  for (const guild of bundle.guilds) {
    entries.push(
      buildEntry({
        id: guild.id,
        kind: "guild",
        badge: "GUILD",
        title: guild.label_zh ?? guild.label,
        subtitle: guild.label,
        meta: `${guild.id} · L3 Filter`,
        extra: [guild.description],
      }),
    );
  }

  for (const sub of bundle.substrates) {
    if (!activeSubstrates.has(sub.code)) {
      continue;
    }
    entries.push(
      buildEntry({
        id: sub.code,
        kind: "substrate",
        badge: "SUB",
        title: sub.label_zh,
        subtitle: sub.code,
        meta: "L0 Substrate Filter",
        extra: [sub.description, ...sub.examples],
      }),
    );
  }

  return entries;
}

export function searchAtlasIndex(
  entries: SearchEntry[],
  query: string,
  limit = 12,
): SearchResultSet {
  const normalizedQuery = normalizeText(query);
  if (!normalizedQuery) {
    return { total: 0, items: [] };
  }
  const tokens = normalizedQuery.split(/\s+/).filter(Boolean);
  if (tokens.length === 0) {
    return { total: 0, items: [] };
  }

  const scored: Array<{ entry: SearchEntry; score: number }> = [];
  for (const entry of entries) {
    const matchesAll = tokens.every((token) => entry.normalizedHaystack.includes(token));
    if (!matchesAll) {
      continue;
    }

    const metaNorm = normalizeText(entry.meta);
    let score = 25;
    if (entry.normalizedId === normalizedQuery) {
      score = 100;
    } else if (
      entry.normalizedPrimary.startsWith(normalizedQuery) ||
      entry.normalizedPrimary.split(/[\s/()（）・]+/).some((seg) => seg.startsWith(normalizedQuery))
    ) {
      score = 80;
    } else if (entry.normalizedPrimary.includes(normalizedQuery)) {
      score = 60;
    } else if (entry.normalizedId.includes(normalizedQuery) || metaNorm.includes(normalizedQuery)) {
      score = 45;
    }

    scored.push({ entry, score });
  }

  scored.sort((a, b) => {
    if (b.score !== a.score) {
      return b.score - a.score;
    }
    return a.entry.id.localeCompare(b.entry.id);
  });

  return {
    total: scored.length,
    items: scored.slice(0, limit).map((s) => s.entry),
  };
}
