# Atomic to Async

An educational Rust concurrency lab that builds understanding from atomic
operations and synchronization primitives toward task schedulers and
asynchronous runtimes.

Correctness, explicit semantics, and readable implementations take priority
over premature optimization. This project is a learning resource, not a
production runtime or a replacement for established libraries.

## Current status

The repository is at the engineering-foundation stage. The first component
designs and implementations will be added incrementally; see [ROADMAP.md](ROADMAP.md)
for the current sequence and acceptance criteria. Component interfaces and
invariants are reviewed before implementation as described in [AGENTS.md](AGENTS.md).

## Requirements

- Rust stable with Edition 2024 support

## Basic checks

Run from the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --doc
```

Concurrency model checking and Miri checks will be added when a component
needs them. Stress tests alone are not treated as proof of correctness.

## Project documents

- [PROJECT_PLAN.md](PROJECT_PLAN.md): goals, architecture, and engineering principles
- [ROADMAP.md](ROADMAP.md): near-term implementation stages and acceptance criteria
- [AGENTS.md](AGENTS.md): repository-specific collaboration and correctness rules
- [docs/testing.md](docs/testing.md): intended locations and limits of validation methods
