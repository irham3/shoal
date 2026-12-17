//! Soroban forbids a contract from being re-entered while it is on the call
//! stack, so a token that calls back into the pool during `transfer` cannot
//! reach the pool. This class does not apply to Soroban pools.

use shoal_harness::naive::NaivePool;
use shoal_harness::{adapter::PoolAdapter, asset::Asset};
use soroban_sdk::{
    contract, contractimpl, symbol_short, testutils::Address as _, Address, Env, IntoVal,
    MuxedAddress, Symbol,
};

/// Minimal token that, once armed, calls `sync` on a pool from inside
/// `transfer`.
#[contract]
pub struct CallbackToken;

#[contractimpl]
impl CallbackToken {
    pub fn mint(env: Env, to: Address, amount: i128) {
        let balance = Self::balance(env.clone(), to.clone());
        env.storage().persistent().set(&to, &(balance + amount));
    }

    pub fn arm(env: Env, pool: Address) {
        env.storage().instance().set(&symbol_short!("pool"), &pool);
    }

    pub fn balance(env: Env, id: Address) -> i128 {
        env.storage().persistent().get(&id).unwrap_or(0)
    }

    pub fn decimals(_env: Env) -> u32 {
        7
    }

    pub fn transfer(env: Env, from: Address, to: MuxedAddress, amount: i128) {
        from.require_auth();
        let to = to.address();
        let from_balance = Self::balance(env.clone(), from.clone());
        env.storage()
            .persistent()
            .set(&from, &(from_balance - amount));
        Self::mint(env.clone(), to, amount);
        if let Some(pool) = env
            .storage()
            .instance()
            .get::<_, Address>(&symbol_short!("pool"))
        {
            env.invoke_contract::<()>(&pool, &Symbol::new(&env, "sync"), ().into_val(&env));
        }
    }
}

#[test]
fn reentrant_token_cannot_call_back_into_the_pool() {
    let env = Env::default();
    env.mock_all_auths();
    let callback = env.register(CallbackToken, ());
    let callback_client = CallbackTokenClient::new(&env, &callback);
    let other = Asset::plain_sac(&env);
    let lp = Address::generate(&env);
    let trader = Address::generate(&env);
    callback_client.mint(&lp, &1_000_000_000);
    callback_client.mint(&trader, &1_000_000_000);
    other.mint(&env, &lp, 1_000_000_000);

    let token = Asset::wrap(callback.clone());
    let pool = NaivePool::setup(
        &env,
        &[],
        vec![token, other],
        &lp,
        &[100_000_000, 100_000_000],
    )
    .expect("setup works before the token is armed");
    callback_client.arm(pool.address());

    let books = pool.books();
    let result = pool.swap(&trader, 0, 1, 1_000_000);
    let err = result.expect_err("re-entry must abort the swap");
    // The host reports re-entry as an invalid action in the call context.
    assert!(err.contains("Error(Context, InvalidAction)"), "{err}");
    assert_eq!(pool.books(), books);
}
