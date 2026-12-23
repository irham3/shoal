//! Comet weighted pool (a Balancer v1 port): its interface and adapter.

use soroban_sdk::{contractclient, Address, Env, Vec as HostVec};

use crate::{
    adapter::{call_error, exports, Accounting, CallError, ExactOut, PoolAdapter},
    asset::Asset,
};

/// Weight of one token in a two-token 50/50 pool (7 decimals).
pub const HALF_WEIGHT: i128 = 5_000_000;
/// Comet's `init` requires the weights to add up to exactly this, and each
/// to lie between 10% and 90% of it (`c_consts.rs`: `MIN_WEIGHT`,
/// `MAX_WEIGHT`), for 2 to 8 tokens.
pub const TOTAL_WEIGHT: i128 = 10_000_000;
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
    fn swap_exact_amount_out(
        env: Env,
        token_in: Address,
        max_amount_in: i128,
        token_out: Address,
        token_amount_out: i128,
        max_price: i128,
        user: Address,
    ) -> (i128, i128);
    fn get_balance(env: Env, token: Address) -> i128;
    fn get_total_supply(env: Env) -> i128;
    fn balance(env: Env, id: Address) -> i128;
}

/// Adapter for Comet: internal books, any weights Comet accepts, 0.3% fee.
pub struct BalancerV1 {
    env: Env,
    pool: Address,
    tokens: Vec<Asset>,
    has_exact_out: bool,
}

impl BalancerV1 {
    pub fn setup(
        env: &Env,
        wasm: &[u8],
        tokens: Vec<Asset>,
        weights: &[i128],
        lp: &Address,
        amounts: &[i128],
    ) -> Result<Self, CallError> {
        let pool = env.register(wasm, ());
        let addresses = HostVec::from_iter(env, tokens.iter().map(|t| t.address.clone()));
        CometClient::new(env, &pool)
            .try_init(
                lp,
                &addresses,
                &host_vec(env, &comet_weights(weights)),
                &host_vec(env, amounts),
                &FEE_30_BPS,
            )
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(BalancerV1 {
            env: env.clone(),
            pool,
            tokens,
            has_exact_out: exports(wasm, "swap_exact_amount_out"),
        })
    }

    fn client(&self) -> CometClient<'_> {
        CometClient::new(&self.env, &self.pool)
    }
}

/// Scales relative weights to Comet's fixed total. Integer division leaves a
/// remainder, which goes to the last token so the total is exact.
pub fn comet_weights(relative: &[i128]) -> Vec<i128> {
    let sum: i128 = relative.iter().sum();
    let mut scaled: Vec<i128> = relative
        .iter()
        .map(|w| w * TOTAL_WEIGHT / sum.max(1))
        .collect();
    let assigned: i128 = scaled.iter().sum();
    if let Some(last) = scaled.last_mut() {
        *last += TOTAL_WEIGHT - assigned;
    }
    scaled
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

    fn exact_out(&self) -> Option<&dyn ExactOut> {
        self.has_exact_out.then_some(self as &dyn ExactOut)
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

impl ExactOut for BalancerV1 {
    fn swap_exact_out(
        &self,
        user: &Address,
        token_in: usize,
        token_out: usize,
        amount_out: i128,
        max_in: Option<i128>,
    ) -> Result<(), CallError> {
        self.client()
            .try_swap_exact_amount_out(
                &self.tokens[token_in].address,
                &max_in.unwrap_or(i128::MAX),
                &self.tokens[token_out].address,
                &amount_out,
                &i128::MAX,
                user,
            )
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_scale_to_comets_total() {
        assert_eq!(comet_weights(&[1, 1]), [HALF_WEIGHT, HALF_WEIGHT]);
        assert_eq!(comet_weights(&[4, 1]), [8_000_000, 2_000_000]);
        assert_eq!(comet_weights(&[1, 1, 1]), [3_333_333, 3_333_333, 3_333_334]);
    }
}
