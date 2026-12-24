use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use foo_core::{FooDocument, SCHEMA_VERSION, document_json_schema};
use foo_graph::{FooGraph, GraphError};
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
    /// Validate and merge all TOML corpus documents into a deterministic JSON bundle.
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
    #[error("duplicate L0 substrate code '{0}'")]
    DuplicateSubstrate(String),
    #[error("duplicate L0 environment code '{0}'")]
    DuplicateEnvironment(String),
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

fn load_and_validate(data_dir: &Path) -> Result<(FooDocument, usize), CliError> {
    let files = collect_toml_files(data_dir)?;
    let mut merged = FooDocument::empty();
    let mut seen_substrates = BTreeSet::new();
    let mut seen_environments = BTreeSet::new();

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

        for substrate in doc.substrates {
            if !seen_substrates.insert(substrate.code.0.clone()) {
                return Err(CliError::DuplicateSubstrate(substrate.code.0));
            }
            merged.substrates.push(substrate);
        }

        for env in doc.environments {
            if !seen_environments.insert(env.code.0.clone()) {
                return Err(CliError::DuplicateEnvironment(env.code.0));
            }
            merged.environments.push(env);
        }

        merged.edges.extend(doc.edges);
    }

    merged.substrates.sort_by(|a, b| a.code.cmp(&b.code));
    merged.environments.sort_by(|a, b| a.code.cmp(&b.code));
    merged.edges.sort_by(|a, b| a.id.cmp(&b.id));

    let graph = FooGraph::from_edges(&merged.edges);
    graph.check_backbone_acyclic()?;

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
            let (doc, file_count) = load_and_validate(&data_dir)?;
            println!(
                "Validation passed: {file_count} TOML files, {} substrates, {} environments, {} edges",
                doc.substrates.len(),
                doc.environments.len(),
                doc.edges.len(),
            );
        }
        Command::BuildBundle { data, out } => {
            let (doc, file_count) = load_and_validate(&data)?;
            let json = serde_json::to_string_pretty(&doc)?;
            write_pretty_file(&out, &json)?;
            println!(
                "Built bundle at {} ({file_count} TOML files, {} substrates, {} environments, {} edges)",
                out.display(),
                doc.substrates.len(),
                doc.environments.len(),
                doc.edges.len(),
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
