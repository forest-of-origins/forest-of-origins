import type { PhylogeneticGrade } from "./generated/PhylogeneticGrade";
import type { ResolvedVernacular } from "./generated/ResolvedVernacular";

export interface TemporalResolution {
  resolved: ResolvedVernacular;
  active_target_ids: string[];
}

export interface MrcaComputation {
  grade: PhylogeneticGrade;
  mrca_clade_ids: string[];
}

export interface WasmAtlasHandle {
  resolveVernacularAtYear(
    vernacularId: string,
    year: number | null,
  ): TemporalResolution;
  backboneAncestors(cladeId: string): string[];
  computeMrcaAndGrade(cladeIds: string[]): MrcaComputation;
}

interface RawWasmAtlasInstance {
  resolveVernacularAtYear(
    vernacularId: string,
    year: number | undefined,
  ): string;
  backboneAncestors(cladeId: string): string;
  computeMrcaAndGrade(cladeIdsJson: string): string;
}

interface RawWasmModule {
  default(input: string | URL): Promise<unknown>;
  WasmAtlas: {
    fromBundleJson(bundleJson: string): RawWasmAtlasInstance;
  };
}

/**
 * Dynamically loads the wasm-pack browser module from `./wasm/` at runtime
 * so Vite builds cleanly even when gitignored `web/public/wasm/` is absent.
 */
export async function loadWasmAtlas(
  bundleJson: string,
): Promise<WasmAtlasHandle> {
  const jsUrl = new URL("./wasm/foo_wasm.js", window.location.href).href;
  const wasmUrl = new URL("./wasm/foo_wasm_bg.wasm", window.location.href).href;

  const mod = (await import(/* @vite-ignore */ jsUrl)) as RawWasmModule;
  await mod.default(wasmUrl);

  const instance = mod.WasmAtlas.fromBundleJson(bundleJson);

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
  };
}
