# naive-pool: deliberately vulnerable

This pool is broken on purpose. Do not use it for anything but tests.

It is a two-token constant-product pool with its own books, about 250 lines long. It has two swap bugs on purpose, and it trusts the token to deliver what was sent.

`swap` does not check that the input and output tokens differ. When they are the same, the second write to the books overwrites the first, so the books record the tokens paid out and miss the tokens paid in. That is the bug class behind the Comet exploit of 2026-08-25.

`swap_exact_out` takes an unsigned maximum and casts it to a signed amount without a check. An oversized maximum becomes a negative transfer, and a token that ignores negative transfers then lets the trader pay nothing. That is the bug class behind the Aquarius drain of 2026-12-06.

Shoal uses it as a target you can deploy to testnet without touching anyone else's contract. `scripts/live-demo.sh` breaks a testnet deployment of it either way and prints the transaction hashes.

`docs/hardening.md` shows both fixes.
