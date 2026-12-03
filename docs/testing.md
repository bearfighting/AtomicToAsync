# Validation layout

Validation is added with the component it supports; this document defines the intended locations, not a claim that every tool is already configured.

- Small implementation-specific unit tests live beside the component or in its module.
- Public behavior and multi-component usage tests live under `tests/`.
- Loom models live in a dedicated test module or integration test with a `loom` feature/configuration, using Loom synchronization types throughout the model.
- Miri-compatible tests remain separate from OS-specific tests and are run only for applicable code.
- Platform-specific implementations and tests are isolated by module boundaries and `cfg` conditions; Linux I/O experiments do not leak into portable synchronization APIs.

Stress tests can reveal bugs but do not prove concurrency correctness. Each component design records which validation methods apply and their limits.
