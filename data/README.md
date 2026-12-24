# Forest of Origins GitOps Corpus (`data/`)

This directory holds the **Single Source of Truth (SSOT)** taxonomic and ontological data for `FOO-Spec`, encoded as TOML files validated against [`../schemas/foo-spec.schema.json`](../schemas/foo-spec.schema.json).

Data in this directory is licensed under [`CC-BY-4.0`](../LICENSE-DATA-CC-BY-4.0).

## Directory Layout

| Directory | Layer | Contents |
| :--- | :--- | :--- |
| `l0/` | L0 | Controlled vocabularies: `substrates.toml` (`SUB:*`) and `environments.toml` (`ENV:*`) |
| `roots/` | L1 | Independent `OriginRoot` definitions |
| `clades/` | L1 | Rankless *PhyloCode*-style `CladeNode` entries |
| `edges/` | L1 | `PhylogeneticEdge` records (vertical descent, hybridization, HGT, memetic, engineered) |
| `composites/` | L2 | Multi-origin `CompositeEntity` assemblies |
| `conditions/` | L2 | `ConditionOverlay` and `CausalAgent` records |
| `appendices/` | L2 | Non-life / static artifact / field echo `AppendixRecord` entries |
| `guilds/` | L3 | Non-phylogenetic `EcologicalGuild` functional tags |
| `evidence/` | L4 | Literature and observational `Evidence` entries |
| `vernaculars/` | L4 | Cross-cultural `VernacularTerm` mappings |

## Validation Workflow

```bash
taplo fmt --check
taplo check
cargo run -p foo-cli -- validate data
```

Every `*.toml` file under `data/` must declare `schema_version = "0.1.0"` and conform to `FooDocument` in `crates/foo-core`.
