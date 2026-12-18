//! Regression rows the README promises: Comet fails at the exploited commit
//! and passes at the fix, in every layout, Soroswap shows only known-design
//! rows, and the deliberately broken fixture fails.

use shoal_harness::{
    adapter::AdapterKind,
    asset::Subject,
    known_design,
    layout::Layout,
    report::{self, Row, Status},
    scenario::{fixed_sequences, fuzz_sequence, run, Placement, Verdict},
};

const COMET_EXPLOITED: &[u8] = include_bytes!("../../../targets/comet-ef4cbfad.wasm");
const COMET_FIXED: &[u8] = include_bytes!("../../../targets/comet-d2fa3a4b.wasm");
const CURVE_POOL2: &[u8] = include_bytes!("../../../targets/curve-pool2-5e9a846.wasm");

fn matrix(kind: AdapterKind, target: &str, wasm: &[u8]) -> Vec<Row> {
    matrix_in(kind, Layout::Even2, target, wasm)
}

fn matrix_in(kind: AdapterKind, layout: Layout, target: &str, wasm: &[u8]) -> Vec<Row> {
    let outcomes: Vec<_> = Subject::all()
        .into_iter()
        .flat_map(|subject| {
            fixed_sequences().into_iter().filter_map(move |seq| {
                run(kind, wasm, Placement::for_layout(layout), subject, &seq)
            })
        })
        .collect();
    report::rows(
        target,
        kind,
        layout,
        &outcomes,
        &known_design::for_adapter(kind),
    )
}

fn has(rows: &[Row], status: Status, sequence: &str, invariant: &str) -> bool {
    rows.iter()
        .any(|r| r.status == status && r.sequence == sequence && r.invariant == invariant)
}

#[test]
fn comet_exploited_commit_fails_books_on_same_token_swap() {
    let rows = matrix(
        AdapterKind::BalancerV1,
        "targets/comet-ef4cbfad.wasm",
        COMET_EXPLOITED,
    );
    assert!(has(&rows, Status::Fail, "same_token_swap", "I1"));
}

#[test]
fn comet_exploited_commit_fails_books_on_same_token_swap_in_3x33() {
    let rows = matrix_in(
        AdapterKind::BalancerV1,
        Layout::Even3,
        "targets/comet-ef4cbfad.wasm",
        COMET_EXPLOITED,
    );
    assert!(has(&rows, Status::Fail, "same_token_swap", "I1"));
}

fn assert_no_fail_rows(rows: &[Row]) {
    let fails: Vec<_> = rows.iter().filter(|r| r.status == Status::Fail).collect();
    assert!(fails.is_empty(), "{fails:#?}");
}

#[test]
fn comet_fixed_commit_has_no_fail_rows_in_80_20() {
    assert_no_fail_rows(&matrix_in(
        AdapterKind::BalancerV1,
        Layout::Weighted80_20,
        "targets/comet-d2fa3a4b.wasm",
        COMET_FIXED,
    ));
}

#[test]
fn comet_fixed_commit_has_no_fail_rows_in_3x33() {
    assert_no_fail_rows(&matrix_in(
        AdapterKind::BalancerV1,
        Layout::Even3,
        "targets/comet-d2fa3a4b.wasm",
        COMET_FIXED,
    ));
}

#[test]
fn comet_fixed_commit_has_no_fail_rows() {
    assert_no_fail_rows(&matrix(
        AdapterKind::BalancerV1,
        "targets/comet-d2fa3a4b.wasm",
        COMET_FIXED,
    ));
}

#[test]
fn soroswap_pair_shows_skim_and_sync_as_known_design() {
    let rows = matrix(
        AdapterKind::UniV2Pair,
        "targets/soroswap-pair-2adfed2.wasm",
        include_bytes!("../../../targets/soroswap-pair-2adfed2.wasm"),
    );
    assert_eq!(report::count(&rows, Status::Fail), 0);
    assert!(has(&rows, Status::KnownDesign, "rebase_up", "I3"));
    assert!(has(&rows, Status::KnownDesign, "balance_drop", "I4"));
}

#[test]
fn curve_deploys_through_its_factory_and_trades_a_plain_token() {
    let placement = Placement::for_layout(Layout::Even2);
    for seq in fixed_sequences() {
        let Some(outcome) = run(
            AdapterKind::CurveStableSwap,
            CURVE_POOL2,
            placement,
            Subject::from_name("decimals_18").expect("zoo class"),
            &seq,
        ) else {
            continue;
        };
        assert!(
            outcome.checks.iter().all(|c| c.verdict == Verdict::Pass),
            "{}: {:?}",
            seq.name,
            outcome.checks
        );
    }
}

#[test]
fn naive_pool_fixture_fails() {
    let rows = matrix(AdapterKind::NaivePool, "", &[]);
    assert!(has(&rows, Status::Fail, "same_token_swap", "I1"));
}

#[test]
fn fuzz_sequences_replay_from_their_seed() {
    let a = fuzz_sequence(42, 30);
    assert_eq!(a.actions, fuzz_sequence(42, 30).actions);
    assert_ne!(a.actions, fuzz_sequence(43, 30).actions);
    assert_eq!(a.name, "fuzz:seed=42:steps=30");
}
