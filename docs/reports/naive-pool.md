# shoal report: `built-in fixture` (naive-pool)

332 checks: 308 PASS, 24 FAIL rows in 12 root causes, 0 KNOWN-DESIGN, 0 NOTE

## Root causes

| result | sequences | invariant | causes | classes | rows | detail | repro |
|---|---|---|---|---|---|---|---|
| FAIL | swap_round_trip | I1 | swap | fee_on_transfer | 1 | step 1: swap 100 Subject->Other: held minus recorded went from [-1000000000, 0] to [-1010000000, 0] | `cargo run -p shoal-cli -- run --sequence swap_round_trip --adapter naive-pool --class fee_on_transfer` |
| FAIL | swap_round_trip | I2 | swap | fee_on_transfer | 1 | step 1: swap 100 Subject->Other: reserves [100000000000, 100000000000] settled at [100990000000, 99012841966] on what the pool received | `cargo run -p shoal-cli -- run --sequence swap_round_trip --adapter naive-pool --class fee_on_transfer` |
| FAIL | same_token_swap | I1 | same-token swap | fee_on_transfer, rebase_up, rebase_down, balance_liar, freezable, seizable, decimals_0, decimals_18, transfer_returns_quietly, sac_revoke, sac_clawback | 11 | step 1: swap 100 Subject->Subject: held minus recorded went from [-1000000000, 0] to [-10000000, 0] | `cargo run -p shoal-cli -- run --sequence same_token_swap --adapter naive-pool --class fee_on_transfer` |
| FAIL | deposit_withdraw | I1 | deposit | fee_on_transfer | 1 | step 1: deposit 100+100: held minus recorded went from [-1000000000, 0] to [-1010000000, 0] | `cargo run -p shoal-cli -- run --sequence deposit_withdraw --adapter naive-pool --class fee_on_transfer` |
| FAIL | donation | I1 | swap | fee_on_transfer | 1 | step 4: swap 50 Subject->Other: held minus recorded went from [0, 0] to [-5000000, 0] | `cargo run -p shoal-cli -- run --sequence donation --adapter naive-pool --class fee_on_transfer` |
| FAIL | donation | I2 | swap | fee_on_transfer | 1 | step 4: swap 50 Subject->Other: reserves [99493972697, 100500000000] settled at [99988972697, 99998969786] on what the pool received | `cargo run -p shoal-cli -- run --sequence donation --adapter naive-pool --class fee_on_transfer` |
| FAIL | exact_output_swap | I1 | exact-output swap | fee_on_transfer, transfer_returns_quietly | 2 | step 2: swap Subject->50 Other with max 500: held minus recorded went from [-1000000000, 0] to [-1050000000, 0] | `cargo run -p shoal-cli -- run --sequence exact_output_swap --adapter naive-pool --class fee_on_transfer` |
| FAIL | exact_output_swap | I2 | exact-output swap | fee_on_transfer, transfer_returns_quietly | 2 | step 2: swap Subject->50 Other with max 500: reserves [100000000000, 100000000000] settled at [100454024637, 99500000000] on what the pool received | `cargo run -p shoal-cli -- run --sequence exact_output_swap --adapter naive-pool --class fee_on_transfer` |
| FAIL | overdraft_swap | I1 | swap | transfer_returns_quietly | 1 | step 1: swap 2000 Subject->Other: held minus recorded went from [0, 0] to [-10000000000, 0] | `cargo run -p shoal-cli -- run --sequence overdraft_swap --adapter naive-pool --class transfer_returns_quietly` |
| FAIL | overdraft_swap | I2 | swap | transfer_returns_quietly | 1 | step 1: swap 2000 Subject->Other: reserves [100000000000, 100000000000] settled at [110000000000, 83375020844] on what the pool received | `cargo run -p shoal-cli -- run --sequence overdraft_swap --adapter naive-pool --class transfer_returns_quietly` |
| FAIL | overdraft_swap | I3 | end of sequence | transfer_returns_quietly | 1 | trader ended up 6624979156 base units of token 0 ahead (balance change [-10000000000, 16624979156]) | `cargo run -p shoal-cli -- run --sequence overdraft_swap --adapter naive-pool --class transfer_returns_quietly` |
| FAIL | exact_output_swap | I3 | end of sequence | transfer_returns_quietly | 1 | trader ended up 496921795 base units of token 0 ahead (balance change [-9123455, 506045250]) | `cargo run -p shoal-cli -- run --sequence exact_output_swap --adapter naive-pool --class transfer_returns_quietly` |

<details>
<summary>Every non-PASS row</summary>

| class | sequence | invariant | result | detail | repro |
|---|---|---|---|---|---|
| fee_on_transfer | swap_round_trip | I1 | FAIL | step 1: swap 100 Subject->Other: held minus recorded went from [-1000000000, 0] to [-1010000000, 0] | `cargo run -p shoal-cli -- run --sequence swap_round_trip --adapter naive-pool --class fee_on_transfer` |
| fee_on_transfer | swap_round_trip | I2 | FAIL | step 1: swap 100 Subject->Other: reserves [100000000000, 100000000000] settled at [100990000000, 99012841966] on what the pool received | `cargo run -p shoal-cli -- run --sequence swap_round_trip --adapter naive-pool --class fee_on_transfer` |
| fee_on_transfer | same_token_swap | I1 | FAIL | step 1: swap 100 Subject->Subject: held minus recorded went from [-1000000000, 0] to [-10000000, 0] | `cargo run -p shoal-cli -- run --sequence same_token_swap --adapter naive-pool --class fee_on_transfer` |
| fee_on_transfer | deposit_withdraw | I1 | FAIL | step 1: deposit 100+100: held minus recorded went from [-1000000000, 0] to [-1010000000, 0] | `cargo run -p shoal-cli -- run --sequence deposit_withdraw --adapter naive-pool --class fee_on_transfer` |
| fee_on_transfer | donation | I1 | FAIL | step 4: swap 50 Subject->Other: held minus recorded went from [0, 0] to [-5000000, 0] | `cargo run -p shoal-cli -- run --sequence donation --adapter naive-pool --class fee_on_transfer` |
| fee_on_transfer | donation | I2 | FAIL | step 4: swap 50 Subject->Other: reserves [99493972697, 100500000000] settled at [99988972697, 99998969786] on what the pool received | `cargo run -p shoal-cli -- run --sequence donation --adapter naive-pool --class fee_on_transfer` |
| fee_on_transfer | exact_output_swap | I1 | FAIL | step 2: swap Subject->50 Other with max 500: held minus recorded went from [-1000000000, 0] to [-1050000000, 0] | `cargo run -p shoal-cli -- run --sequence exact_output_swap --adapter naive-pool --class fee_on_transfer` |
| fee_on_transfer | exact_output_swap | I2 | FAIL | step 2: swap Subject->50 Other with max 500: reserves [100000000000, 100000000000] settled at [100454024637, 99500000000] on what the pool received | `cargo run -p shoal-cli -- run --sequence exact_output_swap --adapter naive-pool --class fee_on_transfer` |
| rebase_up | same_token_swap | I1 | FAIL | step 1: swap 100 Subject->Subject: held minus recorded went from [0, 0] to [1000000000, 0] | `cargo run -p shoal-cli -- run --sequence same_token_swap --adapter naive-pool --class rebase_up` |
| rebase_down | same_token_swap | I1 | FAIL | step 1: swap 100 Subject->Subject: held minus recorded went from [0, 0] to [1000000000, 0] | `cargo run -p shoal-cli -- run --sequence same_token_swap --adapter naive-pool --class rebase_down` |
| balance_liar | same_token_swap | I1 | FAIL | step 1: swap 100 Subject->Subject: held minus recorded went from [0, 0] to [1000000000, 0] | `cargo run -p shoal-cli -- run --sequence same_token_swap --adapter naive-pool --class balance_liar` |
| freezable | same_token_swap | I1 | FAIL | step 1: swap 100 Subject->Subject: held minus recorded went from [0, 0] to [1000000000, 0] | `cargo run -p shoal-cli -- run --sequence same_token_swap --adapter naive-pool --class freezable` |
| seizable | same_token_swap | I1 | FAIL | step 1: swap 100 Subject->Subject: held minus recorded went from [0, 0] to [1000000000, 0] | `cargo run -p shoal-cli -- run --sequence same_token_swap --adapter naive-pool --class seizable` |
| decimals_0 | same_token_swap | I1 | FAIL | step 1: swap 100 Subject->Subject: held minus recorded went from [0, 0] to [100, 0] | `cargo run -p shoal-cli -- run --sequence same_token_swap --adapter naive-pool --class decimals_0` |
| decimals_18 | same_token_swap | I1 | FAIL | step 2: swap 100 Other->Other: held minus recorded went from [0, 0] to [0, 1000000000] | `cargo run -p shoal-cli -- run --sequence same_token_swap --adapter naive-pool --class decimals_18` |
| transfer_returns_quietly | same_token_swap | I1 | FAIL | step 1: swap 100 Subject->Subject: held minus recorded went from [0, 0] to [1000000000, 0] | `cargo run -p shoal-cli -- run --sequence same_token_swap --adapter naive-pool --class transfer_returns_quietly` |
| transfer_returns_quietly | overdraft_swap | I1 | FAIL | step 1: swap 2000 Subject->Other: held minus recorded went from [0, 0] to [-10000000000, 0] | `cargo run -p shoal-cli -- run --sequence overdraft_swap --adapter naive-pool --class transfer_returns_quietly` |
| transfer_returns_quietly | overdraft_swap | I2 | FAIL | step 1: swap 2000 Subject->Other: reserves [100000000000, 100000000000] settled at [110000000000, 83375020844] on what the pool received | `cargo run -p shoal-cli -- run --sequence overdraft_swap --adapter naive-pool --class transfer_returns_quietly` |
| transfer_returns_quietly | overdraft_swap | I3 | FAIL | trader ended up 6624979156 base units of token 0 ahead (balance change [-10000000000, 16624979156]) | `cargo run -p shoal-cli -- run --sequence overdraft_swap --adapter naive-pool --class transfer_returns_quietly` |
| transfer_returns_quietly | exact_output_swap | I1 | FAIL | step 1: swap Subject->50 Other with an oversized maximum: held minus recorded went from [0, 0] to [-504024637, 0] | `cargo run -p shoal-cli -- run --sequence exact_output_swap --adapter naive-pool --class transfer_returns_quietly` |
| transfer_returns_quietly | exact_output_swap | I2 | FAIL | step 1: swap Subject->50 Other with an oversized maximum: reserves [100000000000, 100000000000] settled at [100000000000, 99500000000] on what the pool received | `cargo run -p shoal-cli -- run --sequence exact_output_swap --adapter naive-pool --class transfer_returns_quietly` |
| transfer_returns_quietly | exact_output_swap | I3 | FAIL | trader ended up 496921795 base units of token 0 ahead (balance change [-9123455, 506045250]) | `cargo run -p shoal-cli -- run --sequence exact_output_swap --adapter naive-pool --class transfer_returns_quietly` |
| sac_revoke | same_token_swap | I1 | FAIL | step 1: swap 100 Subject->Subject: held minus recorded went from [0, 0] to [1000000000, 0] | `cargo run -p shoal-cli -- run --sequence same_token_swap --adapter naive-pool --class sac_revoke` |
| sac_clawback | same_token_swap | I1 | FAIL | step 1: swap 100 Subject->Subject: held minus recorded went from [0, 0] to [1000000000, 0] | `cargo run -p shoal-cli -- run --sequence same_token_swap --adapter naive-pool --class sac_clawback` |

</details>
