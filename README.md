<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/banner-dark.svg">
  <img alt="shoal: misbehaving tokens versus your Soroban pool" src="assets/brand/banner.svg" width="100%">
</picture>

# shoal

[![ci](https://github.com/irham3/shoal/actions/workflows/ci.yml/badge.svg)](https://github.com/irham3/shoal/actions/workflows/ci.yml)
[![release](https://img.shields.io/github/v/release/irham3/shoal)](https://github.com/irham3/shoal/releases)
[![license](https://img.shields.io/badge/license-Apache--2.0-0B3C49)](LICENSE)

Throw misbehaving tokens at your Soroban pool and see which invariant breaks, before an attacker does.

See the checks run on [the website](https://shoal-soroban.vercel.app/), or read [the docs](https://shoal-soroban.vercel.app/docs).

shoal is a kit for AMM developers on Stellar: a zoo of SEP-41 tokens that misbehave on purpose, and a harness that runs your compiled pool against each of them and checks four invariants after every action. It runs locally in seconds and needs no deployment. The same tokens are on testnet for anyone who wants to try them against a live pool of their own.

## The problem

Two Stellar AMM exploits in four months happened where a token meets a pool.

- **Comet, 2026-08-25, 717,518.92 USDC.** The Comet BLND-USDC pool accepted a swap with the same token as input and output. The second write to its books overwrote the first, so the books fell by the amount paid in while the tokens stayed in the pool. [Olympix write-up](https://olympix.security/exploits/cometdexs-718k-loss-and-how-olympix-would-have-prevented-it), [Lumen Loop summary](https://lumenloop.com/knowledge/token-swap-bug-let-attacker-drain-usdc-comet-blnd-usdc-pool-AaIuJWZIf125HxuiaoMoGg).
- **Six Aquarius pools holding Ultra Stellar yield tokens, 2026-12-06, about $119,600.** Two bugs combined. The pool did not validate its swap input, so an oversized maximum in an exact-output swap was converted into a negative amount. Ultra's yield token contracts then treated the negative transfer as a no-op that reported success, where the SAC rejects it. Ultra Stellar absorbed the whole loss through its own LP accounts, and no user funds were lost. [Lumen Loop post-mortem summary](https://lumenloop.com/news/ultra-token-aquarius-post-mortem-december-6-incident), [DefiLlama entry](https://defillama.com/protocol/aquarius-stellar).

Pool teams have audits, static scanners and monitoring. What they lack is a shared set of hostile tokens and a harness that checks the pool's books after every step. Run against the Comet code from before the exploit, shoal reports the same-token bug as an I1 failure. Run against the fixed commit, it passes:

| Comet build | FAIL root causes | Exit |
|---|---|---|
| `ef4cbfad`, the code that was exploited | **1**: I1 on `same_token_swap`, with 9 token classes | 1 |
| `d2fa3a4b`, the fix | 0 | 0 |

## Quick start

You need Rust (rustup) and git. The first build takes a few minutes; after that each command below takes seconds.

```bash
git clone https://github.com/irham3/shoal && cd shoal
cargo run -p shoal-cli -- matrix --target targets/comet-ef4cbfad.wasm --adapter balancer-v1
cargo run -p shoal-cli -- matrix --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1
```

The first command exits 1. It groups what broke by root cause, with one command that replays each:

```
FAIL         same_token_swap I1 (same-token swap), 9 token classes
             classes: rebase_up, rebase_down, balance_liar, freezable, seizable, decimals_0, decimals_18, sac_revoke, sac_clawback
             step 1: swap 100 Subject->Subject: held minus recorded went from [0, 0] to [1000000000, 0]
             repro: cargo run -p shoal-cli -- run --sequence same_token_swap --target targets/comet-ef4cbfad.wasm --adapter balancer-v1 --class rebase_up
...
288 checks: 269 PASS, 9 FAIL rows in 1 root cause, 10 KNOWN-DESIGN rows in 5 root causes, 0 NOTE
```

The second exits 0 with no FAIL rows. Add `--verbose` to list every row. More:

```bash
cargo run -p shoal-cli -- matrix --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair
cargo run -p shoal-cli -- fuzz --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1 --seed 1 --steps 40 --runs 10
cargo run -p shoal-cli -- matrix --adapter balancer-v1 --target path/to/your_pool.wasm --md report.md --json report.json
cargo test --workspace
```

`--target` takes any compiled pool wasm, including one built with an old soroban-sdk. The harness loads it at runtime on a soroban-sdk 30 host, so you never need the pool's original toolchain. Your pool needs an adapter only if its interface differs from the four that ship: `balancer-v1` (Comet), `univ2-pair` (Soroswap pair), `curve-stableswap` (Curve) and `naive-pool` (our broken fixture). An adapter is one file; `crates/harness/src/univ2.rs` is the shortest one for a real pool.

To test a pool that is already deployed, fetch its wasm first. `shoal fetch` reads the contract instance and its code entry over RPC, checks the sha256 of the code against the hash the instance points to, and saves it to `targets/fetched/` (gitignored):

```bash
cargo run -p shoal-cli -- fetch CCP5NJYVXN7JVKCTXZ6DDVJAHWDRP3LZYPCQ56TNDMVF6TCXJNI3IYKH
cargo run -p shoal-cli -- matrix --adapter naive-pool --target targets/fetched/CCP5NJYVXN7JVKCTXZ6DDVJAHWDRP3LZYPCQ56TNDMVF6TCXJNI3IYKH.wasm
```

It only reads ledger entries and never signs or sends a transaction. Testnet uses the public SDF RPC; mainnet needs `--rpc-url`. Use it only on contracts you own or are authorized to test, and report what you find to the pool's team privately.

## How it works

```mermaid
flowchart LR
    W["your pool .wasm<br/>(any soroban-sdk version)"] --> H
    F["shoal fetch<br/>(read-only RPC)"] -. deployed pool .-> W
    subgraph H["harness, soroban-sdk 30 test host"]
        A[adapter] --> S[sequences<br/>fixed and fuzzed]
        Z["token zoo<br/>+ SAC revoke, SAC clawback"] --> S
        S --> I[invariants I1 to I4<br/>after every action]
        I --> C[classify]
    end
    C --> R["report: text, Markdown, JSON<br/>grouped by root cause"]
    R --> X["exit 1 on any FAIL<br/>(CI, GitHub Action)"]
```

For each token, the harness sets up a fresh pool that pairs it with a plain SAC token, runs a sequence of actions, and reads the books right after each one:

```mermaid
sequenceDiagram
    participant H as harness
    participant P as pool wasm
    participant T as zoo token
    H->>P: swap(token_in, token_out, amount)
    P->>T: transfer_from(trader, pool, amount)
    T-->>P: moves less, more, or nothing
    P-->>H: amount out
    H->>P: books()
    H->>T: balance(pool)
    Note over H: I1 held minus recorded,<br/>I2 product of reserves
```

Each broken invariant is classified once:

```mermaid
flowchart TD
    B{invariant broke?} -- no --> PASS
    B -- yes --> K{matches a sourced entry<br/>in known_design/adapter.toml?}
    K -- yes --> KD[KNOWN-DESIGN]
    K -- no --> L{pool works again<br/>after a permissionless resync?}
    L -- "yes (I4 only)" --> NOTE
    L -- no --> FAIL
```

### What is real and what is simulated

| Real | Simulated |
|---|---|
| The pool code: the compiled Comet and Soroswap wasm from their public repositories, and Curve's published test build, at pinned commits | The network: everything runs on the soroban-sdk test host, not a validator |
| Two Stellar Asset Contracts, with authorization revoke and clawback | The zoo tokens: our own SEP-41 contract, which misbehaves on purpose |
| The testnet demo: our naive pool, really broken by one transaction on testnet | Prices: I3 values a trader's holdings at the pool's own spot price before the sequence |

## What it tests

### The token zoo

One SEP-41 contract, `crates/zoo`, with the misbehavior chosen at deployment. Apart from its class, each token is an ordinary SEP-41 token with allowances, burns and events.

| Class | Behavior |
|---|---|
| `fee_on_transfer` | burns 1% of every transfer, so the receiver gets less than the amount named |
| `rebase_up` | the issuer raises any holder's balance with no transfer |
| `rebase_down` | the issuer lowers any holder's balance with no transfer |
| `balance_liar` | `balance` reports 1% more than the holder can move |
| `freezable` | the issuer blocks transfers from or to an address, like a SAC authorization revoke |
| `seizable` | the issuer takes tokens from any holder, like a SAC clawback |
| `decimals_0` | reports 0 decimals |
| `decimals_18` | reports 18 decimals |
| `transfer_returns_quietly` | returns without an error when it cannot pay: more than the balance moves what exists, a negative amount moves nothing |

The harness also runs two real Stellar Asset Contract tokens whose issuer revokes authorization (`sac_revoke`) or claws back (`sac_clawback`), since issued assets on Stellar can do both.

A token that calls back into the pool during `transfer` is not in the zoo. Soroban rejects re-entry at the host level; `crates/harness/tests/reentry.rs` shows the swap failing with `Error(Context, InvalidAction)`.

### The invariants

Checked right after every pool action, before anything can resync the books:

- **I1, books.** The action keeps the books honest. With internal books (Comet), held minus recorded must not change. With balance-based reserves (Soroswap), recorded must not rise above held. Drift the token causes between actions, such as a rebase, is not blamed on the pool.
- **I2, K.** A swap does not lower the product of reserves, counted on what the pool actually received and paid. StableSwap is not a product curve, so for Curve I2 checks instead that a swap does not lower the pool's own virtual price (`get_virtual_price`).
- **I3, value.** A trader who is not an LP ends a sequence with no profit, priced at the pool's spot price before the sequence.
- **I4, liveness.** After a permissionless resync (`gulp`, `sync`), swaps, deposits and withdrawals work again. A pool that is blocked until a resync is a NOTE; one that stays blocked is a FAIL.

### Sequences

`matrix` runs a fixed set of sequences per token: a swap round trip, same-token swaps, zero and negative amounts, a deposit and full withdrawal, a direct donation followed by a resync, a swap of more than the trader holds, an upward rebase followed by `skim`, a balance drop (rebase down, seizure or clawback), and a trader blocked by the issuer. `fuzz` plays random sequences from a seed and prints the seed, so any failure replays exactly.

### Results labels

Each check ends as PASS, FAIL, NOTE or KNOWN-DESIGN. KNOWN-DESIGN means the invariant broke for a reason that is documented or inherent to the pool design. Each entry cites its source in `crates/harness/known_design/<adapter>.toml`. One example: the Soroswap pair pays any surplus to whoever calls `skim`, as the Uniswap V2 whitepaper describes.

## Results

| Target | FAIL root causes (rows) | KNOWN-DESIGN root causes (rows) | PASS |
|---|---|---|---|
| Comet `ef4cbfad`, exploited | **1** (9): I1 on `same_token_swap`, 9 token classes | 5 (10) | 269 |
| Comet `d2fa3a4b`, fixed | 0 | 5 (8) | 280 |
| Soroswap pair `2adfed2` | 0 | 5 (15) | 273 |
| Curve StableSwap, published test build v0.1.0, 2 coins | 0 | 3 (5) | 283 |
| Curve StableSwap, published test build v0.1.0, 3 coins (`3x33`) | 0 | 3 (5) | 283 |
| `fixtures/naive-pool`, broken on purpose | **9** (19) | 0 | 269 |

Each row comes from one command. [`docs/results.md`](docs/results.md) lists the commands and the fuzz results, and [`docs/reports/`](docs/reports/) has the full report for each target.

## In CI

shoal ships as a GitHub Action. The job fails on any FAIL, and the report lands in the job summary:

```yaml
- uses: irham3/shoal@main   # pin a commit SHA in real use
  with:
    adapter: balancer-v1
    target: target/wasm32v1-none/release/my_pool.wasm
```

Inputs, outputs and security notes are in [`docs/github-action.md`](docs/github-action.md).

## On testnet

Contract IDs are in [`deployments/testnet.json`](deployments/testnet.json): one zoo token per class, plus our naive pool and its two plain tokens. `mint` on a zoo token is open to anyone, so any team can get adversarial tokens on testnet for its own pool:

```bash
cargo run -p shoal-cli -- zoo mint --class fee_on_transfer --to <your G... or C... address> --amount 1000 --source <your stellar identity>
```

<details>
<summary>All ten contract IDs</summary>

| Contract | Testnet ID |
|---|---|
| zoo `fee_on_transfer` | [`CDNV4ZSYYLBISMAVG7KHR6PAMMHTAV4LH72JVXA3RKSJGGNIFBZB2P4B`](https://stellar.expert/explorer/testnet/contract/CDNV4ZSYYLBISMAVG7KHR6PAMMHTAV4LH72JVXA3RKSJGGNIFBZB2P4B) |
| zoo `rebase_up` | [`CBFNM3YZL6TS4X5FFZ5XQYS6W76FNL6I26Q4RAGK6VOL5TZXH2QEQI4O`](https://stellar.expert/explorer/testnet/contract/CBFNM3YZL6TS4X5FFZ5XQYS6W76FNL6I26Q4RAGK6VOL5TZXH2QEQI4O) |
| zoo `rebase_down` | [`CD72HM7JRAGQF2SLQCJLQKEVDRJSPTHGPJCYDOBG7R6DORTZ5CDRU2WG`](https://stellar.expert/explorer/testnet/contract/CD72HM7JRAGQF2SLQCJLQKEVDRJSPTHGPJCYDOBG7R6DORTZ5CDRU2WG) |
| zoo `balance_liar` | [`CDRRPTRGJWQGPSUG56WC6P3ARX3ODH2UZJIGJR6HCCPH3LRYPMORB77A`](https://stellar.expert/explorer/testnet/contract/CDRRPTRGJWQGPSUG56WC6P3ARX3ODH2UZJIGJR6HCCPH3LRYPMORB77A) |
| zoo `freezable` | [`CCXIOQTI4JJUC3THPDIUNKHUHIWT44XT5ETJPBFZDSEAV7KC32MD26SV`](https://stellar.expert/explorer/testnet/contract/CCXIOQTI4JJUC3THPDIUNKHUHIWT44XT5ETJPBFZDSEAV7KC32MD26SV) |
| zoo `seizable` | [`CBIAHXBV5CVXYYIZXM47NTWMGWV67ONYYZ6MTBHTIDIOBOHE2LKBGCAR`](https://stellar.expert/explorer/testnet/contract/CBIAHXBV5CVXYYIZXM47NTWMGWV67ONYYZ6MTBHTIDIOBOHE2LKBGCAR) |
| zoo `decimals_0` | [`CCNFQW5WOIIPTQKS7VHGMZ2IPMYYUHDULWMNDEJCT5OG2U44BZD6ZR5I`](https://stellar.expert/explorer/testnet/contract/CCNFQW5WOIIPTQKS7VHGMZ2IPMYYUHDULWMNDEJCT5OG2U44BZD6ZR5I) |
| zoo `decimals_18` | [`CB42H2CPKJU4SGHVS26J22USGOW5H77J735BJLKZQZ6BFX7UO6ZUV2F3`](https://stellar.expert/explorer/testnet/contract/CB42H2CPKJU4SGHVS26J22USGOW5H77J735BJLKZQZ6BFX7UO6ZUV2F3) |
| zoo `transfer_returns_quietly` | [`CDWB3SN3T6HFEY6LSWDYTB3XRTNPKL3IQYSB6PV3V2GH7IK47YEW4N6W`](https://stellar.expert/explorer/testnet/contract/CDWB3SN3T6HFEY6LSWDYTB3XRTNPKL3IQYSB6PV3V2GH7IK47YEW4N6W) |
| naive pool | [`CCP5NJYVXN7JVKCTXZ6DDVJAHWDRP3LZYPCQ56TNDMVF6TCXJNI3IYKH`](https://stellar.expert/explorer/testnet/contract/CCP5NJYVXN7JVKCTXZ6DDVJAHWDRP3LZYPCQ56TNDMVF6TCXJNI3IYKH) |

</details>

`scripts/live-demo.sh` breaks the naive pool on testnet with a same-token swap of 50 tokens and prints the books before and after. One run:

```
before  books(B)=100000000000  held(B)=100000000000  held-books=0
swap tx  https://stellar.expert/explorer/testnet/tx/9847b9df78bcca4881975624e0dcab28fd1dfbc7833ff512a136496354972ffb
after   books(B)=99503972697  held(B)=100003972697  held-books=500000000
```

Swap transaction: [`9847b9df…2ffb`](https://stellar.expert/explorer/testnet/tx/9847b9df78bcca4881975624e0dcab28fd1dfbc7833ff512a136496354972ffb). The pool still holds the 50 tokens paid in, but the gap between its books and its balance grew by exactly that amount.

To redeploy everything under your own identity: `scripts/deploy-testnet.sh` (needs the stellar CLI and a funded testnet identity, `SOURCE=<name>`).

## Limits

- **Aquarius is not tested.** Its contract source is not public, so there is no wasm to load and no adapter. The pool-side cause is what the `zero_and_negative` sequence checks: all four pools here reject zero and negative amounts. The token side is in the zoo: `transfer_returns_quietly` accepts a negative transfer and moves nothing.
- **The fuzzing is simple.** It is a seeded random walk over a fixed set of actions with a small xorshift generator. No coverage guidance and no shrinking.
- **Curve: no public source, tested from published wasm.** Curve has not published its Soroban source. shoal tests Curve's published test build (v0.1.0, from the `curvefi/curve-frontend` fixtures at `5e9a846`), deployed through Curve's own factory. The first mainnet pool runs a different build: its hash differs and its source is not public either. Tokens are declared as plain (asset type 0), since the test build does not deploy rebasing (type 2) pools.
- **Three layouts.** `--layout` picks 50/50 (the default), 80/20 or three tokens at equal weight (`3x33`). Only Comet takes uneven weights, and only Comet and Curve take a third token; Soroswap pairs and the naive pool are two-token 50/50 by design. Comet gives the same result in every layout: ef4cbfad has 9 FAIL rows in 1 root cause, d2fa3a4b has none.
- **Adapters are needed where interfaces differ.** Four ship. A pool with another interface needs a new adapter file.
- **KNOWN-DESIGN is a judgment.** Each entry cites its source, but deciding that a broken invariant is acceptable for a pool is a call for the pool's team to make.
- **Third-party wasm only.** `targets/` holds compiled wasm with each project's license and a `SOURCE.md` naming the repository, commit and build command. No third-party source is in this repository. `scripts/build-targets.sh` rebuilds them with Rust 1.76.0.

## Responsible use

Run shoal locally, or on testnet against contracts you deployed. Do not point it, or the testnet tokens, at pools you do not own. The zoo tokens and the naive pool are broken on purpose; never deploy them to mainnet.

## Layout

```
crates/zoo/            the token zoo (SEP-41, one class per deployment)
crates/harness/        adapters, invariants, scenario runner, fuzz, reports
crates/cli/            the shoal command
fixtures/naive-pool/   our own pool with the same-token bug, for the testnet demo
targets/               third-party wasm with LICENSE and SOURCE.md
scripts/               build-targets.sh, deploy-testnet.sh, live-demo.sh
docs/                  results, reports, hardening guide, architecture
assets/brand/          logo, banner and icons
site/                  the website and its docs page, built from this README and the reports
action.yml             the GitHub Action
```

More reading:

- [`docs/hardening.md`](docs/hardening.md): for each token class, the check a pool should add.
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md): how a run works and how to write an adapter.
- [`docs/comparison.md`](docs/comparison.md): how shoal sits next to Scout, Certora Sunbeam and soroban-sdk fuzzing.
- [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`SECURITY.md`](SECURITY.md).

## License

Apache-2.0. Files under `targets/` keep their own licenses (AGPL-3.0 for Comet, Apache-2.0 for Soroswap, MIT for Curve).
