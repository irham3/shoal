# Hardening a pool against each token class

For each class in the zoo: what goes wrong in a pool that does not expect it, and the check that stops it. The snippets use names from `fixtures/naive-pool/src/lib.rs`, our deliberately broken pool, so you can apply a fix there and watch the matching FAIL rows disappear:

```
cargo run -p shoal-cli -- matrix --adapter naive-pool
```

## Any token: same-token swaps

The naive pool reads both reserves first and writes them last. With `token_in == token_out`, the second write overwrites the first and the books lose `amount_in`. This is the Comet bug of 2026-08-25, and Comet fixed it the same way, in commit `d2fa3a4b`.

```rust
if token_in == token_out {
    panic_with_error!(&env, PoolError::SameToken);
}
```

## Any token: amounts that are zero or negative

In the Aquarius drain of 2026-12-06, the pool did not validate its swap input, so an oversized maximum in an exact-output swap became a negative amount. Ultra's yield tokens then treated the negative transfer as a no-op that reported success (the SAC rejects it). Ultra Stellar absorbed the loss of about $119,600, and no user funds were lost. Sources: [Lumen Loop post-mortem summary](https://lumenloop.com/news/ultra-token-aquarius-post-mortem-december-6-incident), [DefiLlama](https://defillama.com/protocol/aquarius-stellar). Validate every amount in the pool and never count on the token to do it. The naive pool checks `amount_in`, and no target in this repository has a FAIL on the `zero_and_negative` sequence:

```rust
if amount_in <= 0 {
    panic_with_error!(&env, PoolError::NonPositiveAmount);
}
```

It does not check the maximum in `swap_exact_out`, which is unsigned. A maximum above the largest i128 turns negative in the cast, and so does the refund. The `exact_output_swap` sequence finds it. Convert with a check instead of `as`:

```rust
let max_in = i128::try_from(max_in)
    .unwrap_or_else(|_| panic_with_error!(&env, PoolError::NonPositiveAmount));
```

Better still, take only what the swap costs, so there is no refund to get wrong.

## `fee_on_transfer`

The token delivers less than the amount named. A pool with internal books that records `amount_in` overstates its reserves and prices later swaps on tokens it does not have. Book what arrived:

```rust
let client = token::TokenClient::new(&env, &token_in);
let here = env.current_contract_address();
let before = client.balance(&here);
client.transfer(&user, &here, &amount_in);
let received = client.balance(&here) - before;
// price the swap and update the books on `received`, not `amount_in`
```

Or refuse such tokens when a pool is created, and say so in the docs.

## `transfer_returns_quietly`

The token returns without an error when it cannot move the full amount, or when the amount is negative. Measuring the received amount, as above, covers this too: a short transfer shows up as a small `received`. Reject the swap if `received` is below what you priced.

## `rebase_up` and `rebase_down`

The token changes the pool's balance without a transfer.

- Internal books: the books go stale. Offer a permissionless resync (Comet's `gulp`, the naive pool's `sync`) and decide who gets an upward rebase. If anyone can call a resync after a rebase, the next trader gets the surplus at the stale price.
- Balance-based books: a balance above the reserves can be taken by anyone through `skim`. If LPs should keep yield from a rebasing token, sync the reserves inside every action before pricing, or do not list such tokens.

## `balance_liar`

`balance` reports more than the holder can move. A balance-based pool books the lie: LP shares are minted on tokens that do not exist, and buying the token fails the K check because the balance falls by more than was paid out. No pool-side check can tell a lying token from a real one. Keep an allowlist of token contracts, or use internal books and measure received amounts with a transfer you control.

## `freezable` and `sac_revoke`

The issuer can stop an address from sending or receiving. A pool must not depend on paying a frozen address in the middle of an action that others need. Pay users out in their own call (pull, not push), so one frozen account cannot block withdrawals for everyone. Freezing the pool itself stops every pool that holds the token. That is the issuer's power, and LPs should know it before they deposit.

## `seizable` and `sac_clawback`

The issuer can take tokens from the pool. Internal books then overstate the reserves until a resync. Treat a clawback-enabled asset as a trust assumption about its issuer, show it to LPs, and keep the resync permissionless.

## `decimals_0` and `decimals_18`

Neither Comet nor the Soroswap pair reads `decimals`, and both pass with these tokens. The risk is in your own math: with 18 decimals, `amount * 997 * reserve` overflows i128 at amounts that are ordinary for such a token. In the naive pool, a same-token swap of 100 such tokens already overflows. Use checked math, and widen to 256 bits where products of reserves appear.

## Re-entrancy

Soroban does not let a contract be re-entered while it is on the call stack. A token that calls back into the pool during `transfer` makes the whole transaction fail with `Error(Context, InvalidAction)`. The test `crates/harness/tests/reentry.rs` shows this. The class does not apply to Soroban pools, so the zoo has no re-entrant token.
