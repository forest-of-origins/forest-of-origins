//! Read-only REST API (`axum 0.8` + `utoipa 6.0` `OpenAPI` 3.1) backed by `foo-db` and `foo-graph`.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use foo_core::{CladeId, RawVernacularInput, ResolvedBundle, ResolvedVernacular};
use foo_datalog::{
    DatalogError, FooDatalogEngine, ProjectionAuditReport, canonical_bundle_sha256,
    run_projection_audit,
};
use foo_db::{DbError, EntityDetail, EntityFilter, EntitySummary, FooDatabase, SearchHit};
use foo_graph::{FooGraph, GraphError};
use foo_rdf::{FooRdfStore, RdfError, RdfExportFormat, SparqlResultFormat, serialize_tbox};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tower_http::cors::CorsLayer;
use utoipa::{IntoParams, OpenApi, ToSchema};

/// Shared runtime state holding the read-only `SQLite` index, `FooGraph`, `Oxigraph` RDF store,
/// `Ascent` `Datalog` engine, and verified 4-engine projection audit report.
#[derive(Clone)]
pub struct AppState {
    pub db: FooDatabase,
    pub bundle: Arc<ResolvedBundle>,
    pub graph: Arc<FooGraph>,
    pub rdf: Arc<FooRdfStore>,
    pub datalog: Arc<FooDatalogEngine>,
    pub audit: Arc<ProjectionAuditReport>,
    pub raw_vernaculars: Arc<Vec<RawVernacularInput>>,
    pub known_clades: Arc<BTreeSet<String>>,
}

/// Errors raised during server state initialization.
#[derive(Debug, Error)]
pub enum ServerInitError {
    #[error("database error: {0}")]
    Db(#[from] DbError),
    #[error("graph initialization error: {0}")]
    Graph(#[from] GraphError),
    #[error("RDF store initialization error: {0}")]
    Rdf(#[from] RdfError),
    #[error("Datalog/audit initialization error: {0}")]
    Datalog(#[from] DatalogError),
}

impl AppState {
    /// Initializes API state from an existing [`FooDatabase`] handle.
    pub async fn from_db(db: FooDatabase) -> Result<Self, ServerInitError> {
        let bundle = db.load_bundle().await?;
        let sqlite_sha = canonical_bundle_sha256(&bundle)?;
        let raw_doc = bundle.to_raw_document();
        let known_clades: BTreeSet<String> =
            raw_doc.clades.iter().map(|c| c.id.0.clone()).collect();
        let graph = FooGraph::from_document(&raw_doc)?;
        let rdf = FooRdfStore::from_bundle(&bundle)?;
        let datalog = FooDatalogEngine::from_bundle(&bundle)?;
        let audit = run_projection_audit(&bundle, &graph, &rdf, &datalog, Some(&sqlite_sha))?;
        Ok(Self {
            db,
            bundle: Arc::new(bundle),
            graph: Arc::new(graph),
            rdf: Arc::new(rdf),
            datalog: Arc::new(datalog),
            audit: Arc::new(audit),
            raw_vernaculars: Arc::new(raw_doc.vernaculars),
            known_clades: Arc::new(known_clades),
        })
    }

    /// Opens a read-only SQLite FTS5 index file and builds the live graph engine.
    pub async fn open_sqlite(path: &Path) -> Result<Self, ServerInitError> {
        let db = FooDatabase::open_file(path, false).await?;
        Self::from_db(db).await
    }
}

/// Structured JSON error envelope returned by all API endpoints.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
}

#[derive(Debug)]
enum ApiError {
    BadRequest(String),
    NotFound(String),
    Internal(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error, message) = match self {
            Self::BadRequest(msg) => (StatusCode::BAD_REQUEST, "bad_request", msg),
            Self::NotFound(msg) => (StatusCode::NOT_FOUND, "not_found", msg),
            Self::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error", msg),
        };
        (
            status,
            Json(ErrorResponse {
                error: error.to_owned(),
                message,
            }),
        )
            .into_response()
    }
}

impl From<DbError> for ApiError {
    fn from(err: DbError) -> Self {
        Self::Internal(err.to_string())
    }
}

/// Index counts exposed by `/health`.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct StatsDto {
    pub schema_version: String,
    pub substrates: u64,
    pub environments: u64,
    pub roots: u64,
    pub clades: u64,
    pub edges: u64,
    pub composites: u64,
    pub agents: u64,
    pub conditions: u64,
    pub appendices: u64,
    pub guilds: u64,
    pub evidence: u64,
    pub vernaculars: u64,
    pub fts_documents: u64,
}

impl From<foo_db::IndexStats> for StatsDto {
    fn from(s: foo_db::IndexStats) -> Self {
        Self {
            schema_version: s.schema_version,
            substrates: s.substrates,
            environments: s.environments,
            roots: s.roots,
            clades: s.clades,
            edges: s.edges,
            composites: s.composites,
            agents: s.agents,
            conditions: s.conditions,
            appendices: s.appendices,
            guilds: s.guilds,
            evidence: s.evidence,
            vernaculars: s.vernaculars,
            fts_documents: s.fts_documents,
        }
    }
}

/// Health response returned by `GET /health`.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub stats: StatsDto,
}

/// Summary DTO for L1/L2 entities.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct EntitySummaryDto {
    pub id: String,
    pub kind: String,
    pub layer: String,
    pub name: String,
    pub name_zh: Option<String>,
    pub root_id: Option<String>,
    pub substrate: Option<String>,
    pub environment: Option<String>,
    pub epistemic_status: Option<String>,
    pub summary: String,
}

impl From<EntitySummary> for EntitySummaryDto {
    fn from(s: EntitySummary) -> Self {
        Self {
            id: s.id,
            kind: s.kind,
            layer: s.layer,
            name: s.name,
            name_zh: s.name_zh,
            root_id: s.root_id,
            substrate: s.substrate,
            environment: s.environment,
            epistemic_status: s.epistemic_status,
            summary: s.summary,
        }
    }
}

/// Reverse vernacular reference attached to an entity detail response.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct VernacularSummaryDto {
    pub id: String,
    pub term: String,
    pub language_or_culture: String,
    pub computed_grade: String,
}

/// Full entity detail DTO with incident edges and reverse vernacular mappings.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct EntityDetailDto {
    pub summary: EntitySummaryDto,
    pub payload: serde_json::Value,
    pub guild_ids: Vec<String>,
    pub outgoing_edges: Vec<serde_json::Value>,
    pub incoming_edges: Vec<serde_json::Value>,
    pub mapped_vernaculars: Vec<VernacularSummaryDto>,
}

impl TryFrom<EntityDetail> for EntityDetailDto {
    type Error = serde_json::Error;

    fn try_from(detail: EntityDetail) -> Result<Self, Self::Error> {
        let mut outgoing_edges = Vec::with_capacity(detail.outgoing_edges.len());
        for edge in detail.outgoing_edges {
            outgoing_edges.push(serde_json::to_value(edge)?);
        }
        let mut incoming_edges = Vec::with_capacity(detail.incoming_edges.len());
        for edge in detail.incoming_edges {
            incoming_edges.push(serde_json::to_value(edge)?);
        }
        Ok(Self {
            summary: detail.summary.into(),
            payload: detail.payload,
            guild_ids: detail.guild_ids,
            outgoing_edges,
            incoming_edges,
            mapped_vernaculars: detail
                .mapped_vernaculars
                .into_iter()
                .map(|v| VernacularSummaryDto {
                    id: v.id,
                    term: v.term,
                    language_or_culture: v.language_or_culture,
                    computed_grade: v.computed_grade,
                })
                .collect(),
        })
    }
}

/// Search hit DTO returned by `GET /api/v1/search`.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SearchHitDto {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub subtitle: String,
    pub snippet: String,
    pub score: f64,
}

impl From<SearchHit> for SearchHitDto {
    fn from(h: SearchHit) -> Self {
        Self {
            id: h.id,
            kind: h.kind,
            title: h.title,
            subtitle: h.subtitle,
            snippet: h.snippet,
            score: h.score,
        }
    }
}

/// Query parameters for `GET /api/v1/entities`.
#[derive(Debug, Deserialize, IntoParams)]
pub struct EntityQuery {
    pub kind: Option<String>,
    pub root_id: Option<String>,
    pub substrate: Option<String>,
    pub environment: Option<String>,
    pub guild_id: Option<String>,
    pub epistemic_status: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

/// Query parameters for `GET /api/v1/search`.
#[derive(Debug, Deserialize, IntoParams)]
pub struct SearchQuery {
    pub q: String,
    pub kind: Option<String>,
    pub limit: Option<u32>,
}

/// Query parameters for `GET /api/v1/vernaculars`.
#[derive(Debug, Deserialize, IntoParams)]
pub struct VernacularListQuery {
    pub grade: Option<String>,
}

/// Query parameters for `GET /api/v1/vernaculars/{id}/resolve`.
#[derive(Debug, Deserialize, IntoParams)]
pub struct VernacularResolveQuery {
    pub year: Option<i32>,
}

/// Response returned by `GET /api/v1/vernaculars/{id}/resolve`.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct VernacularResolveResponse {
    pub year: Option<i32>,
    pub resolved: serde_json::Value,
    pub active_target_ids: Vec<String>,
}

/// Response returned by `GET /api/v1/graph/ancestors/{clade_id}`.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AncestorsResponse {
    pub clade_id: String,
    pub ancestor_clade_ids: Vec<String>,
}

/// Request body for `POST /api/v1/graph/mrca`.
#[derive(Debug, Deserialize, ToSchema)]
pub struct MrcaRequest {
    pub clade_ids: Vec<String>,
}

/// Response body for `POST /api/v1/graph/mrca`.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct MrcaResponse {
    pub clade_ids: Vec<String>,
    pub grade: String,
    pub mrca_clade_ids: Vec<String>,
}

/// Search envelope returned by `GET /api/v1/search`.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SearchResponse {
    pub query: String,
    pub total: usize,
    pub items: Vec<SearchHitDto>,
}

#[utoipa::path(
    get,
    path = "/health",
    tag = "System",
    responses(
        (status = 200, description = "Service health and index statistics", body = HealthResponse),
        (status = 500, description = "Internal error", body = ErrorResponse)
    )
)]
async fn health(State(state): State<AppState>) -> Result<Json<HealthResponse>, ApiError> {
    let index_stats = state.db.stats().await?;
    Ok(Json(HealthResponse {
        status: "ok".to_owned(),
        stats: index_stats.into(),
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/openapi.json",
    tag = "System",
    responses(
        (status = 200, description = "OpenAPI 3.1 specification document", body = serde_json::Value)
    )
)]
async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

async fn docs_html() -> Html<&'static str> {
    Html(
        r#"<!doctype html>
<html lang="zh-Hant">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Forest of Origins API · OpenAPI 3.1</title>
  <style>
    body { margin: 0; background: #0e1f1a; color: #e8efe9; font-family: Inter, "Noto Sans TC", system-ui, sans-serif; line-height: 1.55; }
    main { max-width: 860px; margin: 2.5rem auto; padding: 1.5rem 2rem; background: #132721; border: 1px solid rgba(229,181,103,0.35); border-radius: 10px; }
    h1 { margin: 0 0 0.4rem; color: #e5b567; font-family: Georgia, serif; }
    a { color: #7fd1b9; }
    table { width: 100%; border-collapse: collapse; margin-top: 1.25rem; font-size: 0.9rem; }
    th, td { text-align: left; padding: 0.55rem 0.65rem; border-bottom: 1px solid rgba(229,181,103,0.16); }
    th { color: #e5b567; font-family: monospace; font-size: 0.8rem; }
    code { font-family: "JetBrains Mono", ui-monospace, monospace; font-size: 0.84rem; color: #7fd1b9; }
  </style>
</head>
<body>
  <main>
    <h1>《起源之林》 Forest of Origins API</h1>
    <p>Phase 2 + Phase 3 read-only API backed by SQLite FTS5 (<code>foo-db</code>), live <code>petgraph</code> DAG queries (<code>foo-graph</code>), embedded pure-Rust <code>Oxigraph</code> SPARQL 1.1 (<code>foo-rdf</code>), and compiled <code>Ascent</code> Datalog reasoning &amp; 4-engine SHA-256 audit (<code>foo-datalog</code>).</p>
    <p>Machine-readable spec: <a href="/api/v1/openapi.json"><code>GET /api/v1/openapi.json</code></a></p>
    <table>
      <thead><tr><th>METHOD</th><th>PATH</th><th>DESCRIPTION</th></tr></thead>
      <tbody>
        <tr><td>GET</td><td><code>/health</code></td><td>Health status &amp; SQLite index statistics</td></tr>
        <tr><td>GET</td><td><code>/api/v1/bundle</code></td><td>Full canonical ResolvedBundle snapshot</td></tr>
        <tr><td>GET</td><td><code>/api/v1/vocab/substrates</code></td><td>L0 physical substrates registry</td></tr>
        <tr><td>GET</td><td><code>/api/v1/vocab/environments</code></td><td>L0 plane environments registry</td></tr>
        <tr><td>GET</td><td><code>/api/v1/vocab/guilds</code></td><td>L3 ecological guild tags</td></tr>
        <tr><td>GET</td><td><code>/api/v1/evidence</code></td><td>L4 historical/observational evidence records</td></tr>
        <tr><td>GET</td><td><code>/api/v1/entities</code></td><td>Filter L1/L2 entities by kind/root/substrate/environment/guild/status</td></tr>
        <tr><td>GET</td><td><code>/api/v1/entities/{id}</code></td><td>Entity detail with edges &amp; reverse vernacular links</td></tr>
        <tr><td>GET</td><td><code>/api/v1/search?q=...</code></td><td>Ranked SQLite FTS5 + CJK/ID fallback search</td></tr>
        <tr><td>GET</td><td><code>/api/v1/vernaculars</code></td><td>List resolved vernacular terms (optional grade filter)</td></tr>
        <tr><td>GET</td><td><code>/api/v1/vernaculars/{id}/resolve?year=...</code></td><td>Live temporal vernacular resolution via FooGraph</td></tr>
        <tr><td>GET</td><td><code>/api/v1/graph/ancestors/{clade_id}</code></td><td>Inclusive backbone ancestor clades</td></tr>
        <tr><td>POST</td><td><code>/api/v1/graph/mrca</code></td><td>Compute DAG MRCA &amp; PhylogeneticGrade for clade_ids</td></tr>
        <tr><td>GET</td><td><code>/api/v1/rdf?format=turtle</code></td><td>Export TBox or full corpus in Turtle, N-Triples, or JSON-LD</td></tr>
        <tr><td>GET</td><td><code>/api/v1/sparql?query=...</code></td><td>Read-only SPARQL 1.1 query via embedded Oxigraph</td></tr>
        <tr><td>POST</td><td><code>/api/v1/sparql</code></td><td>Read-only SPARQL 1.1 query (JSON body)</td></tr>
        <tr><td>GET</td><td><code>/api/v1/datalog/reticulate</code></td><td>Full Ascent Datalog reticulate inference report</td></tr>
        <tr><td>GET</td><td><code>/api/v1/datalog/ancestry/{clade_id}</code></td><td>Per-clade backbone, hybrid, and reticulate ancestry vector</td></tr>
        <tr><td>GET</td><td><code>/api/v1/datalog/dependencies</code></td><td>Cross-origin L2 composite/condition/appendix dependencies</td></tr>
        <tr><td>GET</td><td><code>/api/v1/audit/projections</code></td><td>4-engine SHA-256 projection audit &amp; genesis audit event</td></tr>
      </tbody>
    </table>
  </main>
</body>
</html>
"#,
    )
}

#[utoipa::path(
    get,
    path = "/api/v1/bundle",
    tag = "Corpus",
    responses(
        (status = 200, description = "Full ResolvedBundle JSON snapshot", body = serde_json::Value),
        (status = 500, description = "Internal error", body = ErrorResponse)
    )
)]
async fn get_bundle(State(state): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    let bundle = state.db.load_bundle().await?;
    let value = serde_json::to_value(bundle).map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(value))
}

#[utoipa::path(
    get,
    path = "/api/v1/vocab/substrates",
    tag = "Vocabulary",
    responses((status = 200, description = "L0 substrates list", body = Vec<serde_json::Value>))
)]
async fn list_substrates(
    State(state): State<AppState>,
) -> Result<Json<Vec<serde_json::Value>>, ApiError> {
    let items = state.db.list_substrates().await?;
    let values = items
        .into_iter()
        .map(serde_json::to_value)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(values))
}

#[utoipa::path(
    get,
    path = "/api/v1/vocab/environments",
    tag = "Vocabulary",
    responses((status = 200, description = "L0 plane environments list", body = Vec<serde_json::Value>))
)]
async fn list_environments(
    State(state): State<AppState>,
) -> Result<Json<Vec<serde_json::Value>>, ApiError> {
    let items = state.db.list_environments().await?;
    let values = items
        .into_iter()
        .map(serde_json::to_value)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(values))
}

#[utoipa::path(
    get,
    path = "/api/v1/vocab/guilds",
    tag = "Vocabulary",
    responses((status = 200, description = "L3 ecological guilds list", body = Vec<serde_json::Value>))
)]
async fn list_guilds(
    State(state): State<AppState>,
) -> Result<Json<Vec<serde_json::Value>>, ApiError> {
    let items = state.db.list_guilds().await?;
    let values = items
        .into_iter()
        .map(serde_json::to_value)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(values))
}

#[utoipa::path(
    get,
    path = "/api/v1/evidence",
    tag = "Corpus",
    responses((status = 200, description = "L4 evidence records list", body = Vec<serde_json::Value>))
)]
async fn list_evidence(
    State(state): State<AppState>,
) -> Result<Json<Vec<serde_json::Value>>, ApiError> {
    let items = state.db.list_evidence().await?;
    let values = items
        .into_iter()
        .map(serde_json::to_value)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(values))
}

#[utoipa::path(
    get,
    path = "/api/v1/entities",
    tag = "Entities",
    params(EntityQuery),
    responses(
        (status = 200, description = "Filtered L1/L2 entity summaries", body = Vec<EntitySummaryDto>),
        (status = 500, description = "Internal error", body = ErrorResponse)
    )
)]
async fn list_entities(
    State(state): State<AppState>,
    Query(query): Query<EntityQuery>,
) -> Result<Json<Vec<EntitySummaryDto>>, ApiError> {
    let filter = EntityFilter {
        kind: query.kind,
        root_id: query.root_id,
        substrate: query.substrate,
        environment: query.environment,
        guild_id: query.guild_id,
        epistemic_status: query.epistemic_status,
        limit: query.limit,
        offset: query.offset,
    };
    let rows = state.db.list_entities(&filter).await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}

#[utoipa::path(
    get,
    path = "/api/v1/entities/{id}",
    tag = "Entities",
    params(("id" = String, Path, description = "Entity ID (e.g., FOO-CL-000012)")),
    responses(
        (status = 200, description = "Entity detail with incident edges and reverse vernaculars", body = EntityDetailDto),
        (status = 404, description = "Entity not found", body = ErrorResponse)
    )
)]
async fn get_entity(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
) -> Result<Json<EntityDetailDto>, ApiError> {
    let detail = state
        .db
        .get_entity(&id)
        .await?
        .ok_or_else(|| ApiError::NotFound(format!("entity '{id}' not found")))?;
    let dto = EntityDetailDto::try_from(detail).map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(dto))
}

#[utoipa::path(
    get,
    path = "/api/v1/search",
    tag = "Search",
    params(SearchQuery),
    responses(
        (status = 200, description = "Ranked FTS5 + fallback search results", body = SearchResponse),
        (status = 400, description = "Empty query", body = ErrorResponse)
    )
)]
async fn search(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<SearchResponse>, ApiError> {
    let q = query.q.trim().to_owned();
    if q.is_empty() {
        return Err(ApiError::BadRequest(
            "query parameter 'q' must not be empty".to_owned(),
        ));
    }
    let limit = query.limit.unwrap_or(20);
    let hits = state.db.search(&q, query.kind.as_deref(), limit).await?;
    let items: Vec<SearchHitDto> = hits.into_iter().map(Into::into).collect();
    Ok(Json(SearchResponse {
        query: q,
        total: items.len(),
        items,
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/vernaculars",
    tag = "Vernaculars",
    params(VernacularListQuery),
    responses((status = 200, description = "Resolved vernacular terms", body = Vec<serde_json::Value>))
)]
async fn list_vernaculars(
    State(state): State<AppState>,
    Query(query): Query<VernacularListQuery>,
) -> Result<Json<Vec<serde_json::Value>>, ApiError> {
    let items: Vec<ResolvedVernacular> = state.db.list_vernaculars(query.grade.as_deref()).await?;
    let values = items
        .into_iter()
        .map(serde_json::to_value)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(values))
}

#[utoipa::path(
    get,
    path = "/api/v1/vernaculars/{id}/resolve",
    tag = "Vernaculars",
    params(
        ("id" = String, Path, description = "Vernacular ID (e.g., FOO-VN-000005)"),
        VernacularResolveQuery
    ),
    responses(
        (status = 200, description = "Live temporal vernacular resolution", body = VernacularResolveResponse),
        (status = 404, description = "Vernacular not found", body = ErrorResponse)
    )
)]
async fn resolve_vernacular(
    State(state): State<AppState>,
    AxumPath(id): AxumPath<String>,
    Query(query): Query<VernacularResolveQuery>,
) -> Result<Json<VernacularResolveResponse>, ApiError> {
    let raw = state
        .raw_vernaculars
        .iter()
        .find(|v| v.id.0 == id)
        .ok_or_else(|| ApiError::NotFound(format!("vernacular '{id}' not found")))?;

    let resolved = state.graph.resolve_vernacular_at_year(raw, query.year);
    let mut active_target_ids = BTreeSet::new();
    for mapping in &raw.mappings {
        if let Some(y) = query.year
            && !mapping.era_span.contains_year(y)
        {
            continue;
        }
        let target_id = match &mapping.target {
            foo_core::VernacularTargetRef::Clade(cid) => &cid.0,
            foo_core::VernacularTargetRef::Composite(cid) => &cid.0,
            foo_core::VernacularTargetRef::Condition(cid) => &cid.0,
            foo_core::VernacularTargetRef::Appendix(aid) => &aid.0,
        };
        active_target_ids.insert(target_id.clone());
    }

    let resolved_json =
        serde_json::to_value(resolved).map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(VernacularResolveResponse {
        year: query.year,
        resolved: resolved_json,
        active_target_ids: active_target_ids.into_iter().collect(),
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/graph/ancestors/{clade_id}",
    tag = "Graph",
    params(("clade_id" = String, Path, description = "Clade ID (e.g., FOO-CL-000012)")),
    responses(
        (status = 200, description = "Inclusive backbone ancestor clades", body = AncestorsResponse),
        (status = 404, description = "Clade not found", body = ErrorResponse)
    )
)]
async fn get_ancestors(
    State(state): State<AppState>,
    AxumPath(clade_id): AxumPath<String>,
) -> Result<Json<AncestorsResponse>, ApiError> {
    if !state.known_clades.contains(&clade_id) {
        return Err(ApiError::NotFound(format!("clade '{clade_id}' not found")));
    }
    let ancestors: Vec<String> = state
        .graph
        .backbone_ancestors(&CladeId(clade_id.clone()))
        .into_iter()
        .map(|id| id.0)
        .collect();
    Ok(Json(AncestorsResponse {
        clade_id,
        ancestor_clade_ids: ancestors,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/graph/mrca",
    tag = "Graph",
    request_body = MrcaRequest,
    responses(
        (status = 200, description = "Computed DAG MRCA and PhylogeneticGrade", body = MrcaResponse),
        (status = 400, description = "Empty or unknown clade IDs", body = ErrorResponse)
    )
)]
async fn compute_mrca(
    State(state): State<AppState>,
    Json(req): Json<MrcaRequest>,
) -> Result<Json<MrcaResponse>, ApiError> {
    if req.clade_ids.is_empty() {
        return Err(ApiError::BadRequest(
            "clade_ids must contain at least 1 clade ID".to_owned(),
        ));
    }
    let mut set = BTreeSet::new();
    for id in &req.clade_ids {
        if !state.known_clades.contains(id) {
            return Err(ApiError::BadRequest(format!("unknown clade ID '{id}'")));
        }
        set.insert(CladeId(id.clone()));
    }

    let (grade, mrca) = state.graph.classify_clade_set(&set);
    let grade_str = serde_json::to_value(grade)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_else(|| "NON_PHYLOGENETIC".to_owned());

    Ok(Json(MrcaResponse {
        clade_ids: req.clade_ids,
        grade: grade_str,
        mrca_clade_ids: mrca.into_iter().map(|id| id.0).collect(),
    }))
}

/// Query parameters for `GET /api/v1/rdf`.
#[derive(Debug, Deserialize, IntoParams)]
pub struct RdfExportQuery {
    /// Serialization format: `turtle` (default), `ntriples`, or `jsonld`.
    pub format: Option<String>,
    /// Export only the OWL/RDFS/SKOS/PROV `TBox` ontology without corpus instances.
    pub tbox_only: Option<bool>,
}

/// Query parameters for `GET /api/v1/sparql`.
#[derive(Debug, Deserialize, IntoParams)]
pub struct SparqlGetQuery {
    /// Read-only `SPARQL` 1.1 query (`SELECT`, `ASK`, `CONSTRUCT`, `DESCRIBE`).
    pub query: String,
    /// Result format: `json` (default), `csv`, `tsv`, `xml`, `turtle`, or `ntriples`.
    pub format: Option<String>,
}

/// JSON request body for `POST /api/v1/sparql`.
#[derive(Debug, Deserialize, ToSchema)]
pub struct SparqlPostRequest {
    /// Read-only `SPARQL` 1.1 query (`SELECT`, `ASK`, `CONSTRUCT`, `DESCRIBE`).
    pub query: String,
    /// Result format: `json` (default), `csv`, `tsv`, `xml`, `turtle`, or `ntriples`.
    pub format: Option<String>,
}

fn map_rdf_err(err: RdfError) -> ApiError {
    match err {
        RdfError::UnsupportedRdfFormat(_)
        | RdfError::UnsupportedResultFormat(_)
        | RdfError::SparqlSyntax(_) => ApiError::BadRequest(err.to_string()),
        other => ApiError::Internal(other.to_string()),
    }
}

fn execute_sparql(
    state: &AppState,
    raw_query: &str,
    raw_format: Option<&str>,
) -> Result<Response, ApiError> {
    let trimmed = raw_query.trim();
    if trimmed.is_empty() {
        return Err(ApiError::BadRequest("query must not be empty".to_owned()));
    }
    let fmt = SparqlResultFormat::parse_name(raw_format.unwrap_or("json")).map_err(map_rdf_err)?;
    let output = state.rdf.query(trimmed, fmt).map_err(map_rdf_err)?;
    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, output.content_type)],
        output.body,
    )
        .into_response())
}

#[utoipa::path(
    get,
    path = "/api/v1/rdf",
    tag = "Semantic Web",
    params(RdfExportQuery),
    responses(
        (status = 200, description = "Deterministic OWL/RDFS/SKOS/PROV ontology or full corpus graph", content_type = "text/turtle", body = String),
        (status = 400, description = "Unsupported RDF format", body = ErrorResponse),
        (status = 500, description = "Serialization error", body = ErrorResponse)
    )
)]
async fn export_rdf(
    State(state): State<AppState>,
    Query(query): Query<RdfExportQuery>,
) -> Result<Response, ApiError> {
    let fmt = RdfExportFormat::parse_name(query.format.as_deref().unwrap_or("turtle"))
        .map_err(map_rdf_err)?;
    let body = if query.tbox_only.unwrap_or(false) {
        serialize_tbox(fmt)
    } else {
        foo_rdf::serialize_bundle(&state.bundle, fmt, true)
    }
    .map_err(map_rdf_err)?;
    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, fmt.content_type())],
        body,
    )
        .into_response())
}

#[utoipa::path(
    get,
    path = "/api/v1/sparql",
    tag = "Semantic Web",
    params(SparqlGetQuery),
    responses(
        (status = 200, description = "SPARQL 1.1 query result payload", content_type = "application/sparql-results+json", body = String),
        (status = 400, description = "Empty query, syntax error, update rejected, or incompatible format", body = ErrorResponse)
    )
)]
async fn sparql_get(
    State(state): State<AppState>,
    Query(query): Query<SparqlGetQuery>,
) -> Result<Response, ApiError> {
    execute_sparql(&state, &query.query, query.format.as_deref())
}

#[utoipa::path(
    post,
    path = "/api/v1/sparql",
    tag = "Semantic Web",
    request_body = SparqlPostRequest,
    responses(
        (status = 200, description = "SPARQL 1.1 query result payload", content_type = "application/sparql-results+json", body = String),
        (status = 400, description = "Empty query, syntax error, update rejected, or incompatible format", body = ErrorResponse)
    )
)]
async fn sparql_post(
    State(state): State<AppState>,
    Json(req): Json<SparqlPostRequest>,
) -> Result<Response, ApiError> {
    execute_sparql(&state, &req.query, req.format.as_deref())
}

#[utoipa::path(
    get,
    path = "/api/v1/datalog/reticulate",
    tag = "Reasoning & Audit",
    responses(
        (status = 200, description = "Complete Ascent Datalog reticulate inference report", body = serde_json::Value),
        (status = 500, description = "Serialization error", body = ErrorResponse)
    )
)]
async fn get_datalog_reticulate(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let value = serde_json::to_value(state.datalog.report())
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(value))
}

#[utoipa::path(
    get,
    path = "/api/v1/datalog/ancestry/{clade_id}",
    tag = "Reasoning & Audit",
    params(("clade_id" = String, Path, description = "Clade ID (e.g., FOO-CL-000015)")),
    responses(
        (status = 200, description = "Per-clade backbone, hybrid, and weighted reticulate ancestry profile", body = serde_json::Value),
        (status = 404, description = "Clade not found", body = ErrorResponse)
    )
)]
async fn get_datalog_ancestry(
    State(state): State<AppState>,
    AxumPath(clade_id): AxumPath<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let profile = state
        .datalog
        .clade_ancestry(&clade_id)
        .ok_or_else(|| ApiError::NotFound(format!("clade '{clade_id}' not found")))?;
    let value = serde_json::to_value(profile).map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(value))
}

#[utoipa::path(
    get,
    path = "/api/v1/datalog/dependencies",
    tag = "Reasoning & Audit",
    responses(
        (status = 200, description = "Cross-origin L2 dependency closures", body = Vec<serde_json::Value>),
        (status = 500, description = "Serialization error", body = ErrorResponse)
    )
)]
async fn get_datalog_dependencies(
    State(state): State<AppState>,
) -> Result<Json<Vec<serde_json::Value>>, ApiError> {
    let values = state
        .datalog
        .dependencies()
        .iter()
        .map(serde_json::to_value)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(values))
}

#[utoipa::path(
    get,
    path = "/api/v1/audit/projections",
    tag = "Reasoning & Audit",
    responses(
        (status = 200, description = "4-engine SHA-256 projection audit and genesis NomenclaturalEvent", body = serde_json::Value),
        (status = 500, description = "Serialization error", body = ErrorResponse)
    )
)]
async fn get_audit_projections(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let value = serde_json::to_value(state.audit.as_ref())
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(Json(value))
}

/// Canonical `OpenAPI` 3.1 document generated at compile time by `utoipa`.
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Forest of Origins (FOO-Spec) API",
        version = "0.1.0",
        description = "Read-only Phase 2 + Phase 3 API backed by SQLite FTS5 (`foo-db`), live `petgraph` DAG resolution (`foo-graph`), embedded pure-Rust `Oxigraph` SPARQL 1.1 (`foo-rdf`), and compiled `Ascent` Datalog reasoning & 4-engine SHA-256 audit (`foo-datalog`)."
    ),
    paths(
        health,
        openapi_json,
        get_bundle,
        list_substrates,
        list_environments,
        list_guilds,
        list_evidence,
        list_entities,
        get_entity,
        search,
        list_vernaculars,
        resolve_vernacular,
        get_ancestors,
        compute_mrca,
        export_rdf,
        sparql_get,
        sparql_post,
        get_datalog_reticulate,
        get_datalog_ancestry,
        get_datalog_dependencies,
        get_audit_projections,
    ),
    components(
        schemas(
            ErrorResponse,
            StatsDto,
            HealthResponse,
            EntitySummaryDto,
            VernacularSummaryDto,
            EntityDetailDto,
            SearchHitDto,
            SearchResponse,
            VernacularResolveResponse,
            AncestorsResponse,
            MrcaRequest,
            MrcaResponse,
            SparqlPostRequest,
        )
    ),
    tags(
        (name = "System", description = "Service health and OpenAPI specification"),
        (name = "Corpus", description = "Canonical ResolvedBundle and L4 evidence"),
        (name = "Vocabulary", description = "L0/L3 controlled vocabularies"),
        (name = "Entities", description = "L1/L2 entity filtering and detail lookup"),
        (name = "Search", description = "SQLite FTS5 + CJK/ID search"),
        (name = "Vernaculars", description = "L4 vernacular terms and live temporal slicing"),
        (name = "Graph", description = "Live petgraph backbone ancestor and MRCA queries"),
        (name = "Semantic Web", description = "OWL/RDFS/SKOS/PROV RDF export and embedded Oxigraph SPARQL 1.1"),
        (name = "Reasoning & Audit", description = "Ascent Datalog reticulate reasoning and 4-engine SHA-256 projection audit")
    )
)]
pub struct ApiDoc;

/// Builds the complete `axum 0.8` read-only API router with permissive CORS.
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/v1/openapi.json", get(openapi_json))
        .route("/api/v1/docs", get(docs_html))
        .route("/api/v1/bundle", get(get_bundle))
        .route("/api/v1/vocab/substrates", get(list_substrates))
        .route("/api/v1/vocab/environments", get(list_environments))
        .route("/api/v1/vocab/guilds", get(list_guilds))
        .route("/api/v1/evidence", get(list_evidence))
        .route("/api/v1/entities", get(list_entities))
        .route("/api/v1/entities/{id}", get(get_entity))
        .route("/api/v1/search", get(search))
        .route("/api/v1/vernaculars", get(list_vernaculars))
        .route("/api/v1/vernaculars/{id}/resolve", get(resolve_vernacular))
        .route("/api/v1/graph/ancestors/{clade_id}", get(get_ancestors))
        .route("/api/v1/graph/mrca", post(compute_mrca))
        .route("/api/v1/rdf", get(export_rdf))
        .route("/api/v1/sparql", get(sparql_get).post(sparql_post))
        .route("/api/v1/datalog/reticulate", get(get_datalog_reticulate))
        .route(
            "/api/v1/datalog/ancestry/{clade_id}",
            get(get_datalog_ancestry),
        )
        .route(
            "/api/v1/datalog/dependencies",
            get(get_datalog_dependencies),
        )
        .route("/api/v1/audit/projections", get(get_audit_projections))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use axum::body::Body;
    use axum::http::Request;
    use foo_core::{FooDocument, SCHEMA_VERSION};
    use foo_graph::validate_and_resolve;
    use http_body_util::BodyExt;
    use tower::ServiceExt;
    use walkdir::WalkDir;

    use super::*;

    async fn test_router() -> Router {
        let data_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        let mut files = Vec::new();
        for entry in WalkDir::new(&data_dir) {
            let entry = entry.expect("walk data/");
            if entry.file_type().is_file()
                && entry
                    .path()
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("toml"))
            {
                files.push(entry.into_path());
            }
        }
        files.sort();
        let mut merged = FooDocument::empty();
        for path in files {
            let text = fs::read_to_string(&path).expect("read toml");
            let doc: FooDocument = toml::from_str(&text).expect("parse toml");
            assert_eq!(doc.schema_version, SCHEMA_VERSION);
            merged.extend_from(doc);
        }
        let bundle = validate_and_resolve(&merged).expect("validate corpus");
        let db = FooDatabase::open_in_memory().await.expect("open db");
        db.rebuild_from_bundle(&bundle)
            .await
            .expect("rebuild index");
        let state = AppState::from_db(db).await.expect("build app state");
        build_router(state)
    }

    async fn send_json(app: &Router, req: Request<Body>) -> (StatusCode, serde_json::Value) {
        let resp = app.clone().oneshot(req).await.expect("oneshot request");
        let status = resp.status();
        let bytes = resp
            .into_body()
            .collect()
            .await
            .expect("collect body")
            .to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).expect("parse json body");
        (status, json)
    }

    #[tokio::test]
    #[allow(clippy::too_many_lines)]
    async fn api_endpoints_serve_fts5_filters_temporal_slicing_and_mrca() {
        let app = test_router().await;

        let (st, health) = send_json(
            &app,
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(health["stats"]["clades"], 20);
        assert_eq!(health["stats"]["vernaculars"], 10);

        let (st, spec) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/openapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        for path in [
            "/api/v1/search",
            "/api/v1/entities/{id}",
            "/api/v1/vernaculars/{id}/resolve",
            "/api/v1/graph/mrca",
        ] {
            assert!(spec["paths"].get(path).is_some(), "missing path {path}");
        }

        let (st, sidhe) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/search?q=sidhe")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(sidhe["total"].as_u64().unwrap_or(0) >= 2);

        let (st, fox) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/search?q=%E7%8B%90%E5%A6%96")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(
            fox["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item["id"] == "FOO-VN-000008")
        );

        let (st, subspace) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/entities?kind=clade&substrate=SUB:NBY.HDP")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(subspace.as_array().unwrap().len(), 4);

        let (st, detail) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/entities/FOO-CL-000012")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(detail["incoming_edges"].as_array().unwrap().len(), 2);

        let (st, _) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/entities/FOO-CL-999999")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);

        let (st, fairy_1400) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/vernaculars/FOO-VN-000005/resolve?year=1400")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(
            fairy_1400["resolved"]["computed_phylogenetic_grade"],
            "PARAPHYLETIC"
        );

        let (st, fairy_2026) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/vernaculars/FOO-VN-000005/resolve?year=2026")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(
            fairy_2026["resolved"]["computed_phylogenetic_grade"],
            "POLYPHYLETIC"
        );

        let (st, deity_bce) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/vernaculars/FOO-VN-000006/resolve?year=-1000")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(
            deity_bce["resolved"]["computed_phylogenetic_grade"],
            "NON_PHYLOGENETIC"
        );

        let (st, anc) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/graph/ancestors/FOO-CL-000012")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(
            anc["ancestor_clade_ids"],
            serde_json::json!([
                "FOO-CL-000009",
                "FOO-CL-000010",
                "FOO-CL-000011",
                "FOO-CL-000012"
            ])
        );

        let (st, mrca) = send_json(
            &app,
            Request::builder()
                .method("POST")
                .uri("/api/v1/graph/mrca")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"clade_ids":["FOO-CL-000010","FOO-CL-000011"]}"#,
                ))
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(mrca["grade"], "POLYPHYLETIC");
        assert_eq!(mrca["mrca_clade_ids"], serde_json::json!(["FOO-CL-000009"]));

        let (st, _) = send_json(
            &app,
            Request::builder()
                .method("POST")
                .uri("/api/v1/graph/mrca")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"clade_ids":[]}"#))
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    async fn send_text(app: &Router, req: Request<Body>) -> (StatusCode, String, String) {
        let resp = app.clone().oneshot(req).await.expect("oneshot request");
        let status = resp.status();
        let ctype = resp
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_owned();
        let bytes = resp
            .into_body()
            .collect()
            .await
            .expect("collect body")
            .to_bytes();
        let body = String::from_utf8(bytes.to_vec()).expect("utf8 body");
        (status, ctype, body)
    }

    #[tokio::test]
    #[allow(clippy::too_many_lines)]
    async fn semantic_web_endpoints_serve_rdf_and_sparql() {
        let app = test_router().await;

        let (st, spec) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/openapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(spec["paths"].get("/api/v1/rdf").is_some());
        assert!(spec["paths"].get("/api/v1/sparql").is_some());

        let (st, ctype, ttl) = send_text(
            &app,
            Request::builder()
                .uri("/api/v1/rdf?format=turtle")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(ctype.starts_with("text/turtle"));
        assert!(ttl.contains("owl:Ontology"));
        assert!(ttl.contains("FOO-CL-000012"));

        let (st, ctype, tbox) = send_text(
            &app,
            Request::builder()
                .uri("/api/v1/rdf?format=turtle&tbox_only=true")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(ctype.starts_with("text/turtle"));
        assert!(tbox.contains("foo:CladeNode"));
        assert!(!tbox.contains("FOO-CL-000012"));

        let (st, ctype, nt) = send_text(
            &app,
            Request::builder()
                .uri("/api/v1/rdf?format=ntriples")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(ctype.starts_with("application/n-triples"));
        assert_ne!(nt, "");

        let (st, ctype, jsonld) = send_text(
            &app,
            Request::builder()
                .uri("/api/v1/rdf?format=jsonld")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(ctype.starts_with("application/ld+json"));
        let _: serde_json::Value = serde_json::from_str(&jsonld).expect("valid json-ld");

        let (st, _) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/rdf?format=yaml")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);

        // GET /api/v1/sparql SELECT JSON & CSV
        let (st, ctype, sel_json) = send_text(
            &app,
            Request::builder()
                .uri("/api/v1/sparql?query=SELECT%20(COUNT(%3Fc)%20AS%20%3Fn)%20WHERE%20%7B%20%3Fc%20a%20foo%3ACladeNode%20%7D&format=json")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(ctype.starts_with("application/sparql-results+json"));
        let parsed: serde_json::Value = serde_json::from_str(&sel_json).expect("sparql json");
        assert_eq!(parsed["results"]["bindings"][0]["n"]["value"], "20");

        let (st, ctype, sel_csv) = send_text(
            &app,
            Request::builder()
                .uri("/api/v1/sparql?query=SELECT%20%3Fid%20WHERE%20%7B%20%3Fr%20a%20foo%3AOriginRoot%20%3B%20dcterms%3Aidentifier%20%3Fid%20%7D%20ORDER%20BY%20%3Fid&format=csv")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(ctype.starts_with("text/csv"));
        assert!(sel_csv.contains("FOO-RT-000001"));

        // GET /api/v1/sparql ASK JSON & CONSTRUCT Turtle
        let (st, _, ask_body) = send_text(
            &app,
            Request::builder()
                .uri("/api/v1/sparql?query=ASK%20%7B%20foor%3AFOO-CL-000012%20a%20foo%3ACladeNode%20%7D&format=json")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let ask_json: serde_json::Value = serde_json::from_str(&ask_body).expect("ask json");
        assert_eq!(ask_json["boolean"], true);

        let (st, ctype, construct_body) = send_text(
            &app,
            Request::builder()
                .uri("/api/v1/sparql?query=CONSTRUCT%20%7B%20%3Fv%20foo%3AcomputedPhylogeneticGrade%20%3Fg%20%7D%20WHERE%20%7B%20%3Fv%20a%20foo%3AVernacularTerm%20%3B%20foo%3AcomputedPhylogeneticGrade%20%3Fg%20%7D&format=turtle")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(ctype.starts_with("text/turtle"));
        assert!(construct_body.contains("foo:computedPhylogeneticGrade"));

        // POST /api/v1/sparql valid query and rejected UPDATE / syntax error
        let (st, post_json) = send_json(
            &app,
            Request::builder()
                .method("POST")
                .uri("/api/v1/sparql")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"query":"SELECT (COUNT(?r) AS ?roots) WHERE { ?r a foo:OriginRoot }","format":"json"}"#,
                ))
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(post_json["results"]["bindings"][0]["roots"]["value"], "8");

        let (st, _) = send_json(
            &app,
            Request::builder()
                .method("POST")
                .uri("/api/v1/sparql")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"query":"INSERT DATA { foor:Bad a foo:CladeNode }"}"#,
                ))
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);

        let (st, _) = send_json(
            &app,
            Request::builder()
                .method("POST")
                .uri("/api/v1/sparql")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"query":"SELECT ?x WHERE {{{"}"#))
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn datalog_and_audit_endpoints_serve_reasoning_and_digests() {
        let app = test_router().await;

        let (st, spec) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/openapi.json")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        for path in [
            "/api/v1/datalog/reticulate",
            "/api/v1/datalog/ancestry/{clade_id}",
            "/api/v1/datalog/dependencies",
            "/api/v1/audit/projections",
        ] {
            assert!(spec["paths"].get(path).is_some(), "missing path {path}");
        }

        let (st, ret) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/datalog/reticulate")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(ret["invariants"]["checks_passed"], 3);
        assert!(
            ret["hybrid_clades"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v == "FOO-CL-000012")
        );

        let (st, anc) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/datalog/ancestry/FOO-CL-000015")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let from_stem = anc["reticulate_ancestors"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["source_clade_id"] == "FOO-CL-000001")
            .expect("FOO-CL-000001 reticulate ancestor");
        assert_eq!(from_stem["min_hops"], 2);
        assert!((from_stem["max_strength"].as_f64().unwrap() - 0.56).abs() < 1e-6);

        let (st, _) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/datalog/ancestry/FOO-CL-999999")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);

        let (st, deps) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/datalog/dependencies")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let deps_arr = deps.as_array().unwrap();
        for id in ["FOO-CP-000002", "FOO-CP-000004"] {
            let entry = deps_arr
                .iter()
                .find(|d| d["entity_id"] == id)
                .expect("composite entry");
            assert_eq!(entry["is_cross_origin"], true);
            assert_eq!(entry["reticulate_coupled"], true);
        }

        let (st, audit) = send_json(
            &app,
            Request::builder()
                .uri("/api/v1/audit/projections")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(audit["engine_checks"].as_array().unwrap().len(), 4);
        assert_eq!(audit["audit_event"]["prev_event_hash"], "GENESIS");
        assert_eq!(audit["rdf_invariants_passed"], 9);
        assert_eq!(audit["datalog_invariants_passed"], 3);
    }
}
