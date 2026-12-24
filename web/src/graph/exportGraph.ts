import type { Core, EdgeSingular, NodeSingular } from "cytoscape";

function escXml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&apos;");
}

function triggerDownload(href: string, filename: string, revoke = false): void {
  const link = document.createElement("a");
  link.href = href;
  link.download = filename;
  link.rel = "noopener";
  document.body.appendChild(link);
  link.click();
  link.remove();
  if (revoke) {
    window.setTimeout(() => URL.revokeObjectURL(href), 1000);
  }
}

function renderMultilineText(
  x: number,
  y: number,
  text: string,
  opts: {
    fill: string;
    fontSize: number;
    fontFamily: string;
    fontWeight?: string;
    lineHeight?: number;
  },
): string {
  const lines = text.split("\n").filter((l) => l.length > 0);
  const lineH = opts.lineHeight ?? opts.fontSize * 1.28;
  const startY = y - ((lines.length - 1) * lineH) / 2;
  const weightAttr = opts.fontWeight ? ` font-weight="${opts.fontWeight}"` : "";
  const tspans = lines
    .map(
      (line, idx) =>
        `<tspan x="${x.toFixed(1)}" y="${(startY + idx * lineH).toFixed(1)}">${escXml(line)}</tspan>`,
    )
    .join("");
  return `<text text-anchor="middle" dominant-baseline="central" fill="${opts.fill}" font-family="${escXml(opts.fontFamily)}" font-size="${opts.fontSize}"${weightAttr}>${tspans}</text>`;
}

function drawFrame(node: NodeSingular): string {
  const bb = node.boundingBox({ includeLabels: false });
  const kind = String(node.data("kind") ?? "");
  const label = String(node.data("label") ?? "");

  if (kind === "root") {
    const labelY = bb.y1 + 18;
    const labelX = (bb.x1 + bb.x2) / 2;
    const haloW = Math.min(bb.w - 16, Math.max(120, label.length * 9.5 + 16));
    return [
      `<rect x="${bb.x1.toFixed(1)}" y="${bb.y1.toFixed(1)}" width="${bb.w.toFixed(1)}" height="${bb.h.toFixed(1)}" rx="10" fill="#11241e" fill-opacity="0.92" stroke="#e5b567" stroke-opacity="0.52" stroke-width="1.5" />`,
      `<rect x="${(labelX - haloW / 2).toFixed(1)}" y="${(labelY - 10).toFixed(1)}" width="${haloW.toFixed(1)}" height="20" rx="3" fill="#0e1f1a" fill-opacity="0.94" />`,
      `<text x="${labelX.toFixed(1)}" y="${labelY.toFixed(1)}" text-anchor="middle" dominant-baseline="central" fill="#e5b567" font-family="Cormorant Garamond, Noto Serif TC, Georgia, serif" font-size="13.5" font-weight="700">${escXml(label)}</text>`,
    ].join("");
  }

  const labelY = bb.y1 + 17;
  const labelX = (bb.x1 + bb.x2) / 2;
  return [
    `<rect x="${bb.x1.toFixed(1)}" y="${bb.y1.toFixed(1)}" width="${bb.w.toFixed(1)}" height="${bb.h.toFixed(1)}" rx="10" fill="#0e1d19" fill-opacity="0.88" stroke="#7c9087" stroke-opacity="0.55" stroke-width="1" stroke-dasharray="6 4" />`,
    `<text x="${labelX.toFixed(1)}" y="${labelY.toFixed(1)}" text-anchor="middle" dominant-baseline="central" fill="#a8b8b0" font-family="Inter, Noto Sans TC, sans-serif" font-size="11" font-weight="600">${escXml(label)}</text>`,
  ].join("");
}

function drawEdge(edge: EdgeSingular): string {
  const layer = String(edge.data("layer") ?? "backbone");
  const edgeType = String(edge.data("edgeType") ?? "");
  const label = String(edge.data("label") ?? "");
  const dimmed = edge.hasClass("dimmed");
  const selected = edge.hasClass("selected-edge");

  let src = edge.source().position();
  let dst = edge.target().position();
  try {
    src = edge.sourceEndpoint();
    dst = edge.targetEndpoint();
  } catch {
    // Keep node center fallback if endpoint geometry is unavailable.
  }

  let stroke = "#7fd1b9";
  let width = 2.2;
  let dash = "";
  let opacity = layer === "structural" ? 0.38 : 1;
  let marker = "url(#arrow-backbone)";

  if (edgeType === "HYBRID_ORIGIN") {
    stroke = "#9be0b0";
    width = 2.4;
    marker = "url(#arrow-hybrid)";
  } else if (layer === "reticulate") {
    stroke = "#e5b567";
    width = 2;
    dash = ` stroke-dasharray="6 4"`;
    marker = "url(#arrow-reticulate)";
  } else if (layer === "structural") {
    stroke = "#7c9087";
    width = 1.25;
    dash = ` stroke-dasharray="2 4"`;
    marker = "url(#arrow-structural)";
  }

  if (selected) {
    stroke = "#e8efe9";
    width = 3.2;
    opacity = 1;
    marker = "url(#arrow-selected)";
  } else if (dimmed) {
    opacity = 0.16;
  }

  let ctrlX = (src.x + dst.x) / 2;
  let ctrlY = (src.y + dst.y) / 2;
  let isCurved = false;
  try {
    const cps = edge.controlPoints();
    if (cps.length > 0 && Number.isFinite(cps[0].x) && Number.isFinite(cps[0].y)) {
      ctrlX = cps[0].x;
      ctrlY = cps[0].y;
      isCurved = true;
    }
  } catch {
    // Straight edge fallback when controlPoints() is unavailable.
  }

  if (!isCurved && layer === "reticulate") {
    const dx = dst.x - src.x;
    const dy = dst.y - src.y;
    const len = Math.hypot(dx, dy) || 1;
    ctrlX = (src.x + dst.x) / 2 - (dy / len) * 24;
    ctrlY = (src.y + dst.y) / 2 + (dx / len) * 24;
    isCurved = true;
  }

  const d = isCurved
    ? `M ${src.x.toFixed(1)} ${src.y.toFixed(1)} Q ${ctrlX.toFixed(1)} ${ctrlY.toFixed(1)} ${dst.x.toFixed(1)} ${dst.y.toFixed(1)}`
    : `M ${src.x.toFixed(1)} ${src.y.toFixed(1)} L ${dst.x.toFixed(1)} ${dst.y.toFixed(1)}`;

  const parts = [
    `<path d="${d}" fill="none" stroke="${stroke}" stroke-width="${width}" stroke-opacity="${opacity.toFixed(2)}"${dash} marker-end="${marker}" />`,
  ];

  if (label && (layer === "reticulate" || edgeType === "HYBRID_ORIGIN")) {
    const textLabel = edgeType === "HYBRID_ORIGIN" ? "HYBRID" : label;
    const lx = isCurved ? 0.25 * src.x + 0.5 * ctrlX + 0.25 * dst.x : (src.x + dst.x) / 2;
    const ly = isCurved ? 0.25 * src.y + 0.5 * ctrlY + 0.25 * dst.y : (src.y + dst.y) / 2;
    const pillW = Math.max(40, textLabel.length * 5.6 + 8);
    const labelColor = selected ? "#e8efe9" : stroke;
    parts.push(
      `<g opacity="${opacity.toFixed(2)}">`,
      `<rect x="${(lx - pillW / 2).toFixed(1)}" y="${(ly - 7).toFixed(1)}" width="${pillW.toFixed(1)}" height="14" rx="2" fill="#0e1f1a" fill-opacity="0.92" />`,
      `<text x="${lx.toFixed(1)}" y="${ly.toFixed(1)}" text-anchor="middle" dominant-baseline="central" fill="${labelColor}" font-family="JetBrains Mono, monospace" font-size="7.5">${escXml(textLabel)}</text>`,
      `</g>`,
    );
  }

  return parts.join("");
}

function drawLeafNode(node: NodeSingular): string {
  const pos = node.position();
  const kind = String(node.data("kind") ?? "clade");
  const label = String(node.data("label") ?? "");
  const status = String(node.data("epistemicStatus") ?? "");

  let w = 174;
  let h = 50;
  let fill = "#18332b";
  let stroke = "#7fd1b9";
  let strokeW = 1.5;
  let dash = "";
  let fontSize = 10;

  if (kind === "clade") {
    if (status === "INCERTAE_SEDIS") {
      fill = "#152a30";
      stroke = "#8cb4c9";
      dash = ` stroke-dasharray="5 3"`;
    } else if (status === "HYPOTHETICAL") {
      stroke = "#d99b52";
      dash = ` stroke-dasharray="5 3"`;
    }
  } else if (kind === "composite") {
    w = 208;
    h = 68;
    fill = "#262c1c";
    stroke = "#e5b567";
    fontSize = 9;
  } else if (kind === "condition") {
    w = 214;
    h = 90;
    fill = "#2a2318";
    stroke = "#d99b52";
    fontSize = 8.4;
  } else if (kind === "appendix") {
    w = 184;
    h = 54;
    fill = "#16262c";
    stroke = "#8cb4c9";
    fontSize = 9.2;
  }

  if (node.hasClass("highlighted")) {
    stroke = "#7fd1b9";
    strokeW = 2.8;
  }
  if (node.hasClass("mrca-focus")) {
    fill = "#244234";
    stroke = "#e5b567";
    strokeW = 3;
  }
  if (node.hasClass("selected-node")) {
    stroke = "#e8efe9";
    strokeW = 3.2;
  }
  const opacity = node.hasClass("dimmed") ? 0.2 : 1;

  const x = pos.x;
  const y = pos.y;
  const hw = w / 2;
  const hh = h / 2;
  let shapeSvg = "";

  if (kind === "composite") {
    const dx = hw * 0.52;
    const pts = [
      `${(x - dx).toFixed(1)},${(y - hh).toFixed(1)}`,
      `${(x + dx).toFixed(1)},${(y - hh).toFixed(1)}`,
      `${(x + hw).toFixed(1)},${y.toFixed(1)}`,
      `${(x + dx).toFixed(1)},${(y + hh).toFixed(1)}`,
      `${(x - dx).toFixed(1)},${(y + hh).toFixed(1)}`,
      `${(x - hw).toFixed(1)},${y.toFixed(1)}`,
    ].join(" ");
    shapeSvg = `<polygon points="${pts}" fill="${fill}" stroke="${stroke}" stroke-width="${strokeW}"${dash} />`;
  } else if (kind === "condition") {
    const pts = [
      `${x.toFixed(1)},${(y - hh).toFixed(1)}`,
      `${(x + hw).toFixed(1)},${y.toFixed(1)}`,
      `${x.toFixed(1)},${(y + hh).toFixed(1)}`,
      `${(x - hw).toFixed(1)},${y.toFixed(1)}`,
    ].join(" ");
    shapeSvg = `<polygon points="${pts}" fill="${fill}" stroke="${stroke}" stroke-width="${strokeW}"${dash} />`;
  } else if (kind === "appendix") {
    const c = 10;
    const pts = [
      `${(x - hw + c).toFixed(1)},${(y - hh).toFixed(1)}`,
      `${(x + hw - c).toFixed(1)},${(y - hh).toFixed(1)}`,
      `${(x + hw).toFixed(1)},${(y - hh + c).toFixed(1)}`,
      `${(x + hw).toFixed(1)},${(y + hh - c).toFixed(1)}`,
      `${(x + hw - c).toFixed(1)},${(y + hh).toFixed(1)}`,
      `${(x - hw + c).toFixed(1)},${(y + hh).toFixed(1)}`,
      `${(x - hw).toFixed(1)},${(y + hh - c).toFixed(1)}`,
      `${(x - hw).toFixed(1)},${(y - hh + c).toFixed(1)}`,
    ].join(" ");
    shapeSvg = `<polygon points="${pts}" fill="${fill}" stroke="${stroke}" stroke-width="${strokeW}"${dash} />`;
  } else {
    shapeSvg = `<rect x="${(x - hw).toFixed(1)}" y="${(y - hh).toFixed(1)}" width="${w}" height="${h}" rx="7" fill="${fill}" stroke="${stroke}" stroke-width="${strokeW}"${dash} />`;
  }

  const textSvg = renderMultilineText(x, y, label, {
    fill: "#e8efe9",
    fontSize,
    fontFamily: "Inter, Noto Sans TC, sans-serif",
  });

  return `<g opacity="${opacity.toFixed(2)}">${shapeSvg}${textSvg}</g>`;
}

/**
 * Generates a self-contained archival SVG snapshot of all currently visible Cytoscape elements.
 */
export function buildForestSvg(
  cy: Core,
  title = "《起源之林》 Forest of Origins · FOO-Spec",
): string {
  const visible = cy.elements(":visible");
  const bb = visible.empty()
    ? { x1: -400, y1: -200, x2: 400, y2: 200, w: 800, h: 400 }
    : visible.boundingBox({ includeLabels: true });

  const padSide = 60;
  const padTop = 92;
  const padBottom = 56;
  const viewX = bb.x1 - padSide;
  const viewY = bb.y1 - padTop;
  const width = Math.max(640, bb.w + padSide * 2);
  const height = Math.max(420, bb.h + padTop + padBottom);

  const frames = cy
    .nodes(":visible[kind = 'root'], :visible[kind = 'l2-tray']")
    .map((n) => drawFrame(n))
    .join("\n  ");

  const edges = cy
    .edges(":visible")
    .map((e) => drawEdge(e))
    .join("\n  ");

  const leaves = cy
    .nodes(":visible[kind != 'root'][kind != 'l2-tray']")
    .map((n) => drawLeafNode(n))
    .join("\n  ");

  return `<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="${viewX.toFixed(1)} ${viewY.toFixed(1)} ${width.toFixed(1)} ${height.toFixed(1)}" width="${Math.round(width)}" height="${Math.round(height)}" role="img" aria-label="${escXml(title)}">
  <defs>
    <marker id="arrow-backbone" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" refHeight="6" orient="auto-start-reverse">
      <path d="M 0 0 L 10 5 L 0 10 z" fill="#7fd1b9" />
    </marker>
    <marker id="arrow-hybrid" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" refHeight="6" orient="auto-start-reverse">
      <path d="M 0 0 L 10 5 L 0 10 z" fill="#9be0b0" />
    </marker>
    <marker id="arrow-reticulate" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" refHeight="7" orient="auto-start-reverse">
      <path d="M 0 1 L 9 5 L 0 9" fill="none" stroke="#e5b567" stroke-width="1.6" />
    </marker>
    <marker id="arrow-structural" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="5" refHeight="5" orient="auto-start-reverse">
      <path d="M 1 1 L 7 5 L 1 9" fill="none" stroke="#7c9087" stroke-width="1.5" />
    </marker>
    <marker id="arrow-selected" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" refHeight="6" orient="auto-start-reverse">
      <path d="M 0 0 L 10 5 L 0 10 z" fill="#e8efe9" />
    </marker>
  </defs>
  <rect x="${viewX.toFixed(1)}" y="${viewY.toFixed(1)}" width="${width.toFixed(1)}" height="${height.toFixed(1)}" fill="#0e1f1a" />
  <rect x="${(viewX + 14).toFixed(1)}" y="${(viewY + 14).toFixed(1)}" width="${(width - 28).toFixed(1)}" height="${(height - 28).toFixed(1)}" rx="12" fill="none" stroke="#e5b567" stroke-opacity="0.28" stroke-width="1.2" />
  <text x="${(viewX + 34).toFixed(1)}" y="${(viewY + 46).toFixed(1)}" fill="#e5b567" font-family="Cormorant Garamond, Noto Serif TC, Georgia, serif" font-size="22" font-weight="700">${escXml(title)}</text>
  <text x="${(viewX + width - 34).toFixed(1)}" y="${(viewY + 46).toFixed(1)}" text-anchor="end" fill="#7c9087" font-family="JetBrains Mono, monospace" font-size="11">Universal Naturalist Taxonomy &amp; Ontology Atlas</text>
  <g id="layer-frames">
  ${frames}
  </g>
  <g id="layer-edges">
  ${edges}
  </g>
  <g id="layer-nodes">
  ${leaves}
  </g>
</svg>
`;
}

export function exportForestSvg(
  cy: Core,
  filename = "forest-of-origins-atlas.svg",
): string {
  const svg = buildForestSvg(cy);
  const blob = new Blob([svg], { type: "image/svg+xml;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  triggerDownload(url, filename, true);
  return svg;
}

export function exportForestPng(
  cy: Core,
  filename = "forest-of-origins-atlas.png",
): Blob {
  const blob = cy.png({
    output: "blob",
    bg: "#0e1f1a",
    full: true,
    scale: 2,
  });
  const url = URL.createObjectURL(blob);
  triggerDownload(url, filename, true);
  return blob;
}
