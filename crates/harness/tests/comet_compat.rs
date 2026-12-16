//! A Comet wasm built with soroban-sdk 20 runs on this crate's soroban-sdk 30
//! host, with real Stellar Asset Contract tokens, and the same-token swap
//! shows up in the books at the exploited commit only.

use shoal_harness::comet::{CometClient, FEE_30_BPS, HALF_WEIGHT};
use soroban_sdk::{testutils::Address as _, token, vec, Address, Env};

const EXPLOITED: &[u8] = include_bytes!("../../../targets/comet-ef4cbfad.wasm");
const FIXED: &[u8] = include_bytes!("../../../targets/comet-d2fa3a4b.wasm");
const UNIT: i128 = 10_000_000;

/// Runs one same-token swap of 10 tokens and returns
/// (swap accepted, recorded balance, held balance).
fn same_token_swap(wasm: &[u8]) -> (bool, i128, i128) {
    let env = Env::default();
    env.mock_all_auths();
    env.cost_estimate().budget().reset_unlimited();
    let admin = Address::generate(&env);
    let a = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();
    let b = env
        .register_stellar_asset_contract_v2(admin.clone())
        .address();
    token::StellarAssetClient::new(&env, &a).mint(&admin, &(10_000 * UNIT));
    token::StellarAssetClient::new(&env, &b).mint(&admin, &(10_000 * UNIT));

    let pool_id = env.register(wasm, ());
    let pool = CometClient::new(&env, &pool_id);
    pool.init(
        &admin,
        &vec![&env, a.clone(), b.clone()],
        &vec![&env, HALF_WEIGHT, HALF_WEIGHT],
        &vec![&env, 1_000 * UNIT, 1_000 * UNIT],
        &FEE_30_BPS,
    );

    let attacker = Address::generate(&env);
    token::StellarAssetClient::new(&env, &a).mint(&attacker, &(100 * UNIT));
    let accepted = pool
        .try_swap_exact_amount_in(&a, &(10 * UNIT), &a, &0, &i128::MAX, &attacker)
        .is_ok();
    // Read the books right away: a gulp in between would hide the drift.
    let recorded = pool.get_balance(&a);
    let held = token::TokenClient::new(&env, &a).balance(&pool_id);
    (accepted, recorded, held)
}

#[test]
fn comet_compat_exploited_commit_loses_books() {
    let (accepted, recorded, held) = same_token_swap(EXPLOITED);
    assert!(accepted, "the exploited build accepts a same-token swap");
    assert!(
        recorded < held,
        "books {recorded} should fall below held {held}"
    );
}

#[test]
fn comet_compat_fixed_commit_rejects_same_token_swap() {
    let (accepted, recorded, held) = same_token_swap(FIXED);
    assert!(!accepted, "the fixed build rejects a same-token swap");
    assert_eq!(recorded, held);
}
