# Results

Every row below comes from one command run in a fresh clone. The full reports, with a replay command for every row that is not PASS, are in [`docs/reports/`](reports/).

A matrix run plays 9 fixed sequences against a pool seeded with each of 11 token behaviors (the nine zoo classes plus a real SAC with authorization revoke and one with clawback) and checks 4 invariants per sequence. Sequences that need an issuer power the token lacks are skipped, which leaves 72 sequences and 288 checks per target.

| Target | Command | Exit | Result |
|---|---|---|---|
| Comet `ef4cbfad` (exploited 2026-08-25) | `cargo run -p shoal-cli -- matrix --target targets/comet-ef4cbfad.wasm --adapter balancer-v1` | 1 | 269 PASS, **9 FAIL**, 10 KNOWN-DESIGN. Every FAIL is I1 on `same_token_swap`: the books drop by the amount paid in. This is the bug class of the August exploit. |
| Comet `d2fa3a4b` (the fix) | `cargo run -p shoal-cli -- matrix --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1` | 0 | 280 PASS, 0 FAIL, 8 KNOWN-DESIGN. The same-token swap is rejected. |
| Soroswap pair `2adfed2` | `cargo run -p shoal-cli -- matrix --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair` | 0 | 273 PASS, 0 FAIL, 15 KNOWN-DESIGN, among them `skim` paying a rebase to any caller and swaps blocked until `sync`. |
| `fixtures/naive-pool` (ours, broken on purpose) | `cargo run -p shoal-cli -- matrix --adapter naive-pool` | 1 | 269 PASS, 19 FAIL. Same-token swaps break I1 for every token. Fee-on-transfer also breaks I1 and I2, and quiet transfers break I1, I2 and I3. |

Seeded fuzz, 10 seeds of 40 random steps per token behavior:

| Target | Command | Exit | Result |
|---|---|---|---|
| Comet `d2fa3a4b` | `cargo run -p shoal-cli -- fuzz --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1 --seed 1 --steps 40 --runs 10` | 0 | 418 PASS, 0 FAIL, 22 KNOWN-DESIGN |
| Comet `ef4cbfad` | `cargo run -p shoal-cli -- fuzz --target targets/comet-ef4cbfad.wasm --adapter balancer-v1 --seed 1 --steps 40 --runs 10` | 1 | 318 PASS, 90 FAIL, 32 KNOWN-DESIGN. Random sequences reach a same-token swap on their own. |

## What KNOWN-DESIGN means here

A KNOWN-DESIGN row is an invariant that did break, for a reason that is documented or inherent to the pool's design. Each one is listed with its reason and a source in `crates/harness/known_design/<adapter>.toml`:

- Comet books the amount named in `transfer_from`, so a fee-on-transfer token breaks its books. Balancer v1, which Comet ports, was drained this way through the STA token in June 2020.
- A token whose `transfer_from` returns quietly when the sender is short breaks SEP-41, and Comet relies on SEP-41 there.
- The Soroswap pair pays any surplus to whoever calls `skim`, and needs `sync` after a balance drops. Both are documented Uniswap V2 behavior.
- A token whose `balance` over-reports breaks SEP-41, and any pool that reads balances books the lie.

## How long it takes

On an Apple M-series laptop, `cargo test --workspace` takes about 40 seconds after the first build. One matrix run takes 3 to 4 seconds; most of that is loading wasm into a fresh environment for each sequence.

## Testnet

`scripts/live-demo.sh` breaks our own naive-pool on testnet. Contract IDs are in [`deployments/testnet.json`](../deployments/testnet.json). One run, on 2026-12-16 (UTC):

```
before  books(B)=100000000000  held(B)=100000000000  held-books=0
swap tx  https://stellar.expert/explorer/testnet/tx/9847b9df78bcca4881975624e0dcab28fd1dfbc7833ff512a136496354972ffb
after   books(B)=99503972697  held(B)=100003972697  held-books=500000000
```

The pool's books fell by the 50 tokens paid in while it still holds them.
