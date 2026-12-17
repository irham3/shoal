//! Uniswap V2 style pair (Soroswap): its interface, a stub factory and the
//! adapter.

use soroban_sdk::{contract, contractclient, contractimpl, Address, Env};

use crate::{
    adapter::{call_error, two_of, Accounting, AdapterKind, CallError, PoolAdapter},
    asset::Asset,
};

/// Only the functions the harness calls are declared.
#[contractclient(name = "PairClient")]
pub trait Pair {
    fn initialize(env: Env, factory: Address, token_0: Address, token_1: Address);
    fn deposit(env: Env, to: Address) -> i128;
    fn swap(env: Env, amount_0_out: i128, amount_1_out: i128, to: Address);
    fn withdraw(env: Env, to: Address) -> (i128, i128);
    fn skim(env: Env, to: Address);
    fn sync(env: Env);
    fn get_reserves(env: Env) -> (i128, i128);
    fn balance(env: Env, id: Address) -> i128;
    fn transfer(env: Env, from: Address, to: Address, amount: i128);
}

/// The pair asks its factory whether protocol fees are on. This one says no.
#[contract]
pub struct FeesOffFactory;

#[contractimpl]
impl FeesOffFactory {
    pub fn fees_enabled(_env: Env) -> bool {
        false
    }

    pub fn fee_to(env: Env) -> Address {
        env.current_contract_address()
    }
}

/// Adapter for a Uniswap V2 pair. Swaps are quoted on what the pair actually
/// received, the way a fee-on-transfer aware router would.
pub struct UniV2Pair {
    env: Env,
    pair: Address,
    tokens: [Asset; 2],
}

impl UniV2Pair {
    pub fn setup(
        env: &Env,
        wasm: &[u8],
        tokens: Vec<Asset>,
        lp: &Address,
        amounts: &[i128],
    ) -> Result<Self, CallError> {
        let tokens = two_of(AdapterKind::UniV2Pair, tokens)?;
        let amounts = two_of(AdapterKind::UniV2Pair, amounts.to_vec())?;
        // The pair requires token_0 < token_1.
        let (tokens, amounts) = if tokens[0].address < tokens[1].address {
            (tokens, amounts)
        } else {
            let [a, b] = tokens;
            ([b, a], [amounts[1], amounts[0]])
        };
        let factory = env.register(FeesOffFactory, ());
        let pair = env.register(wasm, ());
        PairClient::new(env, &pair)
            .try_initialize(&factory, &tokens[0].address, &tokens[1].address)
            .map_err(call_error)?
            .map_err(call_error)?;
        let adapter = UniV2Pair {
            env: env.clone(),
            pair,
            tokens,
        };
        adapter.deposit(lp, &amounts)?;
        Ok(adapter)
    }

    fn client(&self) -> PairClient<'_> {
        PairClient::new(&self.env, &self.pair)
    }

    fn reported(&self, i: usize) -> i128 {
        self.tokens[i].client(&self.env).balance(&self.pair)
    }
}

/// Soroswap library `get_amount_out`: a 0.3% fee rounded up, then the
/// constant-product quote. Matching the target's own router math keeps
/// rounding from being mistaken for a pool failure.
fn amount_out(amount_in: i128, reserve_in: i128, reserve_out: i128) -> i128 {
    if amount_in <= 0 || reserve_in <= 0 || reserve_out <= 0 {
        return 0;
    }
    let fee = (amount_in * 3 + 999) / 1000;
    let in_less_fee = amount_in - fee;
    in_less_fee * reserve_out / (reserve_in + in_less_fee)
}

impl PoolAdapter for UniV2Pair {
    fn accounting(&self) -> Accounting {
        Accounting::BalanceBased
    }

    fn address(&self) -> &Address {
        &self.pair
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
        let reserves = self.books();
        if !self.tokens[token_in].transfer(&self.env, user, &self.pair, amount) {
            return Err("transfer into the pair failed".into());
        }
        let received = self.reported(token_in) - reserves[token_in];
        let out = if token_in == token_out {
            // Ask for everything back: the pair must refuse a free round trip.
            received
        } else {
            amount_out(received, reserves[token_in], reserves[token_out])
        };
        let mut outs = [0, 0];
        outs[token_out] = out;
        self.client()
            .try_swap(&outs[0], &outs[1], user)
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(out)
    }

    fn deposit(&self, user: &Address, amounts: &[i128]) -> Result<(), CallError> {
        let amounts = two_of(AdapterKind::UniV2Pair, amounts.to_vec())?;
        for (token, amount) in self.tokens.iter().zip(amounts) {
            if !token.transfer(&self.env, user, &self.pair, amount) {
                return Err("transfer into the pair failed".into());
            }
        }
        self.client()
            .try_deposit(user)
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(())
    }

    fn withdraw(&self, user: &Address, share_bps: i128) -> Result<(), CallError> {
        let shares = self.client().balance(user) * share_bps / 10_000;
        self.client()
            .try_transfer(user, &self.pair, &shares)
            .map_err(call_error)?
            .map_err(call_error)?;
        self.client()
            .try_withdraw(user)
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(())
    }

    fn books(&self) -> Vec<i128> {
        let (r0, r1) = self.client().get_reserves();
        vec![r0, r1]
    }

    fn resync(&self) -> Result<(), CallError> {
        self.client()
            .try_sync()
            .map_err(call_error)?
            .map_err(call_error)
    }

    fn skim(&self, to: &Address) -> Option<Result<(), CallError>> {
        Some(
            self.client()
                .try_skim(to)
                .map_err(call_error)
                .and_then(|inner| inner.map_err(call_error)),
        )
    }
}
