# RFC 0000: <Title>

- **Status**: Draft | Proposed | Accepted | Rejected | Superseded
- **Authors**: <Name / GitHub handle>
- **Created**: YYYY-MM-DD
- **Axioms Affected**: `AX-XX` (or `None`)
- **Invariants Affected**: `INV-*` (or `None`)

## Summary

One-paragraph summary of the change and its motivation.

## Motivation

Why does the current `FOO-Spec` specification or reference implementation need this change? Include concrete folklore, xenobiology, or synthetic-mind examples.

## Proposal

Detailed specification of domain type changes (`foo-core`), graph invariant changes (`foo-graph`), corpus format changes (`data/`), or CLI/Wasm API changes.

## Alternatives Considered

Outline alternative designs considered and why they were not chosen.

## Backwards Compatibility & Migration

Describe impacts on `schemas/foo-spec.schema.json`, `web/src/generated/`, existing TOML files under `data/`, and downstream tools.

## Verification

List concrete tests, `INV-*` assertions, and `taplo` / `foo-cli` checks required before merging.
