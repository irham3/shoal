# Changelog

All notable changes to this project are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.6.1] - 2026-12-31

### Changed

- One action that breaks several invariants is one root cause. The Aquarius bug now reads as 1 root cause with 3 rows, not 3 root causes. The rows and exit codes are the same.
- A pool that stops working in the same way with the same token after different sequences is one root cause. The overflow in Stellar's example pool now reads as 1 root cause with 7 rows, not 7 root causes.
- In the JSON report, each entry in `groups` has an `invariants` list in place of `invariant`. `rows` did not change.

## [0.6.0] - 2026-12-31

### Added

- `shoal demo` now ends on the Aquarius pool from before its December fix, in place of our own broken pool.
- The `stellar-example` adapter, for the liquidity pool in Stellar's `soroban-examples`. shoal finds that its swaps stop when the K check overflows an `i128`, which one 18-decimal token is enough to cause.

## [0.5.0] - 2026-12-29

### Added

- The `aquarius` adapter, for the constant-product pool Aquarius published for its May 2025 audit contest. shoal finds the pool side of the 2026-12-06 drain in that code: an oversized maximum buys 50 tokens for nothing. Aquarius fixed it the same day, and this is the version from before.
- Known-design entries can match a prefix, such as `fuzz:*`.

### Changed

- `shoal fetch` and `shoal zoo` without an argument say what is missing, not "unknown command".
- The site and the README say that shoal is independent of the Stellar Development Foundation, and the site shows the Stellar logo next to "Built on".
- The mark's middle fish is red in every brand file, and the browser tab icon is readable on dark tabs.

### Fixed

- The README no longer says that the Aquarius source is not public.

### Removed

- The unused `banner.svg` and `banner-dark.svg`.

## [0.4.0] - 2026-12-23

### Added

- The GitHub Action takes a `layout` input.
- The `exact_output_swap` sequence, for pools with an exact-output swap (Comet and the naive pool). It sends an oversized maximum, the bug class behind the Aquarius drain of 2026-12-06. Those pools now get 332 checks instead of 288.
- The naive pool has a second deliberate bug, an unchecked maximum in `swap_exact_out`, and `shoal demo` shows shoal finding it.
- `scripts/live-demo.sh oversized-max` breaks a second testnet pool of ours with one transaction.
- `docs/market.md` and `scripts/mainnet-survey.py` count the pools and tokens on mainnet from public data.

### Changed

- Page titles and descriptions on the site start with a capital letter and use `|` as the separator.

### Fixed

- A corrupt wasm, or one whose constructor does not fit the adapter, is a setup error instead of a panic.
- `fuzz` with zero steps or zero runs is a usage error. Zero steps used to report PASS.
- The README and the hardening guide no longer say `zero_and_negative` covers the pool side of the Aquarius incident. Limits says authorization is not tested.

## [0.3.0] - 2026-12-21

### Added

- `shoal demo` runs the exploited Comet build and its fix with one command.
- `scripts/install.sh`, a one-line installer for Linux and macOS that checks the download's checksum.
- Prebuilt binaries for Linux arm64, macOS on Intel and Windows.
- Release archives carry the pool wasm in `targets/`, so `shoal demo` runs without a clone.
- `shoal version`, and `--help` and `--version` as flags.

### Changed

- The website is shorter: the install command is on the first screen, and each token acts out what it does.
- The Linux binaries are static. The v0.2.1 binary needs glibc 2.39, so it does not start on Ubuntu 22.04 or Debian 12.
- A prebuilt or installed `shoal` prints replay commands that start with `shoal`, not `cargo run`.
- `shoal zoo mint` knows our testnet contracts without `deployments/testnet.json`.
- A usage error prints the error and points to `shoal help` instead of printing the whole help text.

### Fixed

- `fuzz` with a `--seed` near the 64-bit limit is a usage error instead of a panic.
- The docs say what the same-token bug does to the books: they miss the tokens paid in.

## [0.2.1] - 2026-12-19

### Fixed

- A run that checks no invariant, for example because `--adapter` does not match the pool wasm, now exits 2 instead of 0.
- A `--target` file that is not wasm is reported as a usage error instead of a panic.
- The README, site and demo script describe the testnet swap correctly: the gap between the pool's books and its balance grew by the amount paid in.
- The action's `adapter` input lists `curve-stableswap`.

## [0.2.0] - 2026-12-19

### Added

- `--layout` on `matrix`, `run` and `fuzz`: 50/50, 80/20 or three tokens at equal weight. Comet runs in all three; Soroswap and the naive pool refuse unequal layouts with a usage error.
- I2 compares the weighted product of the reserves and I3 prices tokens at the weighted spot price. Equal weights give the old results.
- Reports group rows by root cause, with per-row detail behind `--verbose`.
- A composite GitHub Action (`action.yml`) and a project site.
- Security policy, contributing guide, code of conduct, issue and PR templates, and the shoal mark.
- `curve-stableswap` adapter for Curve StableSwap pools of two or three tokens, deployed through Curve's factory and tested from Curve's published test wasm. For these pools I2 checks that a swap does not lower the virtual price.

### Changed

- `sha2` 0.11 for the hash check in `fetch`. CI actions updated to current major versions, with a release dry run that checks `SHA256SUMS` on pull requests that change the release workflow.

## [0.1.0] - 2026-12-17

### Added

- Token zoo: one SEP-41 contract with misbehaving classes (fee on transfer, rebase up and down, balance liar, freezable, seizable, 0 and 18 decimals, transfer that returns quietly).
- Harness that loads a compiled pool wasm on a soroban-sdk 30 host and checks four invariants (books, product of reserves, trader value, liveness after resync) after every pool action.
- Adapters for Balancer v1 style pools (Comet), Uniswap V2 style pairs (Soroswap) and our deliberately broken naive pool.
- Fixed sequences, seeded fuzzing, and known-design entries with sources.
- `shoal` CLI: `matrix`, `run`, `fuzz`, `zoo list`, `zoo mint` (testnet) and `fetch` (read-only RPC, hash-checked).
- Testnet deployment of the zoo and the naive pool, with a live demo script.
- Release workflow with macOS arm64 and Linux x86_64 binaries and `SHA256SUMS`.

[Unreleased]: https://github.com/irham3/shoal/compare/v0.6.1...HEAD
[0.6.1]: https://github.com/irham3/shoal/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/irham3/shoal/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/irham3/shoal/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/irham3/shoal/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/irham3/shoal/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/irham3/shoal/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/irham3/shoal/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/irham3/shoal/releases/tag/v0.1.0
