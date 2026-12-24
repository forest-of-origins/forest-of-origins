# Stage 1: Pure-Rust builder (foo-cli + foo-server + precomputed corpus artifacts)
FROM rust:1-bookworm AS builder

WORKDIR /src

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY data ./data

RUN cargo build --release --locked --bin foo-cli --bin foo-server

RUN mkdir -p /out/artifacts \
    && /src/target/release/foo-cli validate /src/data \
    && /src/target/release/foo-cli build-bundle --data /src/data --out /out/artifacts/bundle.json \
    && /src/target/release/foo-cli build-index --data /src/data --out /out/artifacts/foo-index.sqlite \
    && /src/target/release/foo-cli export-rdf --data /src/data --format turtle --out /out/artifacts/foo-corpus.ttl \
    && /src/target/release/foo-cli export-rdf --data /src/data --format ntriples --out /out/artifacts/foo-corpus.nt \
    && /src/target/release/foo-cli export-rdf --data /src/data --format jsonld --out /out/artifacts/foo-corpus.jsonld \
    && /src/target/release/foo-cli audit --data /src/data --out /out/artifacts/foo-audit.json \
    && strip /src/target/release/foo-cli /src/target/release/foo-server

# Stage 2: Minimal non-root Debian runtime
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 foo \
    && useradd --uid 10001 --gid 10001 --no-create-home --shell /usr/sbin/nologin foo

WORKDIR /app

COPY --from=builder /src/target/release/foo-cli /usr/local/bin/foo-cli
COPY --from=builder /src/target/release/foo-server /usr/local/bin/foo-server
COPY --from=builder /src/data /app/data
COPY --from=builder /out/artifacts /app/artifacts

LABEL org.opencontainers.image.title="Forest of Origins (FOO-Spec)" \
      org.opencontainers.image.description="Pure-Rust taxonomy & ontology CLI and read-only API server with prebuilt SQLite FTS5, RDF/SPARQL 1.1, Ascent Datalog, and 4-engine SHA-256 audit artifacts." \
      org.opencontainers.image.source="https://github.com/forest-of-origins/forest-of-origins" \
      org.opencontainers.image.licenses="MIT OR Apache-2.0"

USER 10001:10001

EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD ["curl", "-fsS", "http://127.0.0.1:8080/health"]

CMD ["foo-server", "serve", "--db", "/app/artifacts/foo-index.sqlite", "--bind", "0.0.0.0:8080"]
