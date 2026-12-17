# shoal report: `targets/comet-d2fa3a4b.wasm` (balancer-v1)

288 checks: 280 PASS, 0 FAIL, 8 KNOWN-DESIGN rows in 5 root causes, 0 NOTE

## Root causes

| result | sequences | invariant | causes | classes | rows | detail | repro |
|---|---|---|---|---|---|---|---|
| KNOWN-DESIGN | swap_round_trip, deposit_withdraw, donation | I1 | swap, deposit | fee_on_transfer | 3 | The pool books the amount named in transfer_from, not the amount it received. Balancer v1 pools were drained this way through the deflationary STA token in June 2020, and Balancer v1 does not support fee-on-transfer tokens. ([source](https://slowmist.medium.com/detailed-analysis-of-balancer-hack-de8bd86020de)) |  |
| KNOWN-DESIGN | swap_round_trip, donation | I2 | swap | fee_on_transfer | 2 | Follows from the I1 entry: swaps price on books that overstate what the pool holds. ([source](https://slowmist.medium.com/detailed-analysis-of-balancer-hack-de8bd86020de)) |  |
| KNOWN-DESIGN | overdraft_swap | I1 | swap | transfer_returns_quietly | 1 | The token breaks SEP-41: transfer_from must fail when the balance is less than the amount. The pool relies on that, as SEP-41 lets it. ([source](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)) |  |
| KNOWN-DESIGN | overdraft_swap | I2 | swap | transfer_returns_quietly | 1 | Follows from the I1 entry for this token. ([source](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)) |  |
| KNOWN-DESIGN | overdraft_swap | I3 | end of sequence | transfer_returns_quietly | 1 | Follows from the I1 entry for this token: the trader is paid for tokens that never arrived. ([source](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)) |  |

<details>
<summary>Every non-PASS row</summary>

| class | sequence | invariant | result | detail | repro |
|---|---|---|---|---|---|
| fee_on_transfer | swap_round_trip | I1 | KNOWN-DESIGN | The pool books the amount named in transfer_from, not the amount it received. Balancer v1 pools were drained this way through the deflationary STA token in June 2020, and Balancer v1 does not support fee-on-transfer tokens. ([source](https://slowmist.medium.com/detailed-analysis-of-balancer-hack-de8bd86020de)) | `cargo run -p shoal-cli -- run --sequence swap_round_trip --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1 --class fee_on_transfer` |
| fee_on_transfer | swap_round_trip | I2 | KNOWN-DESIGN | Follows from the I1 entry: swaps price on books that overstate what the pool holds. ([source](https://slowmist.medium.com/detailed-analysis-of-balancer-hack-de8bd86020de)) | `cargo run -p shoal-cli -- run --sequence swap_round_trip --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1 --class fee_on_transfer` |
| fee_on_transfer | deposit_withdraw | I1 | KNOWN-DESIGN | The pool books the amount named in transfer_from, not the amount it received. Balancer v1 pools were drained this way through the deflationary STA token in June 2020, and Balancer v1 does not support fee-on-transfer tokens. ([source](https://slowmist.medium.com/detailed-analysis-of-balancer-hack-de8bd86020de)) | `cargo run -p shoal-cli -- run --sequence deposit_withdraw --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1 --class fee_on_transfer` |
| fee_on_transfer | donation | I1 | KNOWN-DESIGN | The pool books the amount named in transfer_from, not the amount it received. Balancer v1 pools were drained this way through the deflationary STA token in June 2020, and Balancer v1 does not support fee-on-transfer tokens. ([source](https://slowmist.medium.com/detailed-analysis-of-balancer-hack-de8bd86020de)) | `cargo run -p shoal-cli -- run --sequence donation --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1 --class fee_on_transfer` |
| fee_on_transfer | donation | I2 | KNOWN-DESIGN | Follows from the I1 entry: swaps price on books that overstate what the pool holds. ([source](https://slowmist.medium.com/detailed-analysis-of-balancer-hack-de8bd86020de)) | `cargo run -p shoal-cli -- run --sequence donation --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1 --class fee_on_transfer` |
| transfer_returns_quietly | overdraft_swap | I1 | KNOWN-DESIGN | The token breaks SEP-41: transfer_from must fail when the balance is less than the amount. The pool relies on that, as SEP-41 lets it. ([source](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)) | `cargo run -p shoal-cli -- run --sequence overdraft_swap --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1 --class transfer_returns_quietly` |
| transfer_returns_quietly | overdraft_swap | I2 | KNOWN-DESIGN | Follows from the I1 entry for this token. ([source](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)) | `cargo run -p shoal-cli -- run --sequence overdraft_swap --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1 --class transfer_returns_quietly` |
| transfer_returns_quietly | overdraft_swap | I3 | KNOWN-DESIGN | Follows from the I1 entry for this token: the trader is paid for tokens that never arrived. ([source](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)) | `cargo run -p shoal-cli -- run --sequence overdraft_swap --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1 --class transfer_returns_quietly` |

</details>
