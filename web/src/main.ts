import type { FooDocument } from "./generated/FooDocument";

const placeholder: FooDocument = {
  schema_version: "0.1.0",
  substrates: [],
  environments: [],
  edges: [],
};

const app = document.querySelector<HTMLElement>("#app");
if (app) {
  app.innerHTML = `
    <h1>《起源之林》 Forest of Origins</h1>
    <p>Phase 1 Static Atlas Skeleton — FOO-Spec schema version <code>${placeholder.schema_version}</code></p>
    <p>Types exported directly from <code>foo-core</code> via <code>ts-rs</code>. Interactive DAG + <code>foo-wasm</code> view arrives in M3.</p>
  `;
}
