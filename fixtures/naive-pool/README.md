# naive-pool: deliberately vulnerable

This pool is broken on purpose. Do not use it for anything but tests.

It is a two-token constant-product pool with its own books, about 200 lines long. `swap` does not check that the input and output tokens differ. When they are the same, the second write to the books overwrites the first, and the pool's books drop by the amount paid in while the tokens stay in the pool. That is the bug class behind the Comet exploit of 2026-08-25.

Shoal uses it as a target you can deploy to testnet without touching anyone else's contract. `scripts/live-demo.sh` breaks a testnet deployment of it and prints the transaction hashes.

`docs/hardening.md` shows the one-line fix.
