//! Comet weighted pool (a Balancer v1 port): its interface and adapter.

use soroban_sdk::{contractclient, vec, Address, Env, Vec};

use crate::{
    adapter::{call_error, Accounting, CallError, PoolAdapter},
    asset::Asset,
};

/// Weight of one token in a two-token 50/50 pool (7 decimals).
pub const HALF_WEIGHT: i128 = 5_000_000;
/// A 0.3% swap fee (7 decimals).
pub const FEE_30_BPS: i128 = 30_000;

/// Only the functions the harness calls are declared.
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

/// Adapter for Comet: internal books, 50/50 weights, 0.3% fee.
pub struct BalancerV1 {
    env: Env,
    pool: Address,
    tokens: [Asset; 2],
}

impl BalancerV1 {
    pub fn setup(
        env: &Env,
        wasm: &[u8],
        tokens: [Asset; 2],
        lp: &Address,
        amounts: [i128; 2],
    ) -> Result<Self, CallError> {
        let pool = env.register(wasm, ());
        CometClient::new(env, &pool)
            .try_init(
                lp,
                &vec![env, tokens[0].address.clone(), tokens[1].address.clone()],
                &vec![env, HALF_WEIGHT, HALF_WEIGHT],
                &vec![env, amounts[0], amounts[1]],
                &FEE_30_BPS,
            )
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(BalancerV1 {
            env: env.clone(),
            pool,
            tokens,
        })
    }

    fn client(&self) -> CometClient<'_> {
        CometClient::new(&self.env, &self.pool)
    }
}

impl PoolAdapter for BalancerV1 {
    fn accounting(&self) -> Accounting {
        Accounting::Internal
    }

    fn address(&self) -> &Address {
        &self.pool
    }

    fn tokens(&self) -> &[Asset; 2] {
        &self.tokens
    }

    fn swap(
        &self,
        user: &Address,
        token_in: usize,
        token_out: usize,
        amount: i128,
    ) -> Result<i128, CallError> {
        let (out, _price) = self
            .client()
            .try_swap_exact_amount_in(
                &self.tokens[token_in].address,
                &amount,
                &self.tokens[token_out].address,
                &0,
                &i128::MAX,
                user,
            )
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(out)
    }

    fn deposit(&self, user: &Address, amounts: [i128; 2]) -> Result<(), CallError> {
        let books = self.books();
        let supply = self.client().get_total_supply();
        let shares = (0..2)
            .map(|i| supply * amounts[i] / books[i].max(1))
            .min()
            .unwrap_or(0);
        let max_in = vec![&self.env, amounts[0], amounts[1]];
        self.client()
            .try_join_pool(&shares, &max_in, user)
            .map_err(call_error)?
            .map_err(call_error)
    }

    fn withdraw(&self, user: &Address, share_bps: i128) -> Result<(), CallError> {
        let shares = self.client().balance(user) * share_bps / 10_000;
        self.client()
            .try_exit_pool(&shares, &vec![&self.env, 0, 0], user)
            .map_err(call_error)?
            .map_err(call_error)
    }

    fn books(&self) -> [i128; 2] {
        let client = self.client();
        [0, 1].map(|i| client.get_balance(&self.tokens[i].address))
    }

    fn resync(&self) -> Result<(), CallError> {
        for token in &self.tokens {
            self.client()
                .try_gulp(&token.address)
                .map_err(call_error)?
                .map_err(call_error)?;
        }
        Ok(())
    }

    fn skim(&self, _to: &Address) -> Option<Result<(), CallError>> {
        None
    }
}
