//! Runs compiled Soroban pools against misbehaving tokens and checks pool
//! invariants after every action.
//!
//! Targets are loaded from wasm at runtime, so a pool built with an old
//! soroban-sdk runs on this crate's host without its original toolchain.

pub mod comet;
