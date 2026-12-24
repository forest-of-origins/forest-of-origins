import type { ElementDefinition } from "cytoscape";
import type { ResolvedBundle } from "../generated/ResolvedBundle";

export type NodeKind =
  | "root"
  | "clade"
  | "composite"
  | "condition"
  | "appendix"
  | "l2-tray";

export type EdgeLayerKind = "backbone" | "reticulate" | "structural";

export const L2_TRAY_ID = "__l2_tray__";

interface PositionedBox {
  id: string;
  width: number;
  height: number;
  nodes: Array<{ id: string; relX: number; relY: number }>;
}

const NODE_W = 196;
const NODE_H = 54;
const COL_GAP = 26;
const ROW_GAP = 42;
const ROOT_PAD_X = 34;
const ROOT_PAD_TOP = 56;
const ROOT_PAD_BOTTOM = 28;
const BOX_GAP_X = 56;
const BOX_GAP_Y = 92;
const MAX_ROW_WIDTH = 1540;
const L2_CELL_W = 216;
const L2_COL_GAP = 44;
const L2_ROW_GAP = 110;
const MAX_L2_PER_ROW = 5;

function shortLabel(name: string, nameZh: string | null): string {
  return nameZh ? `${nameZh}\n${name}` : name;
}

function layoutRootBox(
  rootId: string,
  cladeIds: string[],
  backboneEdges: Array<{ src: string; dst: string }>,
): PositionedBox {
  const cladeSet = new Set(cladeIds);
  const parents = new Map<string, string[]>();
  const children = new Map<string, string[]>();

  for (const id of cladeIds) {
    parents.set(id, []);
    children.set(id, []);
  }
  for (const edge of backboneEdges) {
    if (cladeSet.has(edge.src) && cladeSet.has(edge.dst)) {
      parents.get(edge.dst)?.push(edge.src);
      children.get(edge.src)?.push(edge.dst);
    }
  }

  // Compute topological depth (longest path from root-level clades).
  const depth = new Map<string, number>();
  const visit = (id: string, stack: Set<string>): number => {
    const cached = depth.get(id);
    if (cached !== undefined) {
      return cached;
    }
    if (stack.has(id)) {
      return 0;
    }
    stack.add(id);
    const parentList = parents.get(id) ?? [];
    const d =
      parentList.length === 0
        ? 0
        : Math.max(...parentList.map((p) => visit(p, stack) + 1));
    stack.delete(id);
    depth.set(id, d);
    return d;
  };

  for (const id of cladeIds) {
    visit(id, new Set());
  }

  const layers = new Map<number, string[]>();
  let maxDepth = 0;
  for (const id of cladeIds) {
    const d = depth.get(id) ?? 0;
    if (d > maxDepth) {
      maxDepth = d;
    }
    const list = layers.get(d) ?? [];
    list.push(id);
    layers.set(d, list);
  }

  let widestCount = 1;
  for (const list of layers.values()) {
    list.sort();
    if (list.length > widestCount) {
      widestCount = list.length;
    }
  }

  const innerW = widestCount * NODE_W + Math.max(0, widestCount - 1) * COL_GAP;
  const innerH =
    (maxDepth + 1) * NODE_H + Math.max(0, maxDepth) * ROW_GAP;

  const nodes: Array<{ id: string; relX: number; relY: number }> = [];
  for (let d = 0; d <= maxDepth; d += 1) {
    const list = layers.get(d) ?? [];
    const rowW = list.length * NODE_W + Math.max(0, list.length - 1) * COL_GAP;
    const startX = -rowW / 2 + NODE_W / 2;
    const y = d * (NODE_H + ROW_GAP) + NODE_H / 2;
    list.forEach((id, idx) => {
      nodes.push({
        id,
        relX: startX + idx * (NODE_W + COL_GAP),
        relY: y,
      });
    });
  }

  return {
    id: rootId,
    width: Math.max(300, innerW + ROOT_PAD_X * 2),
    height: Math.max(128, innerH + ROOT_PAD_TOP + ROOT_PAD_BOTTOM),
    nodes,
  };
}

/**
 * Builds deterministic Cytoscape elements separating independent `OriginRoot`
 * compound frames (`AX-02`) from the L2 states/composites/appendix tray.
 */
export function buildForestElements(bundle: ResolvedBundle): ElementDefinition[] {
  const elements: ElementDefinition[] = [];
  const cladesByRoot = new Map<string, string[]>();

  for (const root of bundle.roots) {
    cladesByRoot.set(root.id, []);
  }
  for (const clade of bundle.clades) {
    const list = cladesByRoot.get(clade.root_id) ?? [];
    list.push(clade.id);
    cladesByRoot.set(clade.root_id, list);
  }

  const backboneCladeEdges = bundle.edges
    .filter(
      (e) =>
        e.source.source_type === "Clade" &&
        (e.edge_type === "VERTICAL_DESCENT" ||
          e.edge_type === "HYBRID_ORIGIN" ||
          e.edge_type === "MEMETIC_BRANCH"),
    )
    .map((e) => ({ src: e.source.source_id, dst: e.target_id }));

  const boxes = bundle.roots.map((root) =>
    layoutRootBox(root.id, cladesByRoot.get(root.id) ?? [], backboneCladeEdges),
  );

  // Pack root boxes into balanced rows.
  const rows: PositionedBox[][] = [];
  let currentRow: PositionedBox[] = [];
  let currentW = 0;

  for (const box of boxes) {
    const nextW =
      currentRow.length === 0 ? box.width : currentW + BOX_GAP_X + box.width;
    if (currentRow.length > 0 && nextW > MAX_ROW_WIDTH) {
      rows.push(currentRow);
      currentRow = [box];
      currentW = box.width;
    } else {
      currentRow.push(box);
      currentW = nextW;
    }
  }
  if (currentRow.length > 0) {
    rows.push(currentRow);
  }

  const cladeMap = new Map(bundle.clades.map((c) => [c.id, c]));
  let cursorY = 0;

  for (const row of rows) {
    const rowWidth =
      row.reduce((acc, b) => acc + b.width, 0) +
      Math.max(0, row.length - 1) * BOX_GAP_X;
    const rowHeight = Math.max(...row.map((b) => b.height));
    let cursorX = -rowWidth / 2;

    for (const box of row) {
      const root = bundle.roots.find((r) => r.id === box.id);
      if (!root) {
        continue;
      }
      const centerX = cursorX + box.width / 2;
      const topY = cursorY + (rowHeight - box.height) / 2;

      elements.push({
        data: {
          id: root.id,
          label: `${root.name_zh ?? root.name}  [${root.name}]`,
          kind: "root" satisfies NodeKind,
          substrate: root.primary_substrate,
          guilds: [],
        },
      });

      for (const item of box.nodes) {
        const clade = cladeMap.get(item.id);
        if (!clade) {
          continue;
        }
        elements.push({
          data: {
            id: clade.id,
            parent: root.id,
            label: shortLabel(clade.name, clade.name_zh),
            kind: "clade" satisfies NodeKind,
            substrate: clade.substrate,
            guilds: clade.guild_ids,
            epistemicStatus: clade.epistemic.status,
          },
          position: {
            x: centerX + item.relX,
            y: topY + ROOT_PAD_TOP + item.relY,
          },
        });
      }

      cursorX += box.width + BOX_GAP_X;
    }

    cursorY += rowHeight + BOX_GAP_Y;
  }

  // L2 tray below independent origin roots, grouped into semantic rows.
  type L2Item = {
    id: string;
    label: string;
    kind: NodeKind;
    substrate: string;
    guilds: string[];
  };

  const appendixMap = new Map(bundle.appendices.map((a) => [a.id, a]));
  const chunkRows = (items: L2Item[]): L2Item[][] => {
    const out: L2Item[][] = [];
    for (let i = 0; i < items.length; i += MAX_L2_PER_ROW) {
      out.push(items.slice(i, i + MAX_L2_PER_ROW));
    }
    return out;
  };

  const compositeItems: L2Item[] = bundle.composites.map((composite) => ({
    id: composite.id,
    label: shortLabel(composite.name, composite.name_zh),
    kind: "composite",
    substrate: "COMPOSITE",
    guilds: composite.guild_ids,
  }));
  const conditionItems: L2Item[] = bundle.conditions.map((condition) => ({
    id: condition.id,
    label: shortLabel(condition.name, condition.name_zh),
    kind: "condition",
    substrate: "OVERLAY",
    guilds: condition.guild_ids,
  }));
  const appendixItems: L2Item[] = bundle.appendices.map((appendix) => ({
    id: appendix.id,
    label: shortLabel(appendix.name, appendix.name_zh),
    kind: "appendix",
    substrate: appendix.substrate,
    guilds: [],
  }));

  const l2Rows: L2Item[][] = [
    ...chunkRows(compositeItems),
    ...chunkRows(conditionItems),
    ...chunkRows(appendixItems),
  ];

  if (l2Rows.length > 0) {
    elements.push({
      data: {
        id: L2_TRAY_ID,
        label: "L2 狀態疊層・複合體・非生命附錄 (Conditions / Composites / Appendix)",
        kind: "l2-tray" satisfies NodeKind,
        substrate: "",
        guilds: [],
      },
    });

    const baseL2Y = cursorY + 95;
    l2Rows.forEach((rowItems, rowIdx) => {
      const totalW =
        rowItems.length * L2_CELL_W + Math.max(0, rowItems.length - 1) * L2_COL_GAP;
      const startX = -totalW / 2 + L2_CELL_W / 2;
      const rowY = baseL2Y + rowIdx * L2_ROW_GAP;

      rowItems.forEach((item, colIdx) => {
        elements.push({
          data: {
            id: item.id,
            parent: L2_TRAY_ID,
            label: item.label,
            kind: item.kind,
            substrate: item.substrate,
            guilds: item.guilds,
          },
          position: {
            x: startX + colIdx * (L2_CELL_W + L2_COL_GAP),
            y: rowY,
          },
        });
      });
    });
  }

  // L1 phylogenetic edges (skip Root -> Clade edges to reduce clutter inside frames; show Clade/Composite edges).
  for (const edge of bundle.edges) {
    if (edge.source.source_type === "Root") {
      continue;
    }
    const isBackbone =
      edge.edge_type === "VERTICAL_DESCENT" ||
      edge.edge_type === "HYBRID_ORIGIN" ||
      edge.edge_type === "MEMETIC_BRANCH";
    const layer: EdgeLayerKind = isBackbone ? "backbone" : "reticulate";

    elements.push({
      data: {
        id: edge.id,
        source: edge.source.source_id,
        target: edge.target_id,
        label: edge.edge_type.replaceAll("_", " "),
        edgeType: edge.edge_type,
        layer,
        isL1: true,
      },
    });
  }

  // L2 structural reference edges (toggled with L2 layer).
  for (const composite of bundle.composites) {
    for (const comp of composite.components) {
      elements.push({
        data: {
          id: `struct-${composite.id}-${comp.entity.component_id}`,
          source: composite.id,
          target: comp.entity.component_id,
          label: "component",
          edgeType: "COMPONENT",
          layer: "structural" satisfies EdgeLayerKind,
          isL1: false,
        },
      });
    }
  }
  for (const condition of bundle.conditions) {
    for (const hostId of condition.kind.eligible_host_clade_ids) {
      elements.push({
        data: {
          id: `struct-${condition.id}-${hostId}`,
          source: condition.id,
          target: hostId,
          label: "overlays host",
          edgeType: "ELIGIBLE_HOST",
          layer: "structural" satisfies EdgeLayerKind,
          isL1: false,
        },
      });
    }
  }
  for (const appendix of bundle.appendices) {
    if (appendix.derived_from_clade_id && appendixMap.has(appendix.id)) {
      elements.push({
        data: {
          id: `struct-${appendix.id}-${appendix.derived_from_clade_id}`,
          source: appendix.id,
          target: appendix.derived_from_clade_id,
          label: "derived from",
          edgeType: "DERIVED_FROM",
          layer: "structural" satisfies EdgeLayerKind,
          isL1: false,
        },
      });
    }
  }

  return elements;
}
