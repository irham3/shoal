# Build and run

Rust stable with rustup. `rust-toolchain.toml` pins the toolchain and the `wasm32v1-none` target.

```
cargo build --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo test --workspace
```

Run the kit. No environment variables are needed. `demo` is the one to start with:

```
cargo run -p shoal-cli -- demo
cargo run -p shoal-cli -- matrix --target targets/comet-ef4cbfad.wasm --adapter balancer-v1
cargo run -p shoal-cli -- matrix --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1
cargo run -p shoal-cli -- matrix --target targets/soroswap-pair-2adfed2.wasm --adapter univ2-pair
cargo run -p shoal-cli -- matrix --target targets/curve-pool2-5e9a846.wasm --adapter curve-stableswap
cargo run -p shoal-cli -- matrix --target targets/aquarius-pool-03a865a.wasm --adapter aquarius
cargo run -p shoal-cli -- matrix --target targets/stellar-example-pool-2c482d3e.wasm --adapter stellar-example
cargo run -p shoal-cli -- matrix --adapter naive-pool
cargo run -p shoal-cli -- fuzz --target targets/comet-d2fa3a4b.wasm --adapter balancer-v1 --seed 1 --steps 40 --runs 10
cargo run -p shoal-cli -- help
cargo run -p shoal-cli -- fetch <C... contract id> --network testnet   # read-only, saves to targets/fetched/
```

Exit code 0 means no FAIL rows, 1 means at least one FAIL row, 2 means a usage or setup error.

Contract wasm (needs the stellar CLI):

```
stellar contract build --package shoal-zoo
stellar contract build --package shoal-naive-pool
```

Testnet (needs the stellar CLI and a funded testnet identity):

```
scripts/deploy-testnet.sh
scripts/live-demo.sh
cargo run -p shoal-cli -- zoo mint --class fee_on_transfer --to <address> --source <identity>
```

Rebuild the third-party wasm in `targets/` (needs Rust 1.76.0, set `TOOLCHAIN_BIN`):

```
scripts/build-targets.sh
```
