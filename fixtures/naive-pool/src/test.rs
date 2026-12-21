extern crate std;

use soroban_sdk::{testutils::Address as _, token, Address, Env};

use crate::{NaivePool, NaivePoolClient};

#[test]
fn same_token_swap_loses_books() {
    let env = Env::default();
    env.mock_all_auths();
    let issuer = Address::generate(&env);
    let a = env
        .register_stellar_asset_contract_v2(issuer.clone())
        .address();
    let b = env.register_stellar_asset_contract_v2(issuer).address();
    let pool = NaivePoolClient::new(&env, &env.register(NaivePool, (a.clone(), b.clone())));
    let lp = Address::generate(&env);
    let user = Address::generate(&env);
    for t in [&a, &b] {
        token::StellarAssetClient::new(&env, t).mint(&lp, &1_000_000);
        token::StellarAssetClient::new(&env, t).mint(&user, &10_000);
    }
    pool.deposit(&lp, &1_000_000, &1_000_000);
    pool.swap(&user, &a, &b, &10_000, &0);
    let (ra, _) = pool.reserves();
    assert_eq!(ra, token::TokenClient::new(&env, &a).balance(&pool.address));

    pool.swap(&user, &b, &b, &5_000, &0);
    let (_, rb) = pool.reserves();
    let held = token::TokenClient::new(&env, &b).balance(&pool.address);
    assert_eq!(held - rb, 5_000, "the books miss the amount paid in");
}
