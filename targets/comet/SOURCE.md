# Comet pool wasm

Compiled from third-party code. Shoal ships the compiled wasm only, no source.

- Repository: https://github.com/CometDEX/comet-contracts-v1
- License: AGPL-3.0, copied in `LICENSE` next to this file.
- Crate: `contracts` (soroban-sdk 20).
- Toolchain: Rust 1.76.0, target `wasm32-unknown-unknown`. Current stable Rust fails on `ethnum 1.5.0` with error E0512.
- Build: `cd contracts && cargo build --target wasm32-unknown-unknown --release`, output `target/wasm32-unknown-unknown/release/contracts.wasm`.
- Rebuild both files with `scripts/build-targets.sh`.

| File | Commit | Date | sha256 |
|---|---|---|---|
| `targets/comet-ef4cbfad.wasm` | `ef4cbfad0a35202ad267c14d163d2f362995a8d3` | 2024-05-02 | `3ace1550d82aaa56152b23d7a857b8f517b1faea9cbc3eddfecdcee28280b3cf` |
| `targets/comet-d2fa3a4b.wasm` | `d2fa3a4bf26debe603f5fcd917593bbc5349968f` | 2026-08-25 | `5a0099594aa8e992e978f74c4408395209cb864b34c8d2204dbea6ba6d5dba32` |

`ef4cbfad` is the code that was exploited on 2026-08-25: `swap_exact_amount_in` accepted the same token as input and output. `d2fa3a4b` ("fix: reject same-token swaps to prevent reserve corruption") adds the check.
