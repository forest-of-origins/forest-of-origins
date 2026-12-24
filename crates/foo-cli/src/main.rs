use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use foo_core::{FooDocument, SCHEMA_VERSION, document_json_schema};
use foo_datalog::{
    DatalogError, FooDatalogEngine, NomenclaturalEventKind, NomenclaturalLedger,
    canonical_bundle_sha256, run_projection_audit,
};
use foo_db::{DbError, FooDatabase};
use foo_graph::{FooGraph, GraphError, validate_and_resolve};
use foo_rdf::{
    FooRdfStore, RdfError, RdfExportFormat, SparqlResultFormat, serialize_bundle, serialize_tbox,
};
use thiserror::Error;
use walkdir::WalkDir;

#[derive(Debug, Parser)]
#[command(name = "foo-cli", about = "Forest of Origins (FOO-Spec) toolchain CLI")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Export the canonical `FooDocument` JSON Schema.
    ExportSchema {
        #[arg(long)]
        out: PathBuf,
    },
    /// Validate all TOML corpus documents and graph invariants under a directory.
    Validate { data_dir: PathBuf },
    /// Validate and merge all TOML corpus documents into a deterministic `ResolvedBundle` JSON.
    BuildBundle {
        #[arg(long)]
        data: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Validate TOML corpus documents and project them into a SQLite FTS5 read-only index.
    BuildIndex {
        #[arg(long)]
        data: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Export the canonical OWL/RDFS/SKOS/PROV ontology (`TBox`) or full corpus RDF graph.
    ExportRdf {
        #[arg(long)]
        data: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value = "turtle")]
        format: String,
        #[arg(long, default_value_t = false)]
        tbox_only: bool,
    },
    /// Run a read-only `SPARQL` 1.1 query against the validated corpus in embedded `Oxigraph`.
    Sparql {
        #[arg(long)]
        data: PathBuf,
        #[arg(long, conflicts_with = "query_file")]
        query: Option<String>,
        #[arg(long, conflicts_with = "query")]
        query_file: Option<PathBuf>,
        #[arg(long, default_value = "json")]
        format: String,
    },
    /// Execute pure-Rust `Ascent` `Datalog` reticulate ancestry & dependency reasoning.
    Reason {
        #[arg(long)]
        data: PathBuf,
        #[arg(long)]
        clade: Option<String>,
        #[arg(long, default_value = "json")]
        format: String,
    },
    /// Run a 4-engine `SHA-256` projection audit and optionally append to a `JSONL` ledger.
    Audit {
        #[arg(long)]
        data: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        ledger: Option<PathBuf>,
    },
}

#[derive(Debug, Error)]
enum CliError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("directory walk error: {0}")]
    Walk(#[from] walkdir::Error),
    #[error("TOML parse error in {path}: {source}")]
    Toml {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unsupported schema_version '{found}' in {path} (expected '{expected}')")]
    SchemaVersionMismatch {
        path: PathBuf,
        found: String,
        expected: &'static str,
    },
    #[error("graph validation failed: {0}")]
    Graph(#[from] GraphError),
    #[error("database index error: {0}")]
    Db(#[from] DbError),
    #[error("RDF/SPARQL error: {0}")]
    Rdf(#[from] RdfError),
    #[error("Datalog/audit error: {0}")]
    Datalog(#[from] DatalogError),
    #[error("invalid CLI usage: {0}")]
    Usage(String),
    #[error("async runtime initialization error: {0}")]
    Runtime(String),
}

fn collect_toml_files(data_dir: &Path) -> Result<Vec<PathBuf>, CliError> {
    let mut files = Vec::new();
    for entry in WalkDir::new(data_dir) {
        let entry = entry?;
        if entry.file_type().is_file()
            && entry
                .path()
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("toml"))
        {
            files.push(entry.into_path());
        }
    }
    files.sort();
    Ok(files)
}

fn merge_toml_dir(data_dir: &Path) -> Result<(FooDocument, usize), CliError> {
    let files = collect_toml_files(data_dir)?;
    let mut merged = FooDocument::empty();

    for path in &files {
        let content = fs::read_to_string(path).map_err(|source| CliError::Io {
            path: path.clone(),
            source,
        })?;
        let doc: FooDocument = toml::from_str(&content).map_err(|source| CliError::Toml {
            path: path.clone(),
            source,
        })?;

        if doc.schema_version != SCHEMA_VERSION {
            return Err(CliError::SchemaVersionMismatch {
                path: path.clone(),
                found: doc.schema_version,
                expected: SCHEMA_VERSION,
            });
        }

        merged.extend_from(doc);
    }

    Ok((merged, files.len()))
}

fn write_pretty_file(path: &Path, content: &str) -> Result<(), CliError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|source| CliError::Io {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    let mut output = content.to_owned();
    if !output.ends_with('\n') {
        output.push('\n');
    }
    fs::write(path, output).map_err(|source| CliError::Io {
        path: path.to_path_buf(),
        source,
    })
}

#[allow(clippy::too_many_lines)]
fn run(cli: Cli) -> Result<(), CliError> {
    match cli.command {
        Command::ExportSchema { out } => {
            let schema = document_json_schema();
            let json = serde_json::to_string_pretty(&schema)?;
            write_pretty_file(&out, &json)?;
            println!("Exported JSON Schema to {}", out.display());
        }
        Command::Validate { data_dir } => {
            let (merged, file_count) = merge_toml_dir(&data_dir)?;
            let bundle = validate_and_resolve(&merged)?;
            println!(
                "Validation passed: {file_count} TOML files | L0: {} substrates, {} environments | L1: {} roots, {} clades, {} edges | L2: {} composites, {} agents, {} conditions, {} appendices | L3: {} guilds | L4: {} evidence, {} vernaculars",
                bundle.substrates.len(),
                bundle.environments.len(),
                bundle.roots.len(),
                bundle.clades.len(),
                bundle.edges.len(),
                bundle.composites.len(),
                bundle.agents.len(),
                bundle.conditions.len(),
                bundle.appendices.len(),
                bundle.guilds.len(),
                bundle.evidence.len(),
                bundle.vernaculars.len(),
            );
            for v in &bundle.vernaculars {
                println!(
                    "  - {} ({}) => {:?}",
                    v.id.0, v.term, v.computed_phylogenetic_grade
                );
            }
        }
        Command::BuildBundle { data, out } => {
            let (merged, file_count) = merge_toml_dir(&data)?;
            let bundle = validate_and_resolve(&merged)?;
            let json = serde_json::to_string_pretty(&bundle)?;
            write_pretty_file(&out, &json)?;
            println!(
                "Built ResolvedBundle at {} ({file_count} TOML files, {} roots, {} clades, {} edges, {} vernaculars)",
                out.display(),
                bundle.roots.len(),
                bundle.clades.len(),
                bundle.edges.len(),
                bundle.vernaculars.len(),
            );
        }
        Command::BuildIndex { data, out } => {
            let (merged, file_count) = merge_toml_dir(&data)?;
            let bundle = validate_and_resolve(&merged)?;
            if out.exists() {
                fs::remove_file(&out).map_err(|source| CliError::Io {
                    path: out.clone(),
                    source,
                })?;
            }
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|err| CliError::Runtime(err.to_string()))?;
            let stats = rt.block_on(async {
                let db = FooDatabase::open_file(&out, true).await?;
                db.rebuild_from_bundle(&bundle).await
            })?;
            println!(
                "Built SQLite FTS5 index at {} ({file_count} TOML files | {} roots, {} clades, {} edges, {} vernaculars, {} FTS docs)",
                out.display(),
                stats.roots,
                stats.clades,
                stats.edges,
                stats.vernaculars,
                stats.fts_documents,
            );
        }
        Command::ExportRdf {
            data,
            out,
            format,
            tbox_only,
        } => {
            let rdf_format = RdfExportFormat::parse_name(&format)?;
            if tbox_only {
                let text = serialize_tbox(rdf_format)?;
                write_pretty_file(&out, &text)?;
                println!(
                    "Exported TBox ontology ({}) to {}",
                    rdf_format.extension(),
                    out.display()
                );
            } else {
                let data_dir = data.ok_or_else(|| {
                    CliError::Usage(
                        "--data <dir> is required unless --tbox-only is specified".to_owned(),
                    )
                })?;
                let (merged, file_count) = merge_toml_dir(&data_dir)?;
                let bundle = validate_and_resolve(&merged)?;
                let store = FooRdfStore::from_bundle(&bundle)?;
                let report = store.verify_ontology_invariants(&bundle)?;
                let text = serialize_bundle(&bundle, rdf_format, true)?;
                write_pretty_file(&out, &text)?;
                println!(
                    "Exported RDF graph ({}) to {} ({file_count} TOML files | {} triples, {} invariant checks passed)",
                    rdf_format.extension(),
                    out.display(),
                    report.triple_count,
                    report.checks_passed,
                );
            }
        }
        Command::Sparql {
            data,
            query,
            query_file,
            format,
        } => {
            let sparql = match (query, query_file) {
                (Some(q), None) => q,
                (None, Some(path)) => {
                    fs::read_to_string(&path).map_err(|source| CliError::Io { path, source })?
                }
                _ => {
                    return Err(CliError::Usage(
                        "specify exactly one of --query or --query-file".to_owned(),
                    ));
                }
            };
            let result_format = SparqlResultFormat::parse_name(&format)?;
            let (merged, _) = merge_toml_dir(&data)?;
            let bundle = validate_and_resolve(&merged)?;
            let store = FooRdfStore::from_bundle(&bundle)?;
            let output = store.query(&sparql, result_format)?;
            print!("{}", output.body);
        }
        Command::Reason {
            data,
            clade,
            format,
        } => {
            let (merged, _) = merge_toml_dir(&data)?;
            let bundle = validate_and_resolve(&merged)?;
            let graph = FooGraph::from_document(&merged)?;
            let engine = FooDatalogEngine::from_bundle(&bundle)?;
            engine.verify_graph_parity(&graph)?;
            match (
                clade.as_deref(),
                format.trim().to_ascii_lowercase().as_str(),
            ) {
                (Some(clade_id), "json") => {
                    let profile = engine
                        .clade_ancestry(clade_id)
                        .ok_or_else(|| CliError::Usage(format!("unknown clade ID '{clade_id}'")))?;
                    println!("{}", serde_json::to_string_pretty(profile)?);
                }
                (Some(clade_id), "text") => {
                    let profile = engine
                        .clade_ancestry(clade_id)
                        .ok_or_else(|| CliError::Usage(format!("unknown clade ID '{clade_id}'")))?;
                    println!(
                        "Clade {} (root={}): {} backbone ancestors, {} hybrid parents, {} reticulate ancestors",
                        profile.clade_id,
                        profile.backbone_root_id,
                        profile.backbone_ancestors.len(),
                        profile.hybrid_parents.len(),
                        profile.reticulate_ancestors.len()
                    );
                    for anc in &profile.reticulate_ancestors {
                        println!(
                            "  <- {} [{}] min_hops={} max_strength={:.4} cross_root={}",
                            anc.source_clade_id,
                            anc.source_root_id,
                            anc.min_hops,
                            anc.max_strength,
                            anc.cross_root
                        );
                    }
                }
                (None, "json") => {
                    print!("{}", engine.canonical_closure_json()?);
                }
                (None, "text") => {
                    print!("{}", engine.format_text_summary());
                }
                (_, other) => {
                    return Err(CliError::Usage(format!(
                        "unsupported format '{other}' (expected json or text)"
                    )));
                }
            }
        }
        Command::Audit { data, out, ledger } => {
            let (merged, file_count) = merge_toml_dir(&data)?;
            let bundle = validate_and_resolve(&merged)?;
            let graph = FooGraph::from_document(&merged)?;
            let rdf = FooRdfStore::from_bundle(&bundle)?;
            let datalog = FooDatalogEngine::from_bundle(&bundle)?;
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .map_err(|err| CliError::Runtime(err.to_string()))?;
            let sqlite_sha = rt.block_on(async {
                let db = FooDatabase::open_in_memory().await?;
                db.rebuild_from_bundle(&bundle).await?;
                let roundtripped = db.load_bundle().await?;
                Ok::<_, CliError>(canonical_bundle_sha256(&roundtripped)?)
            })?;
            let report = run_projection_audit(&bundle, &graph, &rdf, &datalog, Some(&sqlite_sha))?;
            if let Some(out_path) = &out {
                let json = serde_json::to_string_pretty(&report)?;
                write_pretty_file(out_path, &json)?;
            }
            if let Some(ledger_path) = &ledger {
                let mut log = if ledger_path.exists() {
                    let content =
                        fs::read_to_string(ledger_path).map_err(|source| CliError::Io {
                            path: ledger_path.clone(),
                            source,
                        })?;
                    NomenclaturalLedger::from_jsonl(&content)?
                } else {
                    NomenclaturalLedger::default()
                };
                log.append_event(
                    NomenclaturalEventKind::ProjectionAuditPassed,
                    &report.schema_version,
                    &report.digests,
                    report.audit_event.summary.clone(),
                )?;
                let jsonl = log.to_jsonl()?;
                write_pretty_file(ledger_path, &jsonl)?;
                println!(
                    "Ledger updated at {} ({} verified event(s))",
                    ledger_path.display(),
                    log.events.len()
                );
            }
            println!(
                "Audit passed: {file_count} TOML files | {} engine checks | bundle={} | rdf={} | datalog={}",
                report.engine_checks.len(),
                &report.digests.canonical_bundle_sha256[..12],
                &report.digests.rdf_ntriples_sha256[..12],
                &report.digests.datalog_closure_sha256[..12],
            );
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeSet, HashSet};
    use std::path::Path;

    use foo_core::{
        AppendixCategory, CladeId, CompositeKind, ConditionKind, EdgeType, PhylogeneticGrade,
    };
    use foo_graph::FooGraph;

    use super::*;

    #[test]
    #[allow(clippy::too_many_lines)]
    fn phase1b_corpus_covers_all_vocabularies_variants_and_temporal_grades() {
        let data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let (merged, file_count) = merge_toml_dir(&data_dir).expect("load repository data/");
        assert_eq!(file_count, 28);

        let bundle = validate_and_resolve(&merged).expect("validate and resolve corpus");
        assert_eq!(bundle.substrates.len(), 9);
        assert_eq!(bundle.environments.len(), 5);
        assert_eq!(bundle.roots.len(), 8);
        assert_eq!(bundle.clades.len(), 26);
        assert_eq!(bundle.edges.len(), 33);
        assert_eq!(bundle.composites.len(), 6);
        assert_eq!(bundle.agents.len(), 2);
        assert_eq!(bundle.conditions.len(), 5);
        assert_eq!(bundle.appendices.len(), 7);
        assert_eq!(bundle.guilds.len(), 11);
        assert_eq!(bundle.evidence.len(), 17);
        assert_eq!(bundle.vernaculars.len(), 14);

        // Verify 100% L0 substrate coverage across roots, clades, agents, and appendices.
        let mut used_substrates = BTreeSet::new();
        for root in &bundle.roots {
            used_substrates.insert(root.primary_substrate.0.clone());
        }
        for clade in &bundle.clades {
            used_substrates.insert(clade.substrate.0.clone());
        }
        for agent in &bundle.agents {
            used_substrates.insert(agent.substrate.0.clone());
        }
        for appendix in &bundle.appendices {
            used_substrates.insert(appendix.substrate.0.clone());
        }
        for substrate in &bundle.substrates {
            assert!(
                used_substrates.contains(&substrate.code.0),
                "unused L0 substrate: {}",
                substrate.code.0
            );
        }

        // Verify 100% L0 environment coverage across roots, clades, and appendices.
        let mut used_environments = BTreeSet::new();
        for root in &bundle.roots {
            used_environments.insert(root.native_environment.0.clone());
        }
        for clade in &bundle.clades {
            used_environments.insert(clade.environment.0.clone());
        }
        for appendix in &bundle.appendices {
            used_environments.insert(appendix.environment.0.clone());
        }
        for env in &bundle.environments {
            assert!(
                used_environments.contains(&env.code.0),
                "unused L0 environment: {}",
                env.code.0
            );
        }

        // Verify all 5 EdgeType variants are represented.
        let edge_types: HashSet<EdgeType> = bundle.edges.iter().map(|e| e.edge_type).collect();
        for expected in [
            EdgeType::VerticalDescent,
            EdgeType::HybridOrigin,
            EdgeType::HorizontalTransfer,
            EdgeType::MemeticBranch,
            EdgeType::EngineeredBy,
        ] {
            assert!(
                edge_types.contains(&expected),
                "missing EdgeType: {expected:?}"
            );
        }

        // Verify all 3 CompositeKind variants are represented.
        let composite_kinds: HashSet<CompositeKind> = bundle
            .composites
            .iter()
            .map(foo_core::CompositeEntity::kind)
            .collect();
        for expected in [
            CompositeKind::SymbiontHolobiont,
            CompositeKind::Chimera,
            CompositeKind::EmbodiedVessel,
        ] {
            assert!(
                composite_kinds.contains(&expected),
                "missing CompositeKind: {expected:?}"
            );
        }

        // Verify all 3 ConditionKind variants are represented.
        let mut has_agent_induced = false;
        let mut has_post_somatic = false;
        let mut has_plasticity = false;
        for condition in &bundle.conditions {
            match condition.kind {
                ConditionKind::AgentInducedState { .. } => has_agent_induced = true,
                ConditionKind::PostSomaticMorph { .. } => has_post_somatic = true,
                ConditionKind::PhenotypicPlasticity { .. } => has_plasticity = true,
            }
        }
        assert!(has_agent_induced, "missing AgentInducedState condition");
        assert!(has_post_somatic, "missing PostSomaticMorph condition");
        assert!(has_plasticity, "missing PhenotypicPlasticity condition");

        // Verify all 4 AppendixCategory variants are represented.
        let appendix_categories: HashSet<AppendixCategory> =
            bundle.appendices.iter().map(|a| a.category).collect();
        for expected in [
            AppendixCategory::AbioticPhenomenon,
            AppendixCategory::FieldEcho,
            AppendixCategory::StaticArtifactOrAutomaton,
            AppendixCategory::AutonomousSingletonArtifact,
        ] {
            assert!(
                appendix_categories.contains(&expected),
                "missing AppendixCategory: {expected:?}"
            );
        }

        // Verify all 4 PhylogeneticGrade outcomes appear in the resolved corpus.
        let grades: HashSet<PhylogeneticGrade> = bundle
            .vernaculars
            .iter()
            .map(|v| v.computed_phylogenetic_grade)
            .collect();
        for expected in [
            PhylogeneticGrade::Monophyletic,
            PhylogeneticGrade::Paraphyletic,
            PhylogeneticGrade::Polyphyletic,
            PhylogeneticGrade::NonPhylogenetic,
        ] {
            assert!(
                grades.contains(&expected),
                "missing PhylogeneticGrade: {expected:?}"
            );
        }

        // Verify temporal vernacular slicing directly against the validated DAG.
        let graph = FooGraph::from_document(&merged).expect("build FooGraph from repository data");
        let resolve = |id: &str, year: Option<i32>| {
            let raw = merged
                .vernaculars
                .iter()
                .find(|v| v.id.0 == id)
                .unwrap_or_else(|| panic!("missing vernacular {id}"));
            graph.resolve_vernacular_at_year(raw, year)
        };

        let dragon_600 = resolve("FOO-VN-000001", Some(600));
        assert_eq!(
            dragon_600.computed_phylogenetic_grade,
            PhylogeneticGrade::Monophyletic
        );
        let dragon_1400 = resolve("FOO-VN-000001", Some(1400));
        assert_eq!(
            dragon_1400.computed_phylogenetic_grade,
            PhylogeneticGrade::Polyphyletic
        );

        let sidhe_mrca = vec![CladeId("FOO-CL-000009".to_owned())];
        for year in [None, Some(1400)] {
            let fairy = resolve("FOO-VN-000005", year);
            assert_eq!(
                fairy.computed_phylogenetic_grade,
                PhylogeneticGrade::Paraphyletic
            );
            assert_eq!(fairy.mrca_clade_ids, sidhe_mrca);
        }
        for year in [Some(1800), Some(2026)] {
            let fairy = resolve("FOO-VN-000005", year);
            assert_eq!(
                fairy.computed_phylogenetic_grade,
                PhylogeneticGrade::Polyphyletic
            );
            assert_eq!(fairy.mrca_clade_ids, sidhe_mrca);
        }

        let deity_ancient = resolve("FOO-VN-000006", Some(-1000));
        assert_eq!(
            deity_ancient.computed_phylogenetic_grade,
            PhylogeneticGrade::NonPhylogenetic
        );
        let deity_modern = resolve("FOO-VN-000006", Some(2026));
        assert_eq!(
            deity_modern.computed_phylogenetic_grade,
            PhylogeneticGrade::Polyphyletic
        );

        let kitsune_early = resolve("FOO-VN-000008", Some(100));
        assert_eq!(
            kitsune_early.computed_phylogenetic_grade,
            PhylogeneticGrade::Monophyletic
        );
        let kitsune_medieval = resolve("FOO-VN-000008", Some(1200));
        assert_eq!(
            kitsune_medieval.computed_phylogenetic_grade,
            PhylogeneticGrade::NonPhylogenetic
        );
        let kitsune_all = resolve("FOO-VN-000008", None);
        assert_eq!(
            kitsune_all.computed_phylogenetic_grade,
            PhylogeneticGrade::Polyphyletic
        );

        let fire_1600 = resolve("FOO-VN-000010", Some(1600));
        assert_eq!(
            fire_1600.computed_phylogenetic_grade,
            PhylogeneticGrade::Monophyletic
        );
        let fire_2026 = resolve("FOO-VN-000010", Some(2026));
        assert_eq!(
            fire_2026.computed_phylogenetic_grade,
            PhylogeneticGrade::Polyphyletic
        );
        assert_eq!(
            fire_2026.mrca_clade_ids,
            vec![CladeId("FOO-CL-000017".to_owned())]
        );

        // Wave 2 global folklore temporal slicing assertions
        assert_eq!(
            resolve("FOO-VN-000011", Some(-500)).computed_phylogenetic_grade,
            PhylogeneticGrade::Monophyletic
        );
        assert_eq!(
            resolve("FOO-VN-000011", Some(2026)).computed_phylogenetic_grade,
            PhylogeneticGrade::Polyphyletic
        );
        assert_eq!(
            resolve("FOO-VN-000012", Some(200)).computed_phylogenetic_grade,
            PhylogeneticGrade::NonPhylogenetic
        );
        assert_eq!(
            resolve("FOO-VN-000012", Some(1200)).computed_phylogenetic_grade,
            PhylogeneticGrade::Polyphyletic
        );
        assert_eq!(
            resolve("FOO-VN-000013", Some(1200)).computed_phylogenetic_grade,
            PhylogeneticGrade::Monophyletic
        );
        assert_eq!(
            resolve("FOO-VN-000013", Some(2026)).computed_phylogenetic_grade,
            PhylogeneticGrade::Polyphyletic
        );
        assert_eq!(
            resolve("FOO-VN-000014", Some(-1000)).computed_phylogenetic_grade,
            PhylogeneticGrade::NonPhylogenetic
        );
        let rainbow_1000 = resolve("FOO-VN-000014", Some(1000));
        assert_eq!(
            rainbow_1000.computed_phylogenetic_grade,
            PhylogeneticGrade::Monophyletic
        );
        assert_eq!(
            rainbow_1000.mrca_clade_ids,
            vec![CladeId("FOO-CL-000023".to_owned())]
        );
        assert_eq!(
            resolve("FOO-VN-000014", None).computed_phylogenetic_grade,
            PhylogeneticGrade::Polyphyletic
        );
    }

    #[test]
    fn build_index_creates_queryable_readonly_sqlite_fts5_db() {
        let data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let db_path =
            std::env::temp_dir().join(format!("foo-cli-index-test-{}.sqlite", std::process::id()));
        run(Cli {
            command: Command::BuildIndex {
                data: data_dir,
                out: db_path.clone(),
            },
        })
        .expect("build-index command");

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        rt.block_on(async {
            let db = FooDatabase::open_file(&db_path, false)
                .await
                .expect("reopen read-only");
            let stats = db.stats().await.expect("read stats");
            assert_eq!(stats.roots, 8);
            assert_eq!(stats.clades, 26);
            assert_eq!(stats.vernaculars, 14);

            let sidhe = db.search("sidhe", None, 10).await.expect("search sidhe");
            assert!(sidhe.iter().any(|h| h.id == "FOO-VN-000005"));

            let fox = db.search("狐妖", None, 10).await.expect("search cjk");
            assert!(fox.iter().any(|h| h.id == "FOO-VN-000008"));

            let quetzal = db
                .search("Quetzalcoatl", None, 10)
                .await
                .expect("search Quetzalcoatl");
            assert!(
                quetzal
                    .iter()
                    .any(|h| h.id == "FOO-VN-000012" || h.id == "FOO-CP-000006")
            );

            let naga = db.search("那伽", None, 10).await.expect("search naga cjk");
            assert!(naga.iter().any(|h| h.id == "FOO-VN-000011"));
        });

        let _ = fs::remove_file(&db_path);
        let _ = fs::remove_file(db_path.with_extension("sqlite-shm"));
        let _ = fs::remove_file(db_path.with_extension("sqlite-wal"));
    }

    #[test]
    fn export_rdf_and_sparql_commands_work_end_to_end() {
        let data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let tmp = std::env::temp_dir();
        let pid = std::process::id();
        let tbox_path = tmp.join(format!("foo-cli-tbox-{pid}.ttl"));
        let ttl_path = tmp.join(format!("foo-cli-corpus-{pid}.ttl"));
        let nt_path = tmp.join(format!("foo-cli-corpus-{pid}.nt"));
        let jsonld_path = tmp.join(format!("foo-cli-corpus-{pid}.jsonld"));

        run(Cli {
            command: Command::ExportRdf {
                data: None,
                out: tbox_path.clone(),
                format: "turtle".to_owned(),
                tbox_only: true,
            },
        })
        .expect("export-rdf tbox-only");
        let tbox = fs::read_to_string(&tbox_path).expect("read tbox");
        assert!(tbox.contains("owl:Ontology"));
        assert!(tbox.contains("foo:CladeNode"));

        for (out, fmt) in [
            (&ttl_path, "turtle"),
            (&nt_path, "ntriples"),
            (&jsonld_path, "jsonld"),
        ] {
            run(Cli {
                command: Command::ExportRdf {
                    data: Some(data_dir.clone()),
                    out: out.clone(),
                    format: fmt.to_owned(),
                    tbox_only: false,
                },
            })
            .expect("export-rdf full corpus");
            let text = fs::read_to_string(out).expect("read exported rdf");
            assert_ne!(text, "");
            assert!(!text.contains("_:"));
        }

        // Verify missing --data fails cleanly when --tbox-only is false
        assert!(
            run(Cli {
                command: Command::ExportRdf {
                    data: None,
                    out: ttl_path.clone(),
                    format: "turtle".to_owned(),
                    tbox_only: false,
                },
            })
            .is_err()
        );

        run(Cli {
            command: Command::Sparql {
                data: data_dir,
                query: Some(
                    "SELECT (COUNT(?c) AS ?clades) WHERE { ?c a foo:CladeNode }".to_owned(),
                ),
                query_file: None,
                format: "json".to_owned(),
            },
        })
        .expect("sparql query command");

        for path in [tbox_path, ttl_path, nt_path, jsonld_path] {
            let _ = fs::remove_file(path);
        }
    }

    #[test]
    fn reason_and_audit_commands_verify_closure_and_ledger_chain() {
        let data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let tmp = std::env::temp_dir();
        let pid = std::process::id();
        let audit_path = tmp.join(format!("foo-cli-audit-{pid}.json"));
        let ledger_path = tmp.join(format!("foo-cli-ledger-{pid}.jsonl"));

        run(Cli {
            command: Command::Reason {
                data: data_dir.clone(),
                clade: None,
                format: "text".to_owned(),
            },
        })
        .expect("reason text");
        run(Cli {
            command: Command::Reason {
                data: data_dir.clone(),
                clade: Some("FOO-CL-000015".to_owned()),
                format: "json".to_owned(),
            },
        })
        .expect("reason clade json");

        // Run audit twice appending to the same JSONL ledger to verify hash chaining.
        for _ in 0..2 {
            run(Cli {
                command: Command::Audit {
                    data: data_dir.clone(),
                    out: Some(audit_path.clone()),
                    ledger: Some(ledger_path.clone()),
                },
            })
            .expect("audit command");
        }

        let report_text = fs::read_to_string(&audit_path).expect("read audit json");
        let report: serde_json::Value = serde_json::from_str(&report_text).expect("parse audit");
        assert_eq!(report["engine_checks"].as_array().unwrap().len(), 4);

        let ledger_text = fs::read_to_string(&ledger_path).expect("read ledger");
        let ledger = NomenclaturalLedger::from_jsonl(&ledger_text).expect("verify ledger chain");
        assert_eq!(ledger.events.len(), 2);
        assert_eq!(ledger.events[0].prev_event_hash, "GENESIS");
        assert_eq!(
            ledger.events[1].prev_event_hash,
            ledger.events[0].event_hash
        );

        let _ = fs::remove_file(audit_path);
        let _ = fs::remove_file(ledger_path);
    }
}
