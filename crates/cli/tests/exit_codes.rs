//! Exit codes other tools rely on. Runs that check nothing must not look like
//! a pass.

use std::process::Command;

fn exit_code(adapter: &str, target: &str) -> Option<i32> {
    shoal(&[
        "matrix",
        "--adapter",
        adapter,
        "--target",
        target,
        "--class",
        "rebase_up",
    ])
}

fn shoal(args: &[&str]) -> Option<i32> {
    Command::new(env!("CARGO_BIN_EXE_shoal"))
        .args(args)
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .output()
        .expect("shoal runs")
        .status
        .code()
}

#[test]
fn wrong_adapter_exits_2() {
    assert_eq!(
        exit_code("univ2-pair", "targets/comet-d2fa3a4b.wasm"),
        Some(2)
    );
}

#[test]
fn a_file_that_is_not_wasm_exits_2() {
    assert_eq!(exit_code("balancer-v1", "README.md"), Some(2));
}

#[test]
fn a_pool_that_does_not_load_exits_2() {
    let corrupt = concat!(env!("CARGO_TARGET_TMPDIR"), "/corrupt.wasm");
    std::fs::write(corrupt, b"\0asm\x01\0\0\0garbage").expect("temp file is written");
    for adapter in [
        "balancer-v1",
        "univ2-pair",
        "curve-stableswap",
        "aquarius",
        "stellar-example",
        "naive-pool",
    ] {
        assert_eq!(exit_code(adapter, corrupt), Some(2), "{adapter}");
    }
    assert_eq!(
        exit_code("naive-pool", "targets/comet-d2fa3a4b.wasm"),
        Some(2)
    );
}

#[test]
fn a_fuzz_run_without_steps_exits_2() {
    assert_eq!(
        shoal(&["fuzz", "--adapter", "naive-pool", "--steps", "0"]),
        Some(2)
    );
}

#[test]
fn the_demo_catches_the_exploited_build_and_passes_the_fix() {
    assert_eq!(shoal(&["demo"]), Some(0));
}

#[test]
fn help_is_not_an_error() {
    assert_eq!(shoal(&["matrix", "--help"]), Some(0));
}

#[test]
fn a_seed_range_past_the_limit_exits_2() {
    let seed = u64::MAX.to_string();
    assert_eq!(
        shoal(&["fuzz", "--adapter", "naive-pool", "--seed", &seed]),
        Some(2)
    );
}
