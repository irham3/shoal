# Aquarius constant-product pool wasm

Compiled third-party code, unchanged. Aquarius published this source and wasm
for its May 2025 audit contest, in a repository Certora hosts.

- Repository: https://github.com/Certora/aquarius-cantina-fv
- Path: `contracts/`
- License: Apache-2.0, copied in `LICENSE` next to this file.
- Source: `liquidity_pool` and `token`, workspace version 1.5.0, soroban-sdk 22.0.6.

This is an old version, from before the drain of 2026-12-06. Aquarius added
input validation to all its pools and upgraded them that same day
([post-mortem summary](https://lumenloop.com/news/ultra-token-aquarius-post-mortem-december-6-incident)).
A result for this file says nothing about the pools on mainnet today.

The pool's hash also appears in
[stellar-experimental/contract-wasms](https://github.com/stellar-experimental/contract-wasms),
a public copy of the code seen on Stellar mainnet, with no contract listed as
using it.

| File | Upstream file | Commit | Date | sha256 |
|---|---|---|---|---|
| `targets/aquarius-pool-03a865a.wasm` | `soroban_liquidity_pool_contract.wasm` | `03a865a2b1ccb1e8f20e2754b885f393a6c5e77d` | 2025-08-26 | `b54ba37b7bb7dd69a7759caa9eec70e9e13615ba3b009fc23c4626ae9dffa27f` |
| `targets/aquarius-lp-token-03a865a.wasm` | `soroban_token_contract.wasm` | `03a865a2b1ccb1e8f20e2754b885f393a6c5e77d` | 2025-08-26 | `596ace8b855436478512821a2e0ecb02973b1bad0a4057dc541fd0ca4d7cf037` |

The pool deploys the LP token itself, so the adapter uploads that wasm first.
The pool also reports its reserves to a "plane" contract used for quoting. The
adapter registers a stub that ignores them. Rewards are not configured.
