//! Interface of the Comet weighted pool (a Balancer v1 port), as used by the
//! harness. Only the functions the harness calls are declared.

use soroban_sdk::{contractclient, Address, Env, Vec};

/// Weight of one token in a two-token 50/50 pool (7 decimals).
pub const HALF_WEIGHT: i128 = 5_000_000;
/// A 0.3% swap fee (7 decimals).
pub const FEE_30_BPS: i128 = 30_000;

#[contractclient(name = "CometClient")]
pub trait Comet {
    fn init(
        env: Env,
        controller: Address,
        tokens: Vec<Address>,
        weights: Vec<i128>,
        balances: Vec<i128>,
        swap_fee: i128,
    );
    fn gulp(env: Env, t: Address);
    fn join_pool(env: Env, pool_amount_out: i128, max_amounts_in: Vec<i128>, user: Address);
    fn exit_pool(env: Env, pool_amount_in: i128, min_amounts_out: Vec<i128>, user: Address);
    fn swap_exact_amount_in(
        env: Env,
        token_in: Address,
        token_amount_in: i128,
        token_out: Address,
        min_amount_out: i128,
        max_price: i128,
        user: Address,
    ) -> (i128, i128);
    fn get_balance(env: Env, token: Address) -> i128;
    fn get_total_supply(env: Env) -> i128;
    fn balance(env: Env, id: Address) -> i128;
}
