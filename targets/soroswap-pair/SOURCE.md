# Soroswap pair wasm

Compiled from third-party code. Shoal ships the compiled wasm only, no source.

- Repository: https://github.com/soroswap/core
- License: Apache-2.0, copied in `LICENSE` next to this file.
- Crate: `contracts/pair` (soroban-sdk 20). It imports the token wasm at compile time, so `contracts/token` is built first.
- Toolchain: Rust 1.76.0, target `wasm32-unknown-unknown`.
- Build: `cd contracts/token && cargo build --target wasm32-unknown-unknown --release`, then the same in `contracts/pair`. Output `contracts/pair/target/wasm32-unknown-unknown/release/soroswap_pair.wasm`.
- Rebuild with `scripts/build-targets.sh`. A rebuild may not match the hash below byte for byte; the matrix result is the same.

| File | Commit | Date | sha256 |
|---|---|---|---|
| `targets/soroswap-pair-2adfed2.wasm` | `2adfed2e30cdc37a9d783509be3f89c84b7a1186` | 2026-12-10 | `5a99b6a7ed49013df7d9c22ff8897441c1171265d5386b3996663931515a1328` |
