//! Runs compiled Soroban pools against misbehaving tokens and checks pool
//! invariants after every action.
//!
//! Targets are loaded from wasm at runtime, so a pool built with an old
//! soroban-sdk runs on this crate's host without its original toolchain.

pub mod adapter;
pub mod aquarius;
pub mod asset;
pub mod comet;
pub mod curve;
pub mod invariant;
pub mod known_design;
pub mod layout;
pub mod naive;
pub mod report;
pub mod rng;
pub mod scenario;
pub mod stellar_example;
pub mod univ2;
