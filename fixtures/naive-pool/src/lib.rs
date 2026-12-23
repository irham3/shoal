//! A two-token constant-product pool with its own books and two swap bugs, kept
//! on purpose. Test target only: see README.md.
#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, token, Address, Env,
};

const DAY_IN_LEDGERS: u32 = 17_280;
const BUMP: u32 = 30 * DAY_IN_LEDGERS;
const THRESHOLD: u32 = BUMP - DAY_IN_LEDGERS;

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum PoolError {
    NotAPoolToken = 1,
    NonPositiveAmount = 2,
    InsufficientShares = 3,
    Slippage = 4,
    EmptyPool = 5,
    SameToken = 6,
}

#[contracttype]
enum Key {
    TokenA,
    TokenB,
    Reserve(Address),
    Shares(Address),
    TotalShares,
}

#[contract]
pub struct NaivePool;

#[contractimpl]
impl NaivePool {
    pub fn __constructor(env: Env, token_a: Address, token_b: Address) {
        env.storage().instance().set(&Key::TokenA, &token_a);
        env.storage().instance().set(&Key::TokenB, &token_b);
        bump(&env);
    }

    /// Pulls `amount_a` and `amount_b` from `user` and mints shares. The first
    /// deposit sets the price; later ones get shares for the smaller ratio.
    pub fn deposit(env: Env, user: Address, amount_a: i128, amount_b: i128) -> i128 {
        user.require_auth();
        bump(&env);
        if amount_a <= 0 || amount_b <= 0 {
            panic_with_error!(&env, PoolError::NonPositiveAmount);
        }
        let (a, b) = tokens(&env);
        let (ra, rb) = (reserve(&env, &a), reserve(&env, &b));
        let total = total_shares(&env);
        let minted = if total == 0 {
            amount_a.min(amount_b)
        } else {
            (amount_a * total / ra).min(amount_b * total / rb)
        };
        pull(&env, &a, &user, amount_a);
        pull(&env, &b, &user, amount_b);
        set_reserve(&env, &a, ra + amount_a);
        set_reserve(&env, &b, rb + amount_b);
        set_shares(&env, &user, shares(&env, &user) + minted);
        env.storage()
            .instance()
            .set(&Key::TotalShares, &(total + minted));
        minted
    }

    /// Burns `amount` of `user`'s shares and pays out both tokens pro rata.
    pub fn withdraw(env: Env, user: Address, amount: i128) -> (i128, i128) {
        user.require_auth();
        bump(&env);
        let held = shares(&env, &user);
        if amount <= 0 || amount > held {
            panic_with_error!(&env, PoolError::InsufficientShares);
        }
        let (a, b) = tokens(&env);
        let total = total_shares(&env);
        let (ra, rb) = (reserve(&env, &a), reserve(&env, &b));
        let (out_a, out_b) = (ra * amount / total, rb * amount / total);
        set_shares(&env, &user, held - amount);
        env.storage()
            .instance()
            .set(&Key::TotalShares, &(total - amount));
        set_reserve(&env, &a, ra - out_a);
        set_reserve(&env, &b, rb - out_b);
        push(&env, &a, &user, out_a);
        push(&env, &b, &user, out_b);
        (out_a, out_b)
    }

    /// Sells `amount_in` of `token_in` for `token_out` with a 0.3% fee.
    ///
    /// BUG, kept on purpose: nothing checks `token_in != token_out`. With the
    /// same token, the second `set_reserve` overwrites the first and the books
    /// lose `amount_in`. The fix is one line; see docs/hardening.md.
    pub fn swap(
        env: Env,
        user: Address,
        token_in: Address,
        token_out: Address,
        amount_in: i128,
        min_out: i128,
    ) -> i128 {
        user.require_auth();
        bump(&env);
        check_pool_token(&env, &token_in);
        check_pool_token(&env, &token_out);
        if amount_in <= 0 {
            panic_with_error!(&env, PoolError::NonPositiveAmount);
        }
        let reserve_in = reserve(&env, &token_in);
        let reserve_out = reserve(&env, &token_out);
        if reserve_in == 0 || reserve_out == 0 {
            panic_with_error!(&env, PoolError::EmptyPool);
        }
        let with_fee = amount_in * 997;
        let out = with_fee * reserve_out / (reserve_in * 1000 + with_fee);
        if out < min_out {
            panic_with_error!(&env, PoolError::Slippage);
        }
        pull(&env, &token_in, &user, amount_in);
        push(&env, &token_out, &user, out);
        set_reserve(&env, &token_in, reserve_in + amount_in);
        set_reserve(&env, &token_out, reserve_out - out);
        out
    }

    /// Buys `amount_out` of `token_out` for at most `max_in` of `token_in`:
    /// takes the maximum up front and refunds what the swap did not use.
    ///
    /// BUG, kept on purpose: `max_in` is unsigned and nothing checks that it
    /// fits the signed amounts tokens use. An oversized maximum turns into a
    /// negative transfer, and so does the refund. A token that quietly ignores
    /// negative transfers then lets the trader pay nothing. The fix is one
    /// line; see docs/hardening.md.
    pub fn swap_exact_out(
        env: Env,
        user: Address,
        token_in: Address,
        token_out: Address,
        amount_out: i128,
        max_in: u128,
    ) -> i128 {
        user.require_auth();
        bump(&env);
        check_pool_token(&env, &token_in);
        check_pool_token(&env, &token_out);
        if token_in == token_out {
            panic_with_error!(&env, PoolError::SameToken);
        }
        let reserve_in = reserve(&env, &token_in);
        let reserve_out = reserve(&env, &token_out);
        if amount_out <= 0 || amount_out >= reserve_out {
            panic_with_error!(&env, PoolError::NonPositiveAmount);
        }
        let paid = reserve_in * amount_out * 1000 / ((reserve_out - amount_out) * 997) + 1;
        if paid as u128 > max_in {
            panic_with_error!(&env, PoolError::Slippage);
        }
        pull(&env, &token_in, &user, max_in as i128);
        push(&env, &token_in, &user, (max_in - paid as u128) as i128);
        push(&env, &token_out, &user, amount_out);
        set_reserve(&env, &token_in, reserve_in + paid);
        set_reserve(&env, &token_out, reserve_out - amount_out);
        paid
    }

    /// Sets the books to the pool's token balances. Anyone can call it.
    pub fn sync(env: Env) {
        bump(&env);
        let (a, b) = tokens(&env);
        let here = env.current_contract_address();
        for t in [a, b] {
            let held = token::TokenClient::new(&env, &t).balance(&here);
            set_reserve(&env, &t, held);
        }
    }

    pub fn reserves(env: Env) -> (i128, i128) {
        let (a, b) = tokens(&env);
        (reserve(&env, &a), reserve(&env, &b))
    }

    pub fn shares(env: Env, user: Address) -> i128 {
        shares(&env, &user)
    }

    pub fn total_shares(env: Env) -> i128 {
        total_shares(&env)
    }
}

fn bump(env: &Env) {
    env.storage().instance().extend_ttl(THRESHOLD, BUMP);
}

fn tokens(env: &Env) -> (Address, Address) {
    let store = env.storage().instance();
    (
        store.get(&Key::TokenA).expect("constructor sets token A"),
        store.get(&Key::TokenB).expect("constructor sets token B"),
    )
}

fn check_pool_token(env: &Env, t: &Address) {
    let (a, b) = tokens(env);
    if *t != a && *t != b {
        panic_with_error!(env, PoolError::NotAPoolToken);
    }
}

fn reserve(env: &Env, t: &Address) -> i128 {
    env.storage()
        .instance()
        .get(&Key::Reserve(t.clone()))
        .unwrap_or(0)
}

fn set_reserve(env: &Env, t: &Address, amount: i128) {
    env.storage()
        .instance()
        .set(&Key::Reserve(t.clone()), &amount);
}

fn total_shares(env: &Env) -> i128 {
    env.storage().instance().get(&Key::TotalShares).unwrap_or(0)
}

fn shares(env: &Env, user: &Address) -> i128 {
    let key = Key::Shares(user.clone());
    let value = env.storage().persistent().get(&key);
    if value.is_some() {
        env.storage().persistent().extend_ttl(&key, THRESHOLD, BUMP);
    }
    value.unwrap_or(0)
}

fn set_shares(env: &Env, user: &Address, amount: i128) {
    let key = Key::Shares(user.clone());
    env.storage().persistent().set(&key, &amount);
    env.storage().persistent().extend_ttl(&key, THRESHOLD, BUMP);
}

fn pull(env: &Env, t: &Address, from: &Address, amount: i128) {
    token::TokenClient::new(env, t).transfer(from, env.current_contract_address(), &amount);
}

fn push(env: &Env, t: &Address, to: &Address, amount: i128) {
    token::TokenClient::new(env, t).transfer(&env.current_contract_address(), to, &amount);
}

#[cfg(test)]
mod test;
