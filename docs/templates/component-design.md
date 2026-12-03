# Component Design: <name>

## Problem and non-goals

What problem does the component solve? What is intentionally out of scope?

## Responsibilities and boundaries

What does the component own, and what belongs to neighboring components?

## Public API and ownership

List public types, methods, trait bounds, ownership transfer, and borrowing rules.

## Semantics and failure behavior

Describe return values, errors, panic behavior, cancellation, drop, and shutdown.

## State machine and invariants

List legal states and transitions. State the invariants each operation must preserve.

## Concurrency and safety argument

Discuss races, deadlocks, starvation, lost wakeups, and cancellation safety as applicable.
Explain each nontrivial atomic ordering and every `unsafe` block or unsafe trait implementation.

## Validation plan

List functional and concurrent scenarios. Identify whether Loom, Miri, or other tools apply,
and what those tools cannot establish.

## Alternatives and trade-offs

Describe plausible alternatives and why this design is selected.

## Known limitations

Record progress guarantees, platform constraints, and behavior not promised by the API.
