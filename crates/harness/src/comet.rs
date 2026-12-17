//! Comet weighted pool (a Balancer v1 port): its interface and adapter.

use soroban_sdk::{contractclient, Address, Env, Vec as HostVec};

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
        tokens: HostVec<Address>,
        weights: HostVec<i128>,
        balances: HostVec<i128>,
        swap_fee: i128,
    );
    fn gulp(env: Env, t: Address);
    fn join_pool(env: Env, pool_amount_out: i128, max_amounts_in: HostVec<i128>, user: Address);
    fn exit_pool(env: Env, pool_amount_in: i128, min_amounts_out: HostVec<i128>, user: Address);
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
    tokens: Vec<Asset>,
}

impl BalancerV1 {
    pub fn setup(
        env: &Env,
        wasm: &[u8],
        tokens: Vec<Asset>,
        lp: &Address,
        amounts: &[i128],
    ) -> Result<Self, CallError> {
        let pool = env.register(wasm, ());
        let addresses = HostVec::from_iter(env, tokens.iter().map(|t| t.address.clone()));
        let weights = HostVec::from_iter(env, tokens.iter().map(|_| HALF_WEIGHT));
        CometClient::new(env, &pool)
            .try_init(
                lp,
                &addresses,
                &weights,
                &host_vec(env, amounts),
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

fn host_vec(env: &Env, items: &[i128]) -> HostVec<i128> {
    HostVec::from_iter(env, items.iter().copied())
}

impl PoolAdapter for BalancerV1 {
    fn accounting(&self) -> Accounting {
        Accounting::Internal
    }

    fn address(&self) -> &Address {
        &self.pool
    }

    fn tokens(&self) -> &[Asset] {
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

    fn deposit(&self, user: &Address, amounts: &[i128]) -> Result<(), CallError> {
        let books = self.books();
        let supply = self.client().get_total_supply();
        let shares = amounts
            .iter()
            .zip(&books)
            .map(|(amount, book)| supply * amount / book.max(&1))
            .min()
            .unwrap_or(0);
        self.client()
            .try_join_pool(&shares, &host_vec(&self.env, amounts), user)
            .map_err(call_error)?
            .map_err(call_error)
    }

    fn withdraw(&self, user: &Address, share_bps: i128) -> Result<(), CallError> {
        let shares = self.client().balance(user) * share_bps / 10_000;
        self.client()
            .try_exit_pool(
                &shares,
                &host_vec(&self.env, &vec![0; self.tokens.len()]),
                user,
            )
            .map_err(call_error)?
            .map_err(call_error)
    }

    fn books(&self) -> Vec<i128> {
        let client = self.client();
        self.tokens
            .iter()
            .map(|token| client.get_balance(&token.address))
            .collect()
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
