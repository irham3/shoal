# shoal

[![ci](https://github.com/irham3/shoal/actions/workflows/ci.yml/badge.svg)](https://github.com/irham3/shoal/actions/workflows/ci.yml)
[![release](https://img.shields.io/github/v/release/irham3/shoal)](https://github.com/irham3/shoal/releases)
[![license](https://img.shields.io/badge/license-Apache--2.0-0B3C49)](LICENSE)

Throw misbehaving tokens at your Soroban pool and see which invariant breaks, before an attacker does.

**[Website](https://shoal-soroban.vercel.app/)** | **[Docs](https://shoal-soroban.vercel.app/docs)** | **[Swap that breaks a pool on testnet](https://stellar.expert/explorer/testnet/tx/9847b9df78bcca4881975624e0dcab28fd1dfbc7833ff512a136496354972ffb)** | **[Results](docs/results.md)**

**What it has found.** The bug behind the Comet loss of 717,518 USDC, in the pool code from before the exploit. The bug behind the Aquarius drain of December, in Aquarius's own code from before the fix. And an overflow that stops every swap in the liquidity pool from Stellar's `soroban-examples`. [Each result has its command](docs/results.md).

**What it does.** shoal loads your compiled pool, pairs it with 11 kinds of misbehaving SEP-41 token, and checks four invariants after every action. Each bug comes back once, with a command that replays it.

**Who it is for.** Teams that run an AMM pool on Stellar and want this check on every pull request. Mainnet has [1,049 pool contracts and 5,019 custom token contracts](docs/market.md), counted from public data on 2026-12-23. Auditors can use it as a repeatable first pass on a pool's token handling.

[![The 332 checks on the Comet build that was exploited: nine fail, all of them in the same-token swap column](assets/readme/checks.jpg)](https://shoal-soroban.vercel.app/#checks)

*The [website](https://shoal-soroban.vercel.app/) draws every check as a fish. This is the Comet build that was exploited: the nine red ones are one bug.*

## For judges

| Question | Check it yourself |
|---|---|
| Does it run? | `shoal demo` ([install](#how-to-run)) takes seconds, offline. It finds the August Comet bug in the exploited wasm and passes the fixed wasm. Then it finds the December bug in Aquarius's own pool code from before the fix. To see a run without installing anything, open the latest [`action` workflow run](https://github.com/irham3/shoal/actions/workflows/action.yml): its summary is a shoal report. |
| Is it on Stellar? | Two testnet transactions break pools we deployed: [a same-token swap](https://stellar.expert/explorer/testnet/tx/9847b9df78bcca4881975624e0dcab28fd1dfbc7833ff512a136496354972ffb) and [50 tokens bought for nothing](https://stellar.expert/explorer/testnet/tx/05f4bbc44d72edb849488d9cf330bb7a41f70df25e2f873146ad155e7d539e0c). |
| What is new? | A shared set of misbehaving SEP-41 tokens for Soroban, and a harness that runs them against the compiled pool. It finds the bugs behind both 2026 exploits in the pools' own code, and [an overflow in Stellar's example pool](docs/results.md) that stops every swap. [How it differs](docs/comparison.md) from Scout, Sunbeam and `cargo fuzz`. |
| Who would use it? | [Counts from mainnet](docs/market.md), with the script, and the moments a pool team would run it. |
| What is mocked or missing? | [Real and simulated](#what-is-real-and-what-is-simulated), and [Limits](#limits). |

## How to run

On Linux or macOS, install the prebuilt binary and start the demo. You need no Rust, no clone, no keys and no environment variables:

```bash
curl -fsSL https://github.com/irham3/shoal/releases/latest/download/install.sh | sh
~/.local/bin/shoal demo
```

The [installer](scripts/install.sh) needs no root. It checks the download against the release's `SHA256SUMS` and links the binary into `~/.local/bin`. On Windows, download the `x86_64-pc-windows-msvc` zip from the [releases page](https://github.com/irham3/shoal/releases/latest), extract it and run `.\shoal.exe demo` in that folder.

To build from source instead, you need git and Rust ([rustup](https://rustup.rs)). The first build takes a few minutes:

```bash
git clone https://github.com/irham3/shoal && cd shoal
cargo run -p shoal-cli -- demo
```

The demo takes seconds and runs offline. It tests the Comet pool code that was exploited in August 2026, then the fixed code, then the Aquarius pool code from before the December fix. Paths and the last block are shortened here:

```
Comet ef4cbfad, the build exploited on 2026-08-25

FAIL         same_token_swap I1 (same-token swap), 9 token classes
             classes: rebase_up, rebase_down, balance_liar, freezable, seizable, decimals_0, decimals_18, sac_revoke, sac_clawback
             step 1: swap 100 Subject->Subject: held minus recorded went from [0, 0] to [1000000000, 0]
             repro: shoal run --sequence same_token_swap --target .../targets/comet-ef4cbfad.wasm --adapter balancer-v1 --class rebase_up
332 checks: 311 PASS, 9 FAIL rows in 1 root cause, 12 KNOWN-DESIGN rows in 5 root causes, 0 NOTE

Comet d2fa3a4b, the fix

332 checks: 322 PASS, 0 FAIL, 10 KNOWN-DESIGN rows in 5 root causes, 0 NOTE

Aquarius pool v1.5.0, from before the fix of 2026-12-06

FAIL         exact_output_swap I1, I2, I3 (exact-output swap), 1 token class
             classes: transfer_returns_quietly
             ...
             I3: trader ended up 496906701 base units of token 0 ahead (balance change [-9131231, 506037932])
             repro: shoal run --sequence exact_output_swap --target .../targets/aquarius-pool-03a865a.wasm --adapter aquarius --class transfer_returns_quietly
4 checks: 1 PASS, 3 FAIL rows in 1 root cause, 0 KNOWN-DESIGN, 0 NOTE

shoal reports both bugs in the code from before each fix, and none in the Comet fix.
```

### Test your own pool

From a clone, type `cargo run -p shoal-cli --` in place of `shoal`.

```bash
shoal matrix --adapter balancer-v1 --target path/to/your_pool.wasm --md report.md --json report.json
```

`--target` takes any compiled pool wasm, including one built with an old soroban-sdk, so you never need the pool's original toolchain. `--adapter` names the pool's interface: `balancer-v1` (Comet), `univ2-pair` (Soroswap pair), `curve-stableswap` (Curve), `aquarius` (the Aquarius constant-product pool, version 1.5.0), `stellar-example` (the liquidity pool in Stellar's `soroban-examples`) or `naive-pool` (our broken fixture). A pool with another interface needs a new adapter, which is one file; `crates/harness/src/univ2.rs` is the shortest one for a real pool.

The exit code is 0 with no FAIL, 1 with at least one, and 2 for a usage error or a run that checked nothing.

### Other commands

```bash
# random sequences from a seed, which replay exactly
shoal fuzz --target path/to/your_pool.wasm --adapter balancer-v1 --seed 1 --steps 40 --runs 10

# test a pool that is already deployed: fetch its wasm, then run it
shoal fetch CCP5NJYVXN7JVKCTXZ6DDVJAHWDRP3LZYPCQ56TNDMVF6TCXJNI3IYKH
shoal matrix --adapter naive-pool --target targets/fetched/CCP5NJYVXN7JVKCTXZ6DDVJAHWDRP3LZYPCQ56TNDMVF6TCXJNI3IYKH.wasm
```

`fetch` reads the contract and its code over RPC and checks the code against its on-chain hash. It never signs or sends a transaction. Testnet uses the public SDF RPC; mainnet needs `--rpc-url`. Use it only on contracts you own or are authorized to test, and report what you find to the pool's team privately.

From a clone, `cargo test --workspace` runs the test suite.

## On testnet

Everything here was deployed by this project, and [`deployments/testnet.json`](deployments/testnet.json) lists it all.

| What | On stellar.expert |
|---|---|
| Our naive pool, broken on purpose | [`CCP5NJYV…NI3IYKH`](https://stellar.expert/explorer/testnet/contract/CCP5NJYVXN7JVKCTXZ6DDVJAHWDRP3LZYPCQ56TNDMVF6TCXJNI3IYKH) |
| The same-token swap that breaks its books | [`9847b9df…2ffb`](https://stellar.expert/explorer/testnet/tx/9847b9df78bcca4881975624e0dcab28fd1dfbc7833ff512a136496354972ffb) |
| A second naive pool, paired with the `transfer_returns_quietly` token | [`CAPFY4E7…6BWOIKA`](https://stellar.expert/explorer/testnet/contract/CAPFY4E7T25HOD7KN6DDYHS4JEQACML2KHSCTCC5MPSURXZUE6BWOIKA) |
| The oversized maximum that buys 50 tokens for nothing | [`05f4bbc4…9e0c`](https://stellar.expert/explorer/testnet/tx/05f4bbc44d72edb849488d9cf330bb7a41f70df25e2f873146ad155e7d539e0c) |
| Nine misbehaving tokens, one per class | listed below |

`scripts/live-demo.sh` makes that swap again and prints the books before and after. It needs the stellar CLI, and creates and funds a throwaway testnet identity. The run behind the transaction above:

```
before  books(B)=100000000000  held(B)=100000000000  held-books=0
after   books(B)=99503972697  held(B)=100003972697  held-books=500000000
```

The swap paid in 50 tokens and paid out 49.6, so the balance rose by 0.4. The books fell by 49.6, because the second write wiped out the 50 that had just arrived. That is the 50-token gap.

`scripts/live-demo.sh oversized-max` sends the other one: an exact-output swap with a maximum of 2^128 - 1. The pool turns it into a negative transfer, and the token reports success without moving anything:

```
before  caller holds: paid-with token=0  bought token=1984035134
after   caller holds: paid-with token=0  bought token=2484035134
```

Anyone can mint the misbehaving tokens to try them against a testnet pool of their own:

```bash
shoal zoo mint --class fee_on_transfer --to <your G... or C... address> --amount 1000 --source <your stellar identity>
```

<details>
<summary>All eleven contract IDs</summary>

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
| second naive pool | [`CAPFY4E7T25HOD7KN6DDYHS4JEQACML2KHSCTCC5MPSURXZUE6BWOIKA`](https://stellar.expert/explorer/testnet/contract/CAPFY4E7T25HOD7KN6DDYHS4JEQACML2KHSCTCC5MPSURXZUE6BWOIKA) |

</details>

To redeploy everything under your own identity, run `SOURCE=<name> scripts/deploy-testnet.sh` with the stellar CLI and a funded testnet identity.

## The problem

Two Stellar AMM exploits in four months happened where a token meets a pool.

- **Comet, 2026-08-25, 717,518.92 USDC.** The Comet BLND-USDC pool accepted a swap with the same token as input and output. The second write to its books overwrote the first, so the books recorded the tokens paid out and lost the tokens paid in. [Incident record with the transactions](https://smartcontractshacking.com/hacks/cometdex-hack-2026), [Comet's fix](https://github.com/CometDEX/comet-contracts-v1/pull/12), [Lumen Loop summary](https://lumenloop.com/knowledge/token-swap-bug-let-attacker-drain-usdc-comet-blnd-usdc-pool-AaIuJWZIf125HxuiaoMoGg).
- **Six Aquarius pools holding Ultra Stellar yield tokens, 2026-12-06, about $119,600.** Two bugs combined. The pool did not validate its swap input, so an oversized maximum in an exact-output swap was converted into a negative amount. Ultra's yield token contracts then treated the negative transfer as a no-op that reported success, where the SAC rejects it. Ultra Stellar absorbed the whole loss through its own LP accounts, and no user funds were lost. [Lumen Loop post-mortem summary](https://lumenloop.com/news/ultra-token-aquarius-post-mortem-december-6-incident), [DefiLlama entry](https://defillama.com/protocol/aquarius-stellar).

Pool teams have audits, static scanners and monitoring. What they lack is a shared set of hostile tokens and a harness that checks the pool's books after every step. [`docs/comparison.md`](docs/comparison.md) explains how shoal sits next to Scout, Certora Sunbeam and soroban-sdk fuzzing.

## Results

| Target | FAIL root causes (rows) | KNOWN-DESIGN root causes (rows) | PASS |
|---|---|---|---|
| Comet `ef4cbfad`, exploited | **1** (9): I1 on `same_token_swap`, 9 token classes | 5 (12) | 311 |
| Comet `d2fa3a4b`, fixed | 0 | 5 (10) | 322 |
| Soroswap pair `2adfed2` | 0 | 5 (15) | 273 |
| Curve StableSwap, published test build v0.1.0, 2 coins | 0 | 3 (5) | 283 |
| Curve StableSwap, published test build v0.1.0, 3 coins (`3x33`) | 0 | 3 (5) | 283 |
| Aquarius constant-product pool v1.5.0, before the December fix | **1** (3): I1, I2 and I3 on `exact_output_swap` | 5 (10) | 319 |
| Stellar's example liquidity pool | **7** (7): one overflow, I4 with an 18-decimal token | 4 (15) | 307 |
| `fixtures/naive-pool`, broken on purpose | **6** (24) | 0 | 308 |

Each row comes from one command. A pool with an exact-output swap gets 332 checks, one without gets 288. [`docs/results.md`](docs/results.md) lists the commands and the fuzz results, and [`docs/reports/`](docs/reports/) has the full report for each target.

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

For each token, the harness sets up a fresh pool that pairs it with a plain SAC token, runs a sequence of actions, and reads the books right after each one. A pool that resyncs its books at the end of a call can hide a broken step, so nothing may resync them before the check. [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) walks through one check and shows how to write an adapter.

### What is real and what is simulated

| Real | Simulated |
|---|---|
| The pool code: the compiled Comet, Soroswap and Stellar example wasm from their public repositories, and the builds Curve and Aquarius published, at pinned commits | The network: everything runs on the soroban-sdk test host, not a validator |
| Two Stellar Asset Contracts, with authorization revoke and clawback | The zoo tokens: our own SEP-41 contract, which misbehaves on purpose |
| The testnet demo: two of our naive pools, each really broken by one transaction on testnet | Prices: I3 values a trader's holdings at the pool's own spot price before the sequence |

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

`matrix` runs a fixed set of sequences per token: a swap round trip, same-token swaps, zero and negative amounts, a deposit and full withdrawal, a direct donation followed by a resync, a swap of more than the trader holds, exact-output swaps with an oversized and a normal maximum, an upward rebase followed by `skim`, a balance drop (rebase down, seizure or clawback), and a trader blocked by the issuer. A sequence is skipped when the token has no such issuer power or the pool has no such swap. `fuzz` plays random sequences from a seed and prints the seed, so any failure replays exactly.

### Results labels

Each check ends as PASS, FAIL, NOTE or KNOWN-DESIGN. KNOWN-DESIGN means the invariant broke for a reason that is documented or inherent to the pool design. Each entry cites its source in `crates/harness/known_design/<adapter>.toml`. One example: the Soroswap pair pays any surplus to whoever calls `skim`, as the Uniswap V2 whitepaper describes.

## In CI

shoal ships as a GitHub Action. The job fails on any FAIL, and the report lands in the job summary:

```yaml
- uses: irham3/shoal@main   # pin a commit SHA in real use
  with:
    adapter: balancer-v1
    target: target/wasm32v1-none/release/my_pool.wasm
```

Inputs, outputs and security notes are in [`docs/github-action.md`](docs/github-action.md).

## Limits

- **Aquarius: an old version, not today's pools.** The target is the constant-product pool Aquarius published for its May 2025 audit contest (version 1.5.0). It has the bug drained on 2026-12-06, which Aquarius fixed the same day. Later versions take other setup arguments, so the adapter does not load them yet, and stable and concentrated pools have no adapter. Ultra's yield token is not tested either: `transfer_returns_quietly` stands in for it.
- **Fuzzing sends exact-input swaps only.** Exact-output swaps run in the fixed sequences, so published seeds still replay the same way.
- **Authorization is not tested.** The harness approves every `require_auth` call, so a pool that forgets one still passes. Use a static scanner or a review for that.
- **The fuzzing is simple.** It is a seeded random walk over a fixed set of actions with a small xorshift generator. No coverage guidance and no shrinking.
- **Curve: no public source, tested from published wasm.** Curve has not published its Soroban source. shoal tests Curve's published test build (v0.1.0, from the `curvefi/curve-frontend` fixtures at `5e9a846`), deployed through Curve's own factory. The first mainnet pool runs a different build: its hash differs and its source is not public either. Tokens are declared as plain (asset type 0), since the test build does not deploy rebasing (type 2) pools.
- **Three layouts.** `--layout` picks 50/50 (the default), 80/20 or three tokens at equal weight (`3x33`). Only Comet takes uneven weights, and only Comet and Curve take a third token; Soroswap pairs, the Aquarius pool, Stellar's example pool and the naive pool are two-token 50/50 by design. Comet gives the same result in every layout: ef4cbfad has 9 FAIL rows in 1 root cause, d2fa3a4b has none.
- **Adapters are needed where interfaces differ.** Six ship. A pool with another interface needs a new adapter file.
- **KNOWN-DESIGN is a judgment.** Each entry cites its source, but deciding that a broken invariant is acceptable for a pool is a call for the pool's team to make.
- **Third-party wasm only.** `targets/` holds compiled wasm with each project's license and a `SOURCE.md` naming the repository, commit and build command. No third-party source is in this repository. `scripts/build-targets.sh` rebuilds them with Rust 1.76.0.

## Responsible use

Run shoal locally, or on testnet against contracts you deployed. Do not point it, or the testnet tokens, at pools you do not own. The zoo tokens and the naive pool are broken on purpose; never deploy them to mainnet.

## Layout

```
crates/zoo/            the token zoo (SEP-41, one class per deployment)
crates/harness/        adapters, invariants, scenario runner, fuzz, reports
crates/cli/            the shoal command
fixtures/naive-pool/   our own pool with two swap bugs, for the testnet demo
targets/               third-party wasm with LICENSE and SOURCE.md
scripts/               build-targets.sh, deploy-testnet.sh, live-demo.sh, mainnet-survey.py
docs/                  results, reports, market counts, hardening guide, architecture
assets/                logo, icons and the README image
site/                  the website and its docs page, built from this README and the reports
action.yml             the GitHub Action
```

More reading:

- [`docs/hardening.md`](docs/hardening.md): for each token class, the check a pool should add.
- [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`SECURITY.md`](SECURITY.md).

## License

Apache-2.0. Files under `targets/` keep their own licenses (AGPL-3.0 for Comet, Apache-2.0 for Soroswap, Aquarius and Stellar's example pool, MIT for Curve).

This is independent software, not affiliated with, sponsored or endorsed by the Stellar Development Foundation. Stellar is a trademark of the Stellar Development Foundation.
