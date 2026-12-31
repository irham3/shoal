# Results

Every row below comes from one command run in a fresh clone. Reports group the rows that are not PASS by root cause: one bug that shows up with many token classes, that breaks several invariants in one action, or that stops the pool in the same way after different sequences, is one FAIL root cause covering many rows. The full reports, with a replay command for every root cause and every row, are in [`docs/reports/`](reports/).

A matrix run plays the fixed sequences against a pool seeded with each token behavior (the zoo classes plus a real SAC with authorization revoke and one with clawback) and checks 4 invariants per sequence. Sequences that need an issuer power the token lacks are skipped, which leaves 72 sequences and 288 checks. Comet, Aquarius, Stellar's example pool and the naive pool also have an exact-output swap, which adds one sequence per token: 83 sequences and 332 checks.

| Target | Exit | FAIL root causes (rows) | KNOWN-DESIGN root causes (rows) | PASS |
|---|---|---|---|---|
| Comet `ef4cbfad`, exploited 2026-08-25 | 1 | **1** (9) | 5 (12) | 311 |
| Comet `d2fa3a4b`, the fix | 0 | 0 | 5 (10) | 322 |
| Soroswap pair `2adfed2` | 0 | 0 | 5 (15) | 273 |
| Curve StableSwap, published test build v0.1.0, 2 coins | 0 | 0 | 3 (5) | 283 |
| Curve StableSwap, published test build v0.1.0, 3 coins | 0 | 0 | 3 (5) | 283 |
| Aquarius constant-product pool v1.5.0, before the December fix | 1 | **1** (3) | 5 (10) | 319 |
| Stellar's example liquidity pool, `2c482d3e` | 1 | **1** (7) | 4 (15) | 307 |
| `fixtures/naive-pool`, ours, broken on purpose | 1 | **6** (24) | 0 | 308 |

The commands, in the same order:

```bash
cargo run -p shoal-cli -- matrix --target targets/comet-ef4cbfad.wasm --adapter balancer-v1
cargo run -p shoal-cli -- matrix --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1
cargo run -p shoal-cli -- matrix --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair
cargo run -p shoal-cli -- matrix --target targets/curve-pool2-5e9a846.wasm --adapter curve-stableswap
cargo run -p shoal-cli -- matrix --target targets/curve-pool3-5e9a846.wasm --adapter curve-stableswap --layout 3x33
cargo run -p shoal-cli -- matrix --target targets/aquarius-pool-03a865a.wasm --adapter aquarius
cargo run -p shoal-cli -- matrix --target targets/stellar-example-pool-2c482d3e.wasm --adapter stellar-example
cargo run -p shoal-cli -- matrix --adapter naive-pool
```

What broke:

- **Comet `ef4cbfad`:** I1 on `same_token_swap`, across 9 token classes. The books miss the amount paid in, the bug class of the August exploit.
- **Comet `d2fa3a4b`:** nothing. The same-token swap is rejected.
- **Soroswap:** no FAIL. The known-design rows include `skim` paying a rebase to any caller, and swaps blocked until `sync`.
- **Curve:** no FAIL, with the same result for 2 and 3 coins. The known-design rows are fee-on-transfer books on a plain pool, and a token whose transfer returns quietly. The wasm comes from the `curvefi/curve-frontend` fixtures at `5e9a846`.
- **Aquarius v1.5.0:** `exact_output_swap` with the `transfer_returns_quietly` token. A maximum of 2^128 - 1 becomes a negative transfer, the token ignores it, and the trader gets 50 tokens for nothing. This is the pool side of the 2026-12-06 drain, in Aquarius's own code. It breaks I1, I2 and I3 at once, so one root cause covers three rows. Aquarius fixed it that day; this wasm is from before, and [its origin](../targets/aquarius/SOURCE.md) is public.
- **Stellar's example pool:** swaps stop when the reserves get large. The K check multiplies both reserves, each scaled by 1000, in an `i128`, so it overflows once 1,000,000 times the product of the reserves passes the `i128` limit. With two 7-decimal tokens that is about 1.3 billion of each. With one 18-decimal token, the 10,000 of each token that shoal seeds is enough, so the pool is blocked whichever sequence runs: one root cause, seven rows. In that second pool the share arithmetic overflows too: a new deposit fails, and so does withdrawing everything at once. Two smaller withdrawals emptied it, so no funds are lost. The oversized maximum does nothing here: the pool only compares it with the price. The code is [an example](../targets/stellar-example/SOURCE.md), and the overflow matters to anyone who starts a pool from it.
- **naive-pool:** the same-token swap breaks I1 for all 11 token behaviors. Fee-on-transfer breaks I1 and I2 in several sequences, and quiet transfers break I1, I2 and I3. In `exact_output_swap`, a maximum of 2^128 - 1 lets a trader with a quiet token buy 50 tokens for nothing, the bug class of the December Aquarius drain.

## Fuzzing

Seeded fuzz, 10 seeds of 40 random steps per token behavior:

| Target | Exit | FAIL root causes (rows) | KNOWN-DESIGN root causes (rows) | PASS |
|---|---|---|---|---|
| Comet `d2fa3a4b` | 0 | 0 | 4 (22) | 418 |
| Comet `ef4cbfad` | 1 | **1** (90) | 4 (32) | 318 |
| Aquarius v1.5.0 | 0 | 0 | 4 (22) | 418 |
| Stellar's example pool | 0 | **1** (10) | 3 (20) | 410 |

```bash
cargo run -p shoal-cli -- fuzz --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1 --seed 1 --steps 40 --runs 10
cargo run -p shoal-cli -- fuzz --target targets/comet-ef4cbfad.wasm --adapter balancer-v1 --seed 1 --steps 40 --runs 10
cargo run -p shoal-cli -- fuzz --target targets/aquarius-pool-03a865a.wasm --adapter aquarius --seed 1 --steps 40 --runs 10
cargo run -p shoal-cli -- fuzz --target targets/stellar-example-pool-2c482d3e.wasm --adapter stellar-example --seed 1 --steps 40 --runs 10
```

On the exploited Comet build, random sequences reach the same-token swap on their own. On Aquarius they miss the bug, because fuzzing sends exact-input swaps only. The fixed sequences find it.

## What KNOWN-DESIGN means here

A KNOWN-DESIGN row is an invariant that did break, for a reason that is documented or inherent to the pool's design. Each one is listed with its reason and a source in `crates/harness/known_design/<adapter>.toml`:

- Comet books the amount named in `transfer_from`, so a fee-on-transfer token breaks its books. Balancer v1, which Comet ports, was drained this way through the STA token in June 2020.
- A token whose `transfer_from` returns quietly when the sender is short breaks SEP-41, and Comet and Curve rely on SEP-41 there.
- Aquarius books the amount named in the transfer. Its documentation lists fee-on-transfer tokens as unsupported. It relies on SEP-41 for a sender who is short, as Comet and Curve do. The oversized maximum is not on this list: it stays a FAIL.
- Stellar's example pool refuses to sell a fee-on-transfer token, because it receives less than it priced. It takes `balance()` as the truth, as the Soroswap pair does. After a balance drop its swaps fail until someone withdraws zero shares, which stores the current balances; that is its NOTE row.
- The Soroswap pair pays any surplus to whoever calls `skim`, and needs `sync` after a balance drops. Both are documented Uniswap V2 behavior.
- A plain Curve pool (asset type 0) books the amount named in the transfer. Curve's StableSwap-NG documentation lists fee-on-transfer tokens under asset type 2 (rebasing), which Curve's published Soroban test build does not deploy. Curve has not published its Soroban source, so these rows come from the published test wasm, not from Curve's mainnet pool code.
- A token whose `balance` over-reports breaks SEP-41, and any pool that reads balances books the lie.

Add `--verbose` to any command to print every row as well.

## How long it takes

On an Apple M-series laptop, `cargo test --workspace` takes about two minutes after the first build. One matrix run takes 3 to 4 seconds; most of that is loading wasm into a fresh environment for each sequence.

## Testnet

`scripts/live-demo.sh` breaks our own naive-pool on testnet. Contract IDs are in [`deployments/testnet.json`](../deployments/testnet.json). One run, on 2026-12-16 (UTC):

```
before  books(B)=100000000000  held(B)=100000000000  held-books=0
swap tx  https://stellar.expert/explorer/testnet/tx/9847b9df78bcca4881975624e0dcab28fd1dfbc7833ff512a136496354972ffb
after   books(B)=99503972697  held(B)=100003972697  held-books=500000000
```

The pool's books miss the 50 tokens paid in, so they sit 50 tokens below its balance.

`scripts/live-demo.sh oversized-max` breaks a second pool of ours, which pairs a plain token with the `transfer_returns_quietly` token. One run, on 2026-12-23:

```
before  caller holds: paid-with token=0  bought token=1984035134
swap tx  https://stellar.expert/explorer/testnet/tx/05f4bbc44d72edb849488d9cf330bb7a41f70df25e2f873146ad155e7d539e0c
after   caller holds: paid-with token=0  bought token=2484035134
```

The caller got 50 tokens and paid nothing.
