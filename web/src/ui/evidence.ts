import type { EpistemicProfile } from "../generated/EpistemicProfile";
import type { EvidenceRecord } from "../generated/EvidenceRecord";
import type { ResolvedBundle } from "../generated/ResolvedBundle";

export interface EvidenceEntityRef {
  id: string;
  layer: "L1" | "L2";
  kind: "root" | "clade" | "edge" | "composite" | "agent" | "condition" | "appendix";
  name: string;
  nameZh: string | null;
}

export interface EvidenceVernacularRef {
  vernacularId: string;
  term: string;
  eraLabel: string;
  targetId: string;
  targetType: string;
}

export interface EvidenceCitationBundle {
  record: EvidenceRecord;
  roots: EvidenceEntityRef[];
  clades: EvidenceEntityRef[];
  edges: EvidenceEntityRef[];
  composites: EvidenceEntityRef[];
  agents: EvidenceEntityRef[];
  conditions: EvidenceEntityRef[];
  appendices: EvidenceEntityRef[];
  vernacularMappings: EvidenceVernacularRef[];
  totalCitations: number;
  hasL2Target: boolean;
  graphNodeIds: string[];
}

function evidenceIdsOf(epistemic: EpistemicProfile): string[] {
  if (epistemic.status === "SYNONYM_DEPRECATED") {
    return [];
  }
  return epistemic.evidence_ids;
}

export function buildEvidenceReverseIndex(
  bundle: ResolvedBundle,
): Map<string, EvidenceCitationBundle> {
  const index = new Map<string, EvidenceCitationBundle>();
  const nodeSets = new Map<string, Set<string>>();

  const sortedRecords = [...bundle.evidence].sort((a, b) => a.id.localeCompare(b.id));
  for (const record of sortedRecords) {
    index.set(record.id, {
      record,
      roots: [],
      clades: [],
      edges: [],
      composites: [],
      agents: [],
      conditions: [],
      appendices: [],
      vernacularMappings: [],
      totalCitations: 0,
      hasL2Target: false,
      graphNodeIds: [],
    });
    nodeSets.set(record.id, new Set());
  }

  const addNode = (evId: string, nodeId: string): void => {
    nodeSets.get(evId)?.add(nodeId);
  };

  for (const root of bundle.roots) {
    for (const evId of new Set(evidenceIdsOf(root.epistemic))) {
      const entry = index.get(evId);
      if (entry) {
        entry.roots.push({
          id: root.id,
          layer: "L1",
          kind: "root",
          name: root.name,
          nameZh: root.name_zh,
        });
        addNode(evId, root.id);
      }
    }
  }

  for (const clade of bundle.clades) {
    for (const evId of new Set(evidenceIdsOf(clade.epistemic))) {
      const entry = index.get(evId);
      if (entry) {
        entry.clades.push({
          id: clade.id,
          layer: "L1",
          kind: "clade",
          name: clade.name,
          nameZh: clade.name_zh,
        });
        addNode(evId, clade.id);
      }
    }
  }

  for (const edge of bundle.edges) {
    for (const evId of new Set(evidenceIdsOf(edge.epistemic))) {
      const entry = index.get(evId);
      if (entry) {
        entry.edges.push({
          id: edge.id,
          layer: "L1",
          kind: "edge",
          name: `${edge.edge_type}: ${edge.source.source_id} → ${edge.target_id}`,
          nameZh: null,
        });
        addNode(evId, edge.target_id);
        if (edge.source.source_type === "Clade" || edge.source.source_type === "Composite") {
          addNode(evId, edge.source.source_id);
          if (edge.source.source_type === "Composite") {
            entry.hasL2Target = true;
          }
        }
      }
    }
  }

  for (const comp of bundle.composites) {
    for (const evId of new Set(evidenceIdsOf(comp.epistemic))) {
      const entry = index.get(evId);
      if (entry) {
        entry.composites.push({
          id: comp.id,
          layer: "L2",
          kind: "composite",
          name: comp.name,
          nameZh: comp.name_zh,
        });
        entry.hasL2Target = true;
        addNode(evId, comp.id);
      }
    }
  }

  for (const agent of bundle.agents) {
    for (const evId of new Set(evidenceIdsOf(agent.epistemic))) {
      const entry = index.get(evId);
      if (entry) {
        entry.agents.push({
          id: agent.id,
          layer: "L2",
          kind: "agent",
          name: agent.name,
          nameZh: agent.name_zh,
        });
        if (agent.origin_clade_id) {
          addNode(evId, agent.origin_clade_id);
        }
      }
    }
  }

  for (const cond of bundle.conditions) {
    for (const evId of new Set(evidenceIdsOf(cond.epistemic))) {
      const entry = index.get(evId);
      if (entry) {
        entry.conditions.push({
          id: cond.id,
          layer: "L2",
          kind: "condition",
          name: cond.name,
          nameZh: cond.name_zh,
        });
        entry.hasL2Target = true;
        addNode(evId, cond.id);
      }
    }
  }

  for (const app of bundle.appendices) {
    for (const evId of new Set(evidenceIdsOf(app.epistemic))) {
      const entry = index.get(evId);
      if (entry) {
        entry.appendices.push({
          id: app.id,
          layer: "L2",
          kind: "appendix",
          name: app.name,
          nameZh: app.name_zh,
        });
        entry.hasL2Target = true;
        addNode(evId, app.id);
      }
    }
  }

  for (const v of bundle.vernaculars) {
    for (const m of v.mappings) {
      for (const evId of new Set(m.evidence_ids)) {
        const entry = index.get(evId);
        if (entry) {
          entry.vernacularMappings.push({
            vernacularId: v.id,
            term: v.term,
            eraLabel: m.era_span.label,
            targetId: m.target.target_id,
            targetType: m.target.target_type,
          });
          if (m.target.target_type !== "Clade") {
            entry.hasL2Target = true;
          }
          addNode(evId, m.target.target_id);
        }
      }
    }
  }

  for (const [evId, entry] of index.entries()) {
    entry.roots.sort((a, b) => a.id.localeCompare(b.id));
    entry.clades.sort((a, b) => a.id.localeCompare(b.id));
    entry.edges.sort((a, b) => a.id.localeCompare(b.id));
    entry.composites.sort((a, b) => a.id.localeCompare(b.id));
    entry.agents.sort((a, b) => a.id.localeCompare(b.id));
    entry.conditions.sort((a, b) => a.id.localeCompare(b.id));
    entry.appendices.sort((a, b) => a.id.localeCompare(b.id));
    entry.vernacularMappings.sort(
      (a, b) =>
        a.vernacularId.localeCompare(b.vernacularId) ||
        a.targetId.localeCompare(b.targetId),
    );
    entry.totalCitations =
      entry.roots.length +
      entry.clades.length +
      entry.edges.length +
      entry.composites.length +
      entry.agents.length +
      entry.conditions.length +
      entry.appendices.length +
      entry.vernacularMappings.length;
    entry.graphNodeIds = [...(nodeSets.get(evId) ?? [])].sort();
  }

  return index;
}
