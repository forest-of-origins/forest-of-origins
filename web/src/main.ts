import type { FooDocument } from "./generated/FooDocument";

const placeholder: FooDocument = {
  schema_version: "0.1.0",
  substrates: [],
  environments: [],
  edges: [],
};

const style = document.createElement("style");
style.textContent = `
  :root {
    color-scheme: dark;
    --bg: #0e1f1a;
    --surface: #142b24;
    --gold: #e5b567;
    --ink: #e8efe9;
    --muted: #b5c4b9;
  }

  * {
    box-sizing: border-box;
  }

  body {
    margin: 0;
    min-height: 100vh;
    display: grid;
    place-items: center;
    padding: 2rem;
    background: radial-gradient(circle at top, #18362c 0%, var(--bg) 65%);
    color: var(--ink);
    font-family: system-ui, -apple-system, "Segoe UI", Roboto, "Noto Sans TC", sans-serif;
  }

  .card {
    max-width: 640px;
    width: 100%;
    text-align: center;
    padding: 2.5rem 2rem;
    border-radius: 1.25rem;
    background: var(--surface);
    border: 1px solid rgba(229, 181, 103, 0.35);
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.45);
  }

  .emblem {
    width: 148px;
    height: 148px;
    border-radius: 1.5rem;
    border: 1px solid rgba(229, 181, 103, 0.45);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.35);
    margin-bottom: 1.25rem;
  }

  h1 {
    margin: 0 0 0.35rem;
    font-size: 1.85rem;
    letter-spacing: 0.03em;
    color: var(--gold);
  }

  .subtitle {
    margin: 0 0 1.25rem;
    font-size: 0.95rem;
    color: var(--muted);
  }

  p {
    margin: 0.65rem 0;
    line-height: 1.65;
  }

  code {
    padding: 0.15rem 0.45rem;
    border-radius: 0.35rem;
    background: rgba(14, 31, 26, 0.75);
    border: 1px solid rgba(229, 181, 103, 0.25);
    color: var(--gold);
    font-size: 0.9em;
  }

  .meta {
    margin-top: 1.5rem;
    font-size: 0.85rem;
    color: var(--muted);
  }
`;
document.head.append(style);

const app = document.querySelector<HTMLElement>("#app");
if (app) {
  app.innerHTML = `
    <section class="card">
      <img class="emblem" src="./emblem.jpg" alt="Forest of Origins Botanical Crest" />
      <h1>《起源之林》 Forest of Origins</h1>
      <p class="subtitle">Universal Naturalist Taxonomy &amp; Ontology Specification (FOO-Spec)</p>
      <p>Phase 1 Static Atlas Skeleton — schema version <code>${placeholder.schema_version}</code></p>
      <p class="meta">Types exported directly from <code>foo-core</code> via <code>ts-rs</code>. Interactive DAG &amp; <code>foo-wasm</code> view arrives in M3.</p>
    </section>
  `;
}
