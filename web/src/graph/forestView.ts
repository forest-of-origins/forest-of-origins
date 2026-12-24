import cytoscape, { type Core } from "cytoscape";
import type { ResolvedBundle } from "../generated/ResolvedBundle";
import { buildForestSvg, exportForestPng, exportForestSvg } from "./exportGraph";
import { buildForestElements, L2_TRAY_ID } from "./layout";

export interface SelectionEvent {
  type: "node" | "edge" | "empty";
  id: string | null;
  shiftKey: boolean;
}

export class ForestView {
  private readonly cy: Core;

  constructor(
    container: HTMLElement,
    bundle: ResolvedBundle,
    onSelect: (event: SelectionEvent) => void,
  ) {
    this.cy = cytoscape({
      container,
      elements: buildForestElements(bundle),
      layout: { name: "preset", fit: true, padding: 38 },
      minZoom: 0.25,
      maxZoom: 2.2,
      wheelSensitivity: 0.25,
      style: [
        {
          selector: "node[kind = 'root']",
          style: {
            shape: "round-rectangle",
            "background-color": "#11241e",
            "background-opacity": 0.9,
            "border-width": 1.5,
            "border-color": "#e5b567",
            "border-opacity": 0.52,
            padding: "30px",
            label: "data(label)",
            color: "#e5b567",
            "font-family":
              "Cormorant Garamond, Noto Serif TC, Georgia, serif",
            "font-size": 14,
            "font-weight": 700,
            "text-valign": "top",
            "text-halign": "center",
            "text-margin-y": -10,
            "text-wrap": "none",
            "text-background-color": "#0e1f1a",
            "text-background-opacity": 0.92,
            "text-background-padding": "3px",
          },
        },
        {
          selector: "node[kind = 'l2-tray']",
          style: {
            shape: "round-rectangle",
            "background-color": "#0e1d19",
            "background-opacity": 0.85,
            "border-width": 1,
            "border-style": "dashed",
            "border-color": "#7c9087",
            "border-opacity": 0.55,
            padding: "28px",
            label: "data(label)",
            color: "#a8b8b0",
            "font-family": "Inter, Noto Sans TC, sans-serif",
            "font-size": 11,
            "font-weight": 600,
            "text-valign": "top",
            "text-halign": "center",
            "text-margin-y": -9,
          },
        },
        {
          selector: "node[kind = 'clade']",
          style: {
            shape: "round-rectangle",
            width: 174,
            height: 50,
            "background-color": "#18332b",
            "border-width": 1.5,
            "border-color": "#7fd1b9",
            label: "data(label)",
            color: "#e8efe9",
            "font-family": "Inter, Noto Sans TC, sans-serif",
            "font-size": 10.5,
            "text-valign": "center",
            "text-halign": "center",
            "text-wrap": "wrap",
            "text-max-width": "156px",
            "line-height": 1.25,
          },
        },
        {
          selector: "node[epistemicStatus = 'INCERTAE_SEDIS']",
          style: {
            "border-color": "#8cb4c9",
            "border-style": "dashed",
            "background-color": "#152a30",
          },
        },
        {
          selector: "node[epistemicStatus = 'HYPOTHETICAL']",
          style: {
            "border-style": "dashed",
            "border-color": "#d99b52",
          },
        },
        {
          selector: "node[kind = 'composite']",
          style: {
            shape: "hexagon",
            width: 208,
            height: 68,
            "background-color": "#262c1c",
            "border-width": 1.5,
            "border-color": "#e5b567",
            label: "data(label)",
            color: "#e8efe9",
            "font-family": "Inter, Noto Sans TC, sans-serif",
            "font-size": 9,
            "text-valign": "center",
            "text-halign": "center",
            "text-wrap": "wrap",
            "text-max-width": "138px",
            "line-height": 1.25,
          },
        },
        {
          selector: "node[kind = 'condition']",
          style: {
            shape: "round-diamond",
            width: 214,
            height: 90,
            "background-color": "#2a2318",
            "border-width": 1.5,
            "border-color": "#d99b52",
            label: "data(label)",
            color: "#e8efe9",
            "font-family": "Inter, Noto Sans TC, sans-serif",
            "font-size": 8.4,
            "text-valign": "center",
            "text-halign": "center",
            "text-wrap": "wrap",
            "text-max-width": "116px",
            "line-height": 1.22,
          },
        },
        {
          selector: "node[kind = 'appendix']",
          style: {
            shape: "cut-rectangle",
            width: 184,
            height: 54,
            "background-color": "#16262c",
            "border-width": 1.5,
            "border-color": "#8cb4c9",
            label: "data(label)",
            color: "#e8efe9",
            "font-family": "Inter, Noto Sans TC, sans-serif",
            "font-size": 9.4,
            "text-valign": "center",
            "text-halign": "center",
            "text-wrap": "wrap",
            "text-max-width": "156px",
          },
        },
        {
          selector: "edge[layer = 'backbone']",
          style: {
            width: 2.2,
            "line-color": "#7fd1b9",
            "target-arrow-color": "#7fd1b9",
            "target-arrow-shape": "triangle",
            "arrow-scale": 0.9,
            "curve-style": "bezier",
          },
        },
        {
          selector: "edge[edgeType = 'HYBRID_ORIGIN']",
          style: {
            width: 2.4,
            "line-color": "#9be0b0",
            "line-style": "solid",
            "target-arrow-color": "#9be0b0",
            "target-arrow-shape": "triangle",
            label: "HYBRID",
            color: "#9be0b0",
            "font-family": "JetBrains Mono, monospace",
            "font-size": 7.5,
            "text-background-color": "#0e1f1a",
            "text-background-opacity": 0.92,
            "text-background-padding": "2px",
          },
        },
        {
          selector: "edge[layer = 'reticulate']",
          style: {
            width: 2,
            "line-color": "#e5b567",
            "line-style": "dashed",
            "line-dash-pattern": [6, 4],
            "target-arrow-color": "#e5b567",
            "target-arrow-shape": "vee",
            "arrow-scale": 0.95,
            "curve-style": "unbundled-bezier",
            "control-point-distances": [-28],
            "control-point-weights": [0.42],
            label: "data(label)",
            color: "#e5b567",
            "font-family": "JetBrains Mono, monospace",
            "font-size": 8,
            "text-margin-y": -6,
            "text-background-color": "#0e1f1a",
            "text-background-opacity": 0.92,
            "text-background-padding": "2px",
          },
        },
        {
          selector: "edge[layer = 'structural']",
          style: {
            width: 1.25,
            "line-color": "#7c9087",
            "line-style": "dotted",
            "target-arrow-color": "#7c9087",
            "target-arrow-shape": "chevron",
            "arrow-scale": 0.7,
            "curve-style": "bezier",
            opacity: 0.38,
          },
        },
        {
          selector: ".hidden-layer",
          style: {
            display: "none",
          },
        },
        {
          selector: ".dimmed",
          style: {
            opacity: 0.2,
          },
        },
        {
          selector: ".highlighted",
          style: {
            opacity: 1,
            "border-width": 2.8,
            "border-color": "#7fd1b9",
          },
        },
        {
          selector: ".mrca-focus",
          style: {
            opacity: 1,
            "border-width": 3,
            "border-color": "#e5b567",
            "background-color": "#244234",
          },
        },
        {
          selector: ".selected-node",
          style: {
            opacity: 1,
            "border-width": 3.2,
            "border-color": "#e8efe9",
          },
        },
        {
          selector: "edge.selected-edge",
          style: {
            width: 3.2,
            "line-color": "#e8efe9",
            "target-arrow-color": "#e8efe9",
            opacity: 1,
          },
        },
      ],
    });

    this.cy.on("tap", "node", (evt) => {
      const id = evt.target.id();
      if (id === L2_TRAY_ID) {
        return;
      }
      const shiftKey = Boolean(
        (evt.originalEvent as MouseEvent | undefined)?.shiftKey,
      );
      onSelect({ type: "node", id, shiftKey });
    });

    this.cy.on("tap", "edge", (evt) => {
      onSelect({ type: "edge", id: evt.target.id(), shiftKey: false });
    });

    this.cy.on("tap", (evt) => {
      if (evt.target === this.cy) {
        onSelect({ type: "empty", id: null, shiftKey: false });
      }
    });

    window.addEventListener("resize", () => {
      this.cy.resize();
      this.cy.fit(undefined, 36);
    });
  }

  public setReticulateVisible(visible: boolean): void {
    const edges = this.cy.edges("[layer = 'reticulate']");
    if (visible) {
      edges.removeClass("hidden-layer");
    } else {
      edges.addClass("hidden-layer");
    }
  }

  public setL2Visible(visible: boolean): void {
    const l2Nodes = this.cy.nodes(
      "[kind = 'l2-tray'], [kind = 'composite'], [kind = 'condition'], [kind = 'appendix']",
    );
    const structuralEdges = this.cy.edges("[layer = 'structural']");
    if (visible) {
      l2Nodes.removeClass("hidden-layer");
      structuralEdges.removeClass("hidden-layer");
    } else {
      l2Nodes.addClass("hidden-layer");
      structuralEdges.addClass("hidden-layer");
    }
  }

  public applyHighlight(options: {
    primaryIds: Set<string>;
    mrcaIds: Set<string>;
    selectedId: string | null;
    dimOthers: boolean;
  }): void {
    this.cy.elements().removeClass("dimmed highlighted mrca-focus selected-node selected-edge");

    const { primaryIds, mrcaIds, selectedId, dimOthers } = options;

    if (dimOthers) {
      this.cy.nodes("[kind != 'root'][kind != 'l2-tray']").forEach((node) => {
        const id = node.id();
        if (!primaryIds.has(id) && !mrcaIds.has(id) && id !== selectedId) {
          node.addClass("dimmed");
        }
      });
      this.cy.edges().forEach((edge) => {
        const src = edge.source().id();
        const dst = edge.target().id();
        const bothVisible =
          (primaryIds.has(src) || mrcaIds.has(src)) &&
          (primaryIds.has(dst) || mrcaIds.has(dst));
        if (!bothVisible && edge.id() !== selectedId) {
          edge.addClass("dimmed");
        }
      });
    }

    primaryIds.forEach((id) => {
      this.cy.getElementById(id).addClass("highlighted");
    });
    mrcaIds.forEach((id) => {
      this.cy.getElementById(id).addClass("mrca-focus");
    });

    if (selectedId) {
      const target = this.cy.getElementById(selectedId);
      target.nodes().addClass("selected-node");
      target.edges().addClass("selected-edge");
    }
  }

  public focusElement(id: string): void {
    const el = this.cy.getElementById(id);
    if (el.empty() || el.hasClass("hidden-layer")) {
      return;
    }
    this.cy.stop();
    if (el.data("kind") === "root") {
      const group = el.union(el.descendants(":visible"));
      this.cy.animate({
        fit: { eles: group, padding: 64 },
        duration: 240,
      });
      return;
    }
    const targetZoom = Math.min(1.25, Math.max(0.95, this.cy.zoom()));
    this.cy.animate({
      center: { eles: el },
      zoom: targetZoom,
      duration: 240,
    });
  }

  public focusElements(ids: Iterable<string>): void {
    const idList = [...new Set(ids)];
    let eles = this.cy.collection();
    for (const id of idList) {
      const el = this.cy.getElementById(id);
      if (!el.empty() && !el.hasClass("hidden-layer")) {
        eles = eles.union(el);
      }
    }
    if (eles.empty()) {
      this.fit();
      return;
    }
    if (eles.length === 1) {
      this.focusElement(eles[0].id());
      return;
    }
    this.cy.stop();
    this.cy.animate({
      fit: { eles, padding: 80 },
      duration: 260,
    });
  }

  public setBundle(bundle: ResolvedBundle): void {
    this.cy.stop();
    this.cy.elements().remove();
    this.cy.add(buildForestElements(bundle));
    this.fit();
  }

  public exportPng(filename?: string): Blob {
    return exportForestPng(this.cy, filename);
  }

  public buildSvg(): string {
    return buildForestSvg(this.cy);
  }

  public exportSvg(filename?: string): string {
    return exportForestSvg(this.cy, filename);
  }

  public fit(): void {
    this.cy.resize();
    this.cy.fit(this.cy.elements(":visible"), 36);
  }
}
