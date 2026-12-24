import type { PhylogeneticGrade } from "./generated/PhylogeneticGrade";
import type { ResolvedBundle } from "./generated/ResolvedBundle";

const GRADE_STYLES: Record<PhylogeneticGrade, { label: string; color: string }> = {
  MONOPHYLETIC: { label: "MONOPHYLETIC", color: "#5eead4" },
  PARAPHYLETIC: { label: "PARAPHYLETIC", color: "#fcd34d" },
  POLYPHYLETIC: { label: "POLYPHYLETIC", color: "#fda4af" },
  NON_PHYLOGENETIC: { label: "NON_PHYLOGENETIC", color: "#c4b5fd" },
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
    --border: rgba(229, 181, 103, 0.35);
  }

  * {
    box-sizing: border-box;
  }

  body {
    margin: 0;
    min-height: 100vh;
    display: grid;
    place-items: center;
    padding: 2rem 1rem;
    background: radial-gradient(circle at top, #18362c 0%, var(--bg) 65%);
    color: var(--ink);
    font-family: system-ui, -apple-system, "Segoe UI", Roboto, "Noto Sans TC", sans-serif;
  }

  .card {
    max-width: 720px;
    width: 100%;
    text-align: center;
    padding: 2.5rem 2rem;
    border-radius: 1.25rem;
    background: var(--surface);
    border: 1px solid var(--border);
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.45);
  }

  .emblem {
    width: 136px;
    height: 136px;
    border-radius: 1.5rem;
    border: 1px solid rgba(229, 181, 103, 0.45);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.35);
    margin-bottom: 1.1rem;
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

  code {
    padding: 0.15rem 0.45rem;
    border-radius: 0.35rem;
    background: rgba(14, 31, 26, 0.75);
    border: 1px solid rgba(229, 181, 103, 0.25);
    color: var(--gold);
    font-size: 0.9em;
  }

  .stats {
    margin: 1.5rem 0 1rem;
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(110px, 1fr));
    gap: 0.75rem;
  }

  .stat {
    padding: 0.75rem 0.5rem;
    border-radius: 0.75rem;
    background: rgba(14, 31, 26, 0.55);
    border: 1px solid rgba(229, 181, 103, 0.22);
  }

  .stat strong {
    display: block;
    font-size: 1.45rem;
    color: var(--gold);
  }

  .stat span {
    font-size: 0.78rem;
    color: var(--muted);
  }

  .vernaculars {
    margin-top: 1.25rem;
    display: grid;
    gap: 0.6rem;
    text-align: left;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    padding: 0.65rem 0.9rem;
    border-radius: 0.75rem;
    background: rgba(14, 31, 26, 0.55);
    border: 1px solid rgba(229, 181, 103, 0.18);
  }

  .badge {
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 0.72rem;
    font-weight: 600;
    padding: 0.2rem 0.55rem;
    border-radius: 999px;
    border: 1px solid currentColor;
    letter-spacing: 0.03em;
  }

  .meta {
    margin-top: 1.5rem;
    font-size: 0.85rem;
    color: var(--muted);
    line-height: 1.6;
  }
`;
document.head.append(style);

function escapeHtml(text: string): string {
  return text
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function renderCard(app: HTMLElement, bundle: ResolvedBundle | null): void {
  const version = bundle?.schema_version ?? "0.1.0";
  const statsHtml = bundle
    ? `
      <div class="stats">
        <div class="stat"><strong>${bundle.substrates.length}</strong><span>L0 Substrates</span></div>
        <div class="stat"><strong>${bundle.roots.length}</strong><span>L1 OriginRoots</span></div>
        <div class="stat"><strong>${bundle.clades.length}</strong><span>L1 CladeNodes</span></div>
        <div class="stat"><strong>${bundle.edges.length}</strong><span>L1 Edges</span></div>
        <div class="stat"><strong>${bundle.composites.length + bundle.conditions.length + bundle.appendices.length}</strong><span>L2 Records</span></div>
        <div class="stat"><strong>${bundle.vernaculars.length}</strong><span>L4 Vernaculars</span></div>
      </div>
      <div class="vernaculars">
        ${bundle.vernaculars
          .map((item) => {
            const badge = GRADE_STYLES[item.computed_phylogenetic_grade];
            return `
              <div class="row">
                <div>
                  <strong>${escapeHtml(item.term)}</strong>
                  <span style="color: var(--muted); font-size: 0.8rem;"> · ${escapeHtml(item.id)}</span>
                </div>
                <span class="badge" style="color: ${badge.color};">${badge.label}</span>
              </div>
            `;
          })
          .join("")}
      </div>
    `
    : `<p class="meta">Preview mode: <code>./bundle.json</code> is generated during Pages deployment via <code>foo-cli build-bundle</code>.</p>`;

  app.innerHTML = `
    <section class="card">
      <img class="emblem" src="./emblem.jpg" alt="Forest of Origins Botanical Crest" />
      <h1>《起源之林》 Forest of Origins</h1>
      <p class="subtitle">Universal Naturalist Taxonomy &amp; Ontology Specification (FOO-Spec)</p>
      <p>Phase 1 Static Atlas — schema version <code>${escapeHtml(version)}</code></p>
      ${statsHtml}
      <p class="meta">Types exported from <code>foo-core</code> via <code>ts-rs</code>; grades resolved by <code>foo-graph</code>. Interactive DAG exploration via <code>foo-wasm</code> arrives in M3.</p>
    </section>
  `;
}

async function boot(): Promise<void> {
  const app = document.querySelector<HTMLElement>("#app");
  if (!app) {
    return;
  }
  renderCard(app, null);
  try {
    const response = await fetch("./bundle.json");
    if (!response.ok) {
      return;
    }
    const bundle = (await response.json()) as ResolvedBundle;
    renderCard(app, bundle);
  } catch {
    // Graceful fallback when running standalone without a built bundle.json.
  }
}

void boot();
