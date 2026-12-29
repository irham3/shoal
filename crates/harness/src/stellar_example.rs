//! The liquidity pool from Stellar's `soroban-examples`: its interface and
//! the adapter.

use soroban_sdk::{contractclient, Address, Env};

use crate::{
    adapter::{call_error, two_of, Accounting, AdapterKind, CallError, ExactOut, PoolAdapter},
    asset::Asset,
};

/// Only the functions the harness calls are declared.
#[contractclient(name = "ExamplePoolClient")]
pub trait ExamplePoolInterface {
    fn deposit(env: Env, to: Address, desired_a: i128, min_a: i128, desired_b: i128, min_b: i128);
    fn swap(env: Env, to: Address, buy_a: bool, out: i128, in_max: i128);
    fn withdraw(
        env: Env,
        to: Address,
        share_amount: i128,
        min_a: i128,
        min_b: i128,
    ) -> (i128, i128);
    fn balance_shares(env: Env, user: Address) -> i128;
    fn get_rsrvs(env: Env) -> (i128, i128);
}

/// Adapter for the example pool. It only sells exact outputs, so an
/// exact-input swap asks for the most that the input can buy.
pub struct ExamplePool {
    env: Env,
    pool: Address,
    tokens: [Asset; 2],
    lp: Address,
}

impl ExamplePool {
    pub fn setup(
        env: &Env,
        wasm: &[u8],
        tokens: Vec<Asset>,
        lp: &Address,
        amounts: &[i128],
    ) -> Result<Self, CallError> {
        let mut tokens = two_of(AdapterKind::StellarExample, tokens)?;
        let mut amounts = two_of(AdapterKind::StellarExample, amounts.to_vec())?;
        // The pool requires token_a < token_b.
        if tokens[0].address > tokens[1].address {
            tokens.reverse();
            amounts.reverse();
        }
        let pool = env.register(wasm, (&tokens[0].address, &tokens[1].address));
        let adapter = ExamplePool {
            env: env.clone(),
            pool,
            tokens,
            lp: lp.clone(),
        };
        adapter.deposit(lp, &amounts)?;
        Ok(adapter)
    }

    fn client(&self) -> ExamplePoolClient<'_> {
        ExamplePoolClient::new(&self.env, &self.pool)
    }

    fn buy(
        &self,
        user: &Address,
        token_in: usize,
        token_out: usize,
        amount_out: i128,
        max_in: i128,
    ) -> Result<(), CallError> {
        if token_in == token_out {
            return Err("the pool has no way to name the same token twice".into());
        }
        self.client()
            .try_swap(user, &(token_out == 0), &amount_out, &max_in)
            .map_err(call_error)?
            .map_err(call_error)
    }
}

/// The largest output whose price, by the pool's own formula
/// `reserve_in * out * 1000 / ((reserve_out - out) * 997) + 1`, is at most
/// `amount_in`. `None` when the reserves cannot price it.
fn amount_out(amount_in: i128, reserve_in: i128, reserve_out: i128) -> Option<i128> {
    let in_less_fee = amount_in.checked_mul(997)?;
    let denominator = reserve_in.checked_mul(1000)?.checked_add(in_less_fee)?;
    // The price rounds down before adding 1, so the exact quote must stay
    // strictly below `amount_in`.
    in_less_fee
        .checked_mul(reserve_out)?
        .checked_sub(1)?
        .checked_div(denominator)
}

impl PoolAdapter for ExamplePool {
    fn accounting(&self) -> Accounting {
        Accounting::BalanceBased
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
        let reserves = self.books();
        let out = amount_out(amount, reserves[token_in], reserves[token_out])
            .ok_or("the reserves cannot price this amount")?;
        self.buy(user, token_in, token_out, out, amount)?;
        Ok(out)
    }

    fn exact_out(&self) -> Option<&dyn ExactOut> {
        Some(self)
    }

    fn deposit(&self, user: &Address, amounts: &[i128]) -> Result<(), CallError> {
        let [a, b] = two_of(AdapterKind::StellarExample, amounts.to_vec())?;
        self.client()
            .try_deposit(user, &a, &0, &b, &0)
            .map_err(call_error)?
            .map_err(call_error)
    }

    fn withdraw(&self, user: &Address, share_bps: i128) -> Result<(), CallError> {
        let shares = self.client().balance_shares(user) * share_bps / 10_000;
        self.client()
            .try_withdraw(user, &shares, &0, &0)
            .map_err(call_error)?
            .map_err(call_error)?;
        Ok(())
    }

    fn books(&self) -> Vec<i128> {
        let (a, b) = self.client().get_rsrvs();
        vec![a, b]
    }

    /// Withdrawing zero shares pays nothing and stores the current balances as
    /// reserves. Anyone can do it, with or without shares.
    fn resync(&self) -> Result<(), CallError> {
        self.withdraw(&self.lp, 0)
    }

    fn skim(&self, _to: &Address) -> Option<Result<(), CallError>> {
        None
    }
}

impl ExactOut for ExamplePool {
    fn swap_exact_out(
        &self,
        user: &Address,
        token_in: usize,
        token_out: usize,
        amount_out: i128,
        max_in: Option<i128>,
    ) -> Result<(), CallError> {
        self.buy(
            user,
            token_in,
            token_out,
            amount_out,
            max_in.unwrap_or(i128::MAX),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::amount_out;

    /// The pool's own price for `out`.
    fn price(out: i128, reserve_in: i128, reserve_out: i128) -> i128 {
        reserve_in * out * 1000 / ((reserve_out - out) * 997) + 1
    }

    #[test]
    fn amount_out_is_the_most_the_input_buys() {
        for (amount, a, b) in [(1_000, 50_000, 70_000), (999_999, 10_000_000, 3_000_000)] {
            let out = amount_out(amount, a, b).unwrap();
            assert!(price(out, a, b) <= amount);
            assert!(price(out + 1, a, b) > amount);
        }
        assert_eq!(amount_out(i128::MAX, 1, 1), None);
    }
}
