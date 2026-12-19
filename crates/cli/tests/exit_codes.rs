//! Runs that check nothing must not look like a pass.

use std::process::Command;

fn exit_code(adapter: &str, target: &str) -> Option<i32> {
    Command::new(env!("CARGO_BIN_EXE_shoal"))
        .args(["matrix", "--adapter", adapter, "--target", target])
        .args(["--class", "rebase_up"])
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
