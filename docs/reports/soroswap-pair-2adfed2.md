# shoal report: `targets/soroswap-pair-2adfed2.wasm` (univ2-pair)

288 checks: 273 PASS, 0 FAIL, 15 KNOWN-DESIGN rows in 5 root causes, 0 NOTE

## Root causes

| result | sequences | invariant | causes | classes | rows | detail | repro |
|---|---|---|---|---|---|---|---|
| KNOWN-DESIGN | rebase_up | I3 | end of sequence | rebase_up | 1 | skim() pays any balance above the reserves to whoever calls it, so tokens that accrue to the pair go to the first caller, not to LPs. ([source](https://app.uniswap.org/whitepaper.pdf)) |  |
| KNOWN-DESIGN | balance_drop | I4 | liveness probe | rebase_down, seizable, sac_clawback | 3 | When a balance drops below the reserves, swaps fail until someone calls sync(). Documented Uniswap V2 behavior. ([source](https://app.uniswap.org/whitepaper.pdf)) |  |
| KNOWN-DESIGN | swap_round_trip, same_token_swap, deposit_withdraw, donation | I1 | swap, same-token swap, deposit | balance_liar | 4 | The pair takes balance() as the truth. A token that over-reports balances breaks SEP-41, and every balance-based pool books what it reports. ([source](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)) |  |
| KNOWN-DESIGN | swap_round_trip, same_token_swap, zero_and_negative, deposit_withdraw, donation, overdraft_swap | I4 | liveness probe | balance_liar | 6 | Follows from the I1 entry: buying the lying token fails the K check because the pair sees its balance fall by more than it paid out. ([source](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)) |  |
| KNOWN-DESIGN | deposit_withdraw | I3 | end of sequence | balance_liar | 1 | Follows from the I1 entry: LP shares are minted on over-reported deposits. ([source](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)) |  |

<details>
<summary>Every non-PASS row</summary>

| class | sequence | invariant | result | detail | repro |
|---|---|---|---|---|---|
| rebase_up | rebase_up | I3 | KNOWN-DESIGN | skim() pays any balance above the reserves to whoever calls it, so tokens that accrue to the pair go to the first caller, not to LPs. | `cargo run -p shoal-cli -- run --sequence rebase_up --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class rebase_up` |
| rebase_down | balance_drop | I4 | KNOWN-DESIGN | When a balance drops below the reserves, swaps fail until someone calls sync(). Documented Uniswap V2 behavior. | `cargo run -p shoal-cli -- run --sequence balance_drop --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class rebase_down` |
| balance_liar | swap_round_trip | I1 | KNOWN-DESIGN | The pair takes balance() as the truth. A token that over-reports balances breaks SEP-41, and every balance-based pool books what it reports. | `cargo run -p shoal-cli -- run --sequence swap_round_trip --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class balance_liar` |
| balance_liar | swap_round_trip | I4 | KNOWN-DESIGN | Follows from the I1 entry: buying the lying token fails the K check because the pair sees its balance fall by more than it paid out. | `cargo run -p shoal-cli -- run --sequence swap_round_trip --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class balance_liar` |
| balance_liar | same_token_swap | I1 | KNOWN-DESIGN | The pair takes balance() as the truth. A token that over-reports balances breaks SEP-41, and every balance-based pool books what it reports. | `cargo run -p shoal-cli -- run --sequence same_token_swap --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class balance_liar` |
| balance_liar | same_token_swap | I4 | KNOWN-DESIGN | Follows from the I1 entry: buying the lying token fails the K check because the pair sees its balance fall by more than it paid out. | `cargo run -p shoal-cli -- run --sequence same_token_swap --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class balance_liar` |
| balance_liar | zero_and_negative | I4 | KNOWN-DESIGN | Follows from the I1 entry: buying the lying token fails the K check because the pair sees its balance fall by more than it paid out. | `cargo run -p shoal-cli -- run --sequence zero_and_negative --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class balance_liar` |
| balance_liar | deposit_withdraw | I1 | KNOWN-DESIGN | The pair takes balance() as the truth. A token that over-reports balances breaks SEP-41, and every balance-based pool books what it reports. | `cargo run -p shoal-cli -- run --sequence deposit_withdraw --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class balance_liar` |
| balance_liar | deposit_withdraw | I3 | KNOWN-DESIGN | Follows from the I1 entry: LP shares are minted on over-reported deposits. | `cargo run -p shoal-cli -- run --sequence deposit_withdraw --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class balance_liar` |
| balance_liar | deposit_withdraw | I4 | KNOWN-DESIGN | Follows from the I1 entry: buying the lying token fails the K check because the pair sees its balance fall by more than it paid out. | `cargo run -p shoal-cli -- run --sequence deposit_withdraw --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class balance_liar` |
| balance_liar | donation | I1 | KNOWN-DESIGN | The pair takes balance() as the truth. A token that over-reports balances breaks SEP-41, and every balance-based pool books what it reports. | `cargo run -p shoal-cli -- run --sequence donation --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class balance_liar` |
| balance_liar | donation | I4 | KNOWN-DESIGN | Follows from the I1 entry: buying the lying token fails the K check because the pair sees its balance fall by more than it paid out. | `cargo run -p shoal-cli -- run --sequence donation --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class balance_liar` |
| balance_liar | overdraft_swap | I4 | KNOWN-DESIGN | Follows from the I1 entry: buying the lying token fails the K check because the pair sees its balance fall by more than it paid out. | `cargo run -p shoal-cli -- run --sequence overdraft_swap --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class balance_liar` |
| seizable | balance_drop | I4 | KNOWN-DESIGN | When a balance drops below the reserves, swaps fail until someone calls sync(). Documented Uniswap V2 behavior. | `cargo run -p shoal-cli -- run --sequence balance_drop --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class seizable` |
| sac_clawback | balance_drop | I4 | KNOWN-DESIGN | When a balance drops below the reserves, swaps fail until someone calls sync(). Documented Uniswap V2 behavior. | `cargo run -p shoal-cli -- run --sequence balance_drop --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair --class sac_clawback` |

</details>
