# Who needs this, counted

shoal is for teams that run an AMM pool on Stellar. This page counts them from public data, so you can check the numbers yourself.

`scripts/mainnet-survey.py` reads the interface files in [stellar-experimental/contract-wasms](https://github.com/stellar-experimental/contract-wasms), a daily public copy of the contracts seen on Stellar mainnet. It runs no contract and sends nothing to the network. On the copy of 2026-12-23 (commit `24ab3d7`):

| On Stellar mainnet | Distinct codes | Contracts |
|---|---|---|
| AMM pools: a swap, a liquidity call and readable reserves | 143 | 1,049 |
| of those, with an exact-output swap | 49 | 652 |
| SEP-41 token contracts that are not the built-in Stellar Asset Contract | 394 | 5,019 |

What the numbers say:

- **Pools change after launch.** 486 of the 1,049 pool contracts have run more than one code. Each new version is a chance to break the books, and a reason to run the check on every pull request.
- **Exact-output swaps are common.** That is the call the Aquarius attacker used on 2026-12-06. shoal tests it in the `exact_output_swap` sequence.
- **Pools meet tokens they did not write.** Each of the 394 token codes has its own `transfer`. Some of them are LP share tokens, so not every one ends up in a pool.

Adapters that ship today cover the interface of 272 of those pools: 257 with the Soroswap pair interface, 9 with the Comet one and 6 with Curve's. The other 777 need a new adapter first, which is the main thing to build next. The `aquarius` adapter is not in this count: it loads version 1.5.0, and no pool on mainnet runs a version with the same setup arguments today. About 340 of the 777 are later versions of that same constant-product pool, so a second setup path there would cover the most pools.

These are interface counts. They say nothing about whether a pool is safe, and shoal was not run on any of these contracts. A contract that was upgraded appears under each code it has used, and is counted once per row.

## When a team would run it

| Moment | Command | What it saves |
|---|---|---|
| Every pull request that touches the pool | the [GitHub Action](github-action.md) | a swap bug merged between two audits |
| Before listing a token the team did not write | `shoal matrix`, then read the rows for that kind of token | finding out from an LP that the pool cannot hold it |
| Before an audit | `shoal matrix --md report.md` | paid audit time spent on known token problems |
| After an upgrade | `shoal fetch`, then `shoal matrix` | guessing whether the code on chain is the code that was tested |

The Stellar Development Foundation's [DeFi security standards](https://stellar.org/blog/ecosystem/stellar-defi-security-standards-and-best-practices) (2026-07-20) call an audit "a point-in-time snapshot". shoal is the check that keeps running after it.

No outside team has told us they use shoal yet. If you run a pool and want an adapter for it, [open an issue](https://github.com/irham3/shoal/issues).

## Reproduce the count

```bash
git clone --depth 1 --filter=blob:none --sparse https://github.com/stellar-experimental/contract-wasms
git -C contract-wasms sparse-checkout set specs instances
scripts/mainnet-survey.py contract-wasms
```

The copy is updated daily, so later runs give slightly different numbers.
