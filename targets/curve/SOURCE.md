# Curve StableSwap wasm

Compiled third-party code. Curve has not published the Soroban source, so
shoal tests the compiled wasm that Curve committed as test fixtures to its
frontend repository. Shoal ships those files unchanged.

- Repository: https://github.com/curvefi/curve-frontend
- Path: `tests/cypress/fixtures/stellar/`
- License: MIT, copied in `LICENSE` next to this file.
- Contract metadata: `stableswap-pool` version 0.1.0, soroban-sdk 29.0.1.

These are Curve's published test build, not the code of Curve's mainnet
pools. The first mainnet pool (`CCCIPCJDDIGV7HAVUNAWHOLD3LGJ7N6OLS5RMGQXJFT2QBDNHMF2DKNI`)
runs a different build: version 1.0.0, soroban-sdk 26.1.1, sha256
`4cbbec8e3604da9fb1115949ca737f5c26641a9b580974bd37c0980e7192b631`.

| File | Upstream file | Commit | Date | sha256 |
|---|---|---|---|---|
| `targets/curve-pool2-5e9a846.wasm` | `pool-coins-2.wasm` | `5e9a8460480aa5fe113e13b0fd0aeb598bfd5eb6` | 2026-11-09 | `3c0eec597c78b3faa5a0974a5d9258aa2222a93a3fd4c2afb7f4890ed13c2839` |
| `targets/curve-pool3-5e9a846.wasm` | `pool-coins-3.wasm` | `5e9a8460480aa5fe113e13b0fd0aeb598bfd5eb6` | 2026-11-09 | `fc3e1797a1a549ce1c4757fa70ad88dbc8f9ac55ad68236634d3b5627d239c0e` |
| `targets/curve-factory-5e9a846.wasm` | `factory.wasm` | `5e9a8460480aa5fe113e13b0fd0aeb598bfd5eb6` | 2026-11-09 | `b15feab308983d700d5d9db40a26e270e103de7caefdc8c0f929e6132da72c3d` |

The adapter deploys each pool through this factory, because the pools refuse
to run otherwise. Every token is declared as asset type 0 (plain): the test
build refuses to deploy a pool with asset type 2.
