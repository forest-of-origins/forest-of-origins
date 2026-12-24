use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use foo_core::{FooDocument, SCHEMA_VERSION, document_json_schema};
use foo_graph::{GraphError, validate_and_resolve};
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

        merged.substrates.extend(doc.substrates);
        merged.environments.extend(doc.environments);
        merged.roots.extend(doc.roots);
        merged.clades.extend(doc.clades);
        merged.edges.extend(doc.edges);
        merged.composites.extend(doc.composites);
        merged.agents.extend(doc.agents);
        merged.conditions.extend(doc.conditions);
        merged.appendices.extend(doc.appendices);
        merged.guilds.extend(doc.guilds);
        merged.evidence.extend(doc.evidence);
        merged.vernaculars.extend(doc.vernaculars);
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
