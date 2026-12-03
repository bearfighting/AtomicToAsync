//! An educational laboratory for understanding Rust concurrency, from atomics
//! and synchronization primitives to asynchronous runtimes.
//!
//! Implementations in this crate prioritize explicit contracts, readable
//! invariants, and correctness reasoning over production performance. The
//! crate is being built incrementally; modules are added after their design
//! and public interfaces have been reviewed.

#![warn(unsafe_op_in_unsafe_fn)]
