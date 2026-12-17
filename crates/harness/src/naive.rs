//! Adapter for `fixtures/naive-pool`, our own deliberately vulnerable pool.

use shoal_naive_pool::{NaivePool as NaivePoolContract, NaivePoolClient};
use soroban_sdk::{Address, Env};

use crate::{
    adapter::{call_error, two_of, Accounting, AdapterKind, CallError, PoolAdapter},
    asset::Asset,
};

pub struct NaivePool {
    env: Env,
    pool: Address,
    tokens: [Asset; 2],
}

impl NaivePool {
    /// With an empty `wasm`, registers the fixture natively instead of from a
    /// wasm file.
    pub fn setup(
        env: &Env,
        wasm: &[u8],
        tokens: Vec<Asset>,
        lp: &Address,
        amounts: &[i128],
    ) -> Result<Self, CallError> {
        let tokens = two_of(AdapterKind::NaivePool, tokens)?;
        let amounts = two_of(AdapterKind::NaivePool, amounts.to_vec())?;
        let args = (tokens[0].address.clone(), tokens[1].address.clone());
        let pool = if wasm.is_empty() {
            env.register(NaivePoolContract, args)
        } else {
            env.register(wasm, args)
        };
        let adapter = NaivePool {
            env: env.clone(),
            pool,
            tokens,
        };
        adapter.deposit(lp, &amounts)?;
        Ok(adapter)
    }

    fn client(&self) -> NaivePoolClient<'_> {
        NaivePoolClient::new(&self.env, &self.pool)
    }
}

impl PoolAdapter for NaivePool {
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
        self.client()
            .try_swap(
                user,
                &self.tokens[token_in].address,
                &self.tokens[token_out].address,
                &amount,
                &0,
            )
            .map_err(call_error)?
            .map_err(call_error)
    }

    fn deposit(&self, user: &Address, amounts: &[i128]) -> Result<(), CallError> {
        let [a, b] = two_of(AdapterKind::NaivePool, amounts.to_vec())?;
        self.client()
            .try_deposit(user, &a, &b)
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(())
    }

    fn withdraw(&self, user: &Address, share_bps: i128) -> Result<(), CallError> {
        let shares = self.client().shares(user) * share_bps / 10_000;
        self.client()
            .try_withdraw(user, &shares)
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(())
    }

    fn books(&self) -> Vec<i128> {
        let (a, b) = self.client().reserves();
        vec![a, b]
    }

    fn resync(&self) -> Result<(), CallError> {
        self.client()
            .try_sync()
            .map_err(call_error)?
            .map_err(call_error)
    }

    fn skim(&self, _to: &Address) -> Option<Result<(), CallError>> {
        None
    }
}
