# shoal report: `targets/curve-pool3-5e9a846.wasm` (curve-stableswap)

288 checks: 283 PASS, 0 FAIL, 5 KNOWN-DESIGN rows in 3 root causes, 0 NOTE

## Root causes

| result | sequences | invariants | causes | classes | rows | detail | repro |
|---|---|---|---|---|---|---|---|
| KNOWN-DESIGN | swap_round_trip, deposit_withdraw, donation | I1 | swap, deposit | fee_on_transfer | 3 | A plain (asset type 0) pool books the amount named in the transfer, not the amount it received. StableSwap-NG takes fee-on-transfer tokens only as asset type 2 (rebasing), and Curve's published Soroban test build does not deploy type 2 pools. ([source](https://docs.curve.finance/developer/amm/stableswap-ng/overview)) |  |
| KNOWN-DESIGN | overdraft_swap | I1 | swap | transfer_returns_quietly | 1 | The token breaks SEP-41: transfer must fail when the balance is less than the amount. The pool relies on that, as SEP-41 lets it. ([source](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)) |  |
| KNOWN-DESIGN | overdraft_swap | I3 | end of sequence | transfer_returns_quietly | 1 | Follows from the I1 entry for this token: the trader is paid for tokens that never arrived. ([source](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)) |  |

<details>
<summary>Every non-PASS row</summary>

| class | sequence | invariant | result | detail | repro |
|---|---|---|---|---|---|
| fee_on_transfer | swap_round_trip | I1 | KNOWN-DESIGN | A plain (asset type 0) pool books the amount named in the transfer, not the amount it received. StableSwap-NG takes fee-on-transfer tokens only as asset type 2 (rebasing), and Curve's published Soroban test build does not deploy type 2 pools. ([source](https://docs.curve.finance/developer/amm/stableswap-ng/overview)) | `cargo run -p shoal-cli -- run --sequence swap_round_trip --target targets/curve-pool3-5e9a846.wasm --adapter curve-stableswap --layout 3x33 --class fee_on_transfer` |
| fee_on_transfer | deposit_withdraw | I1 | KNOWN-DESIGN | A plain (asset type 0) pool books the amount named in the transfer, not the amount it received. StableSwap-NG takes fee-on-transfer tokens only as asset type 2 (rebasing), and Curve's published Soroban test build does not deploy type 2 pools. ([source](https://docs.curve.finance/developer/amm/stableswap-ng/overview)) | `cargo run -p shoal-cli -- run --sequence deposit_withdraw --target targets/curve-pool3-5e9a846.wasm --adapter curve-stableswap --layout 3x33 --class fee_on_transfer` |
| fee_on_transfer | donation | I1 | KNOWN-DESIGN | A plain (asset type 0) pool books the amount named in the transfer, not the amount it received. StableSwap-NG takes fee-on-transfer tokens only as asset type 2 (rebasing), and Curve's published Soroban test build does not deploy type 2 pools. ([source](https://docs.curve.finance/developer/amm/stableswap-ng/overview)) | `cargo run -p shoal-cli -- run --sequence donation --target targets/curve-pool3-5e9a846.wasm --adapter curve-stableswap --layout 3x33 --class fee_on_transfer` |
| transfer_returns_quietly | overdraft_swap | I1 | KNOWN-DESIGN | The token breaks SEP-41: transfer must fail when the balance is less than the amount. The pool relies on that, as SEP-41 lets it. ([source](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)) | `cargo run -p shoal-cli -- run --sequence overdraft_swap --target targets/curve-pool3-5e9a846.wasm --adapter curve-stableswap --layout 3x33 --class transfer_returns_quietly` |
| transfer_returns_quietly | overdraft_swap | I3 | KNOWN-DESIGN | Follows from the I1 entry for this token: the trader is paid for tokens that never arrived. ([source](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0041.md)) | `cargo run -p shoal-cli -- run --sequence overdraft_swap --target targets/curve-pool3-5e9a846.wasm --adapter curve-stableswap --layout 3x33 --class transfer_returns_quietly` |

</details>
