# Architecture

shoal has three crates and one fixture:

| Path | Role |
|---|---|
| `crates/zoo` | `ZooToken`, one SEP-41 contract. Its constructor takes a `Class`, which fixes how it misbehaves. Built to wasm for testnet and used natively by the harness. |
| `crates/harness` | Loads a pool, seeds it with a misbehaving token, runs sequences of actions and checks invariants. Produces report rows. |
| `crates/cli` | The `shoal` binary: `demo`, `matrix`, `run`, `fuzz`, `zoo`, `fetch`. |
| `fixtures/naive-pool` | A two-token pool with two swap bugs on purpose: a same-token swap and an oversized maximum. Used for the testnet demo and as a known-bad target. |

## How a run works

1. **Load the pool.** `--target` points at a compiled pool wasm. The harness registers it on a soroban-sdk 30 test host (`env.register(wasm_bytes, ())`). Old wasm, such as Comet built with soroban-sdk 20, runs unchanged, so a team never needs its original toolchain. Pool interfaces are declared with `#[contractclient]` traits, so the wasm is chosen at run time.
2. **Pick the tokens.** For each subject (the zoo classes plus two real Stellar Asset Contracts, one with authorization revoke and one with clawback), the adapter sets up a pool with the subject and a plain SAC token, and seeds it with 10,000 of each.
3. **Run a sequence.** A sequence is a list of `Action`s: swaps (including same-token and exact-output swaps), deposits, withdrawals, donations, `skim`, resync, and issuer powers (rebase, block). `matrix` runs the fixed sequences; `fuzz` builds seeded random ones.
4. **Check after every pool action**, before anything can resync the books:
   - I1 books: the gap between what the pool holds and what it recorded.
   - I2 product of reserves.
   - I3 trader value at the starting price, at the end of the sequence.
   - I4 liveness: a fresh account can still swap, deposit and withdraw, if need be after a resync.
5. **Classify.** A broken invariant that matches an entry in `crates/harness/known_design/<adapter>.toml` is KNOWN-DESIGN (each entry cites a source). Otherwise it is FAIL, or NOTE for a pool that works again only after a resync.
6. **Report.** Rows are grouped by root cause and printed as text, or written as Markdown and JSON. When one action breaks several invariants, or lets the trader end the run ahead, those rows are one group. So are the rows of a pool that stops in the same way with the same token after different sequences. Every FAIL group carries the commands that replay it.

## One check, step by step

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

## The adapter trait

`PoolAdapter` in `crates/harness/src/adapter.rs` is the only thing a new pool needs:

- `accounting()`: whether the pool keeps internal books (Comet) or reads token balances (Soroswap). I1 and I2 are judged differently for each.
- `swap`, `deposit`, `withdraw`: the pool's own entry points, called as a user would.
- `exact_out()`: the pool's exact-output swap, if it has one.
- `books()`: the reserves the pool has recorded.
- `resync()` and `skim()`: the permissionless calls a pool offers, if any.

An adapter is one file. `univ2.rs` is the shortest example for a real pool.

## Why the checks run before any resync

A pool that syncs its books to its balances at the end of every call can hide a broken step. shoal reads the books right after the action that moved them, so a bug shows up at the step that caused it, and the report names that step.

## Testnet and RPC

`scripts/deploy-testnet.sh` deploys the zoo and the naive pool; `scripts/live-demo.sh` breaks the pool with one same-token swap, or a second pool with an oversized maximum. `shoal fetch` reads a deployed contract's code over read-only RPC and checks its hash, so a deployed pool can be tested offline. Nothing in the harness touches a network.
