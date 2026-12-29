# Contributing

Thanks for looking. Bug reports, new adapters and new token classes are all welcome.

## Build and test

Install Rust through rustup; `rust-toolchain.toml` picks the toolchain and the `wasm32v1-none` target.

```bash
cargo build --workspace --locked
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo test --workspace
```

CI runs the same four commands, and a pull request merges only when they pass with no warnings. The whole test suite takes about three minutes after the first build.

## Adding an adapter

An adapter teaches the harness one pool interface. Implement `PoolAdapter` in a new file under `crates/harness/src/` (see `univ2.rs`), add a variant to `AdapterKind`, and add a `known_design/<adapter>.toml`, which may be empty. Every entry in that file needs a reason and a public source. Then run `shoal matrix` against a real build of the pool and put the result in the pull request.

## Adding a token class

Add the variant to `Class` in `crates/zoo/src/class.rs`, implement its behavior in `crates/zoo/src/lib.rs`, and add one test in `crates/zoo/src/test.rs` that shows the misbehavior. Name the real token or incident it models if there is one.

## Tests

Keep them small. One focused test per behavior that can break: logic with branches, parsing, accounting. No snapshot dumps and no coverage targets.

## Commits and pull requests

Use [Conventional Commits](https://www.conventionalcommits.org/) (`feat(harness): ...`, `fix(cli): ...`, `docs: ...`). Keep one logical change per commit. Open an issue first for anything larger than a small fix, and link it from the pull request with `Closes #N`.

## Responsible use

Run shoal on pools you own or are authorized to test. See [SECURITY.md](SECURITY.md) for how to report problems.
