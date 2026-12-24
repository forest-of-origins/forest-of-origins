import type { PhylogeneticGrade } from "./generated/PhylogeneticGrade";
import type { ResolvedBundle } from "./generated/ResolvedBundle";
import type { ResolvedVernacular } from "./generated/ResolvedVernacular";

export type DraftFormat = "auto" | "toml" | "json";

export interface TemporalResolution {
  resolved: ResolvedVernacular;
  active_target_ids: string[];
}

export interface MrcaComputation {
  grade: PhylogeneticGrade;
  mrca_clade_ids: string[];
}

export interface DraftCounts {
  substrates: number;
  environments: number;
  roots: number;
  clades: number;
  edges: number;
  composites: number;
  agents: number;
  conditions: number;
  appendices: number;
  guilds: number;
  evidence: number;
  vernaculars: number;
}

export interface DraftVernacularResult {
  id: string;
  term: string;
  grade: PhylogeneticGrade;
  mrca_clade_ids: string[];
}

export interface DraftValidationOk {
  ok: true;
  format_used: "toml" | "json";
  merged: boolean;
  draft_counts: DraftCounts;
  draft_entity_ids: string[];
  draft_vernacular_results: DraftVernacularResult[];
  bundle: ResolvedBundle;
}

export interface DraftValidationErr {
  ok: false;
  format_used: "toml" | "json";
  stage: "deserialization" | "schema_version" | "graph_invariant";
  rule: string;
  message: string;
}

export type DraftValidationResponse = DraftValidationOk | DraftValidationErr;

export interface WasmAtlasHandle {
  resolveVernacularAtYear(
    vernacularId: string,
    year: number | null,
  ): TemporalResolution;
  backboneAncestors(cladeId: string): string[];
  computeMrcaAndGrade(cladeIds: string[]): MrcaComputation;
  validateDraft(
    source: string,
    format: DraftFormat,
    mergeWithBase: boolean,
  ): DraftValidationResponse;
}

interface RawWasmAtlasInstance {
  resolveVernacularAtYear(
    vernacularId: string,
    year: number | undefined,
  ): string;
  backboneAncestors(cladeId: string): string;
  computeMrcaAndGrade(cladeIdsJson: string): string;
  validateDraft(source: string, format: string, mergeWithBase: boolean): string;
}

interface RawWasmModule {
  default(input: string | URL): Promise<unknown>;
  WasmAtlas: {
    fromBundleJson(bundleJson: string): RawWasmAtlasInstance;
  };
}

let cachedModule: RawWasmModule | null = null;

function wrapInstance(instance: RawWasmAtlasInstance): WasmAtlasHandle {
  return {
    resolveVernacularAtYear(
      vernacularId: string,
      year: number | null,
    ): TemporalResolution {
      const raw = instance.resolveVernacularAtYear(
        vernacularId,
        year ?? undefined,
      );
      return JSON.parse(raw) as TemporalResolution;
    },
    backboneAncestors(cladeId: string): string[] {
      const raw = instance.backboneAncestors(cladeId);
      return JSON.parse(raw) as string[];
    },
    computeMrcaAndGrade(cladeIds: string[]): MrcaComputation {
      const raw = instance.computeMrcaAndGrade(JSON.stringify(cladeIds));
      return JSON.parse(raw) as MrcaComputation;
    },
    validateDraft(
      source: string,
      format: DraftFormat,
      mergeWithBase: boolean,
    ): DraftValidationResponse {
      const raw = instance.validateDraft(source, format, mergeWithBase);
      return JSON.parse(raw) as DraftValidationResponse;
    },
  };
}

/**
 * Synchronously constructs a new `WasmAtlasHandle` from a `ResolvedBundle` JSON
 * using the already-initialized Wasm module (for sandbox previews and resets).
 */
export function createAtlasFromBundle(
  bundleJson: string,
): WasmAtlasHandle | null {
  if (!cachedModule) {
    return null;
  }
  const instance = cachedModule.WasmAtlas.fromBundleJson(bundleJson);
  return wrapInstance(instance);
}

/**
 * Dynamically loads the wasm-pack browser module from `./wasm/` at runtime
 * so Vite builds cleanly even when gitignored `web/public/wasm/` is absent.
 */
export async function loadWasmAtlas(
  bundleJson: string,
): Promise<WasmAtlasHandle> {
  if (!cachedModule) {
    const jsUrl = new URL("./wasm/foo_wasm.js", window.location.href).href;
    const wasmUrl = new URL("./wasm/foo_wasm_bg.wasm", window.location.href).href;

    const mod = (await import(/* @vite-ignore */ jsUrl)) as RawWasmModule;
    await mod.default(wasmUrl);
    cachedModule = mod;
  }

  const instance = cachedModule.WasmAtlas.fromBundleJson(bundleJson);
  return wrapInstance(instance);
}
