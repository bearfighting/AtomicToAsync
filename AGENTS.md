# Rust Concurrency Lab — Engineering Principles

## Project Goal

This project is an educational implementation of concurrency primitives, concurrent data structures, task schedulers, and asynchronous runtimes in Rust.

Correctness, explicit semantics, architectural clarity, and educational value take priority over premature optimization.

## Design First

Before implementing a component:

1. Define its responsibilities and boundaries.
2. Define public types and interfaces.
3. Specify invariants and state transitions.
4. Define ownership and lifecycle semantics.
5. Specify failure, cancellation, and shutdown behavior.
6. Obtain design approval before implementation.

## Concurrency Correctness

- Every unsafe block must include a meaningful SAFETY explanation.
- Every unsafe Send or Sync implementation must be justified.
- Every nontrivial atomic ordering must be explained.
- Explicitly consider races, deadlocks, starvation, lost wakeups, and cancellation safety.
- Do not treat successful compilation or stress testing as proof of correctness.

## Architecture

- Prefer small, cohesive components.
- Keep scheduling, execution, synchronization, and I/O responsibilities separate.
- Avoid circular dependencies.
- Keep low-level components independent of the runtime.
- Do not introduce abstractions without a concrete purpose.
- Do not change approved public interfaces without discussion.

## Implementation Strategy

Implement the simplest correct version first.

Introduce optimized versions only when their trade-offs can be explained and measured.

Preserve reference implementations for comparison.

## Validation

Each component must include:

- Functional tests.
- Relevant concurrent execution tests.
- Loom models where applicable.
- Miri-compatible tests where applicable.
- Benchmarks.
- Practical usage examples.
- Documentation of known limitations.

## Educational Requirements

Explain not only how an implementation works, but also:

- Why it is designed this way.
- Which alternatives exist.
- Which invariants guarantee correctness.
- Which workloads benefit from the design.
- Which limitations remain.

Compare the implementation with relevant Rust standard library or ecosystem implementations after completing the initial design.
