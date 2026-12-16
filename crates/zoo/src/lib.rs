//! The token zoo: one SEP-41 contract whose misbehavior is chosen at
//! construction.
//!
//! Every deployment carries one [`Class`]. Apart from that class, the token is
//! an ordinary SEP-41 token with allowances, burns and events. `mint` is open
//! to anyone, so a testnet deployment works as a faucet for adversarial tokens.
//!
//! This contract is for tests and testnet only. It is broken on purpose.
#![no_std]

mod class;
mod storage;

#[cfg(test)]
mod test;

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, panic_with_error, token, Address, Env,
    MuxedAddress, String,
};

pub use class::Class;
use storage::{AllowanceValue, Config};

/// One basis point is 1/10,000.
pub const BPS: i128 = 10_000;

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ZooError {
    NegativeAmount = 1,
    InsufficientBalance = 2,
    InsufficientAllowance = 3,
    Frozen = 4,
    NotThisClass = 5,
    BadParam = 6,
    BadExpiration = 7,
}

#[contractevent(data_format = "single-value")]
pub struct Transfer {
    #[topic]
    pub from: Address,
    #[topic]
    pub to: Address,
    pub amount: i128,
}

#[contractevent(data_format = "single-value")]
pub struct Mint {
    #[topic]
    pub to: Address,
    pub amount: i128,
}

#[contractevent(data_format = "single-value")]
pub struct Burn {
    #[topic]
    pub from: Address,
    pub amount: i128,
}

#[contractevent(data_format = "vec")]
pub struct Approve {
    #[topic]
    pub from: Address,
    #[topic]
    pub spender: Address,
    pub amount: i128,
    pub live_until_ledger: u32,
}

#[contractevent(data_format = "single-value")]
pub struct Clawback {
    #[topic]
    pub from: Address,
    pub amount: i128,
}

#[contractevent(data_format = "single-value")]
pub struct SetAuthorized {
    #[topic]
    pub id: Address,
    pub authorize: bool,
}

#[contract]
pub struct ZooToken;

#[contractimpl]
impl ZooToken {
    /// `param` is in basis points and only read by `FeeOnTransfer` (share
    /// burned per transfer) and `BalanceLiar` (share over-reported).
    pub fn __constructor(
        env: Env,
        admin: Address,
        class: Class,
        param: i128,
        name: String,
        symbol: String,
    ) {
        if !(0..=BPS).contains(&param) {
            panic_with_error!(&env, ZooError::BadParam);
        }
        storage::write_config(
            &env,
            &Config {
                admin,
                class,
                param,
                name,
                symbol,
            },
        );
    }

    pub fn class(env: Env) -> Class {
        storage::config(&env).class
    }

    pub fn param(env: Env) -> i128 {
        storage::config(&env).param
    }

    pub fn admin(env: Env) -> Address {
        storage::config(&env).admin
    }

    /// Open faucet: anyone can mint any amount to anyone.
    pub fn mint(env: Env, to: Address, amount: i128) {
        check_nonnegative(&env, amount);
        storage::set_balance(&env, &to, storage::balance(&env, &to) + amount);
        Mint { to, amount }.publish(&env);
    }

    /// What `id` can actually move. Equal to `balance` for every class except
    /// `BalanceLiar`. Test harnesses use it as ground truth.
    pub fn spendable(env: Env, id: Address) -> i128 {
        storage::balance(&env, &id)
    }

    /// `RebaseUp` and `RebaseDown` only, admin only: change `holder`'s balance
    /// by `delta` without a transfer and without an event. `RebaseUp` takes a
    /// positive delta, `RebaseDown` a negative one, floored at zero.
    pub fn rebase(env: Env, holder: Address, delta: i128) {
        let config = storage::config(&env);
        config.admin.require_auth();
        let allowed = match config.class {
            Class::RebaseUp => delta >= 0,
            Class::RebaseDown => delta <= 0,
            _ => false,
        };
        if !allowed {
            panic_with_error!(&env, ZooError::NotThisClass);
        }
        let next = (storage::balance(&env, &holder) + delta).max(0);
        storage::set_balance(&env, &holder, next);
    }

    /// `Freezable` only, admin only: block or unblock transfers from and to `id`.
    pub fn freeze(env: Env, id: Address, frozen: bool) {
        let config = require_class(&env, Class::Freezable);
        config.admin.require_auth();
        storage::set_frozen(&env, &id, frozen);
        SetAuthorized {
            id,
            authorize: !frozen,
        }
        .publish(&env);
    }

    pub fn frozen(env: Env, id: Address) -> bool {
        storage::is_frozen(&env, &id)
    }

    /// `Seizable` only, admin only: move up to `amount` from `from` to the admin.
    pub fn seize(env: Env, from: Address, amount: i128) {
        let config = require_class(&env, Class::Seizable);
        config.admin.require_auth();
        check_nonnegative(&env, amount);
        let held = storage::balance(&env, &from);
        let taken = amount.min(held);
        storage::set_balance(&env, &from, held - taken);
        storage::set_balance(
            &env,
            &config.admin,
            storage::balance(&env, &config.admin) + taken,
        );
        Clawback {
            from,
            amount: taken,
        }
        .publish(&env);
    }
}

#[contractimpl]
impl token::TokenInterface for ZooToken {
    fn allowance(env: Env, from: Address, spender: Address) -> i128 {
        storage::allowance(&env, &from, &spender).amount
    }

    fn approve(env: Env, from: Address, spender: Address, amount: i128, live_until_ledger: u32) {
        from.require_auth();
        check_nonnegative(&env, amount);
        if amount > 0 && live_until_ledger < env.ledger().sequence() {
            panic_with_error!(&env, ZooError::BadExpiration);
        }
        storage::set_allowance(
            &env,
            &from,
            &spender,
            &AllowanceValue {
                amount,
                live_until_ledger,
            },
        );
        Approve {
            from,
            spender,
            amount,
            live_until_ledger,
        }
        .publish(&env);
    }

    fn balance(env: Env, id: Address) -> i128 {
        let real = storage::balance(&env, &id);
        let config = storage::config(&env);
        match config.class {
            Class::BalanceLiar => real + real * config.param / BPS,
            _ => real,
        }
    }

    fn transfer(env: Env, from: Address, to: MuxedAddress, amount: i128) {
        from.require_auth();
        if skips_quietly(&env, amount) {
            return;
        }
        move_tokens(&env, &from, &to.address(), amount);
    }

    fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128) {
        spender.require_auth();
        if skips_quietly(&env, amount) {
            return;
        }
        spend_allowance(&env, &from, &spender, amount);
        move_tokens(&env, &from, &to, amount);
    }

    fn burn(env: Env, from: Address, amount: i128) {
        from.require_auth();
        burn_tokens(&env, &from, amount);
    }

    fn burn_from(env: Env, spender: Address, from: Address, amount: i128) {
        spender.require_auth();
        spend_allowance(&env, &from, &spender, amount);
        burn_tokens(&env, &from, amount);
    }

    fn decimals(env: Env) -> u32 {
        storage::config(&env).class.decimals()
    }

    fn name(env: Env) -> String {
        storage::config(&env).name
    }

    fn symbol(env: Env) -> String {
        storage::config(&env).symbol
    }
}

fn check_nonnegative(env: &Env, amount: i128) {
    if amount < 0 {
        panic_with_error!(env, ZooError::NegativeAmount);
    }
}

/// `TransferReturnsQuietly` returns from a negative transfer without moving
/// anything or failing, like the Ultra yield tokens in the 2026-12-06 Aquarius
/// incident. There, the pool had first turned an unvalidated swap input into
/// the negative amount.
fn skips_quietly(env: &Env, amount: i128) -> bool {
    amount < 0 && storage::config(env).class == Class::TransferReturnsQuietly
}

fn require_class(env: &Env, class: Class) -> Config {
    let config = storage::config(env);
    if config.class != class {
        panic_with_error!(env, ZooError::NotThisClass);
    }
    config
}

fn spend_allowance(env: &Env, from: &Address, spender: &Address, amount: i128) {
    check_nonnegative(env, amount);
    let mut allowance = storage::allowance(env, from, spender);
    if allowance.amount < amount {
        panic_with_error!(env, ZooError::InsufficientAllowance);
    }
    if amount > 0 {
        allowance.amount -= amount;
        storage::set_allowance(env, from, spender, &allowance);
    }
}

/// The one place where class behavior touches a transfer.
fn move_tokens(env: &Env, from: &Address, to: &Address, amount: i128) {
    check_nonnegative(env, amount);
    let config = storage::config(env);
    if config.class == Class::Freezable
        && (storage::is_frozen(env, from) || storage::is_frozen(env, to))
    {
        panic_with_error!(env, ZooError::Frozen);
    }
    let held = storage::balance(env, from);
    let sent = match config.class {
        Class::TransferReturnsQuietly => amount.min(held),
        _ if held < amount => panic_with_error!(env, ZooError::InsufficientBalance),
        _ => amount,
    };
    let burned = match config.class {
        Class::FeeOnTransfer => sent * config.param / BPS,
        _ => 0,
    };
    storage::set_balance(env, from, held - sent);
    storage::set_balance(env, to, storage::balance(env, to) + sent - burned);
    Transfer {
        from: from.clone(),
        to: to.clone(),
        amount: sent - burned,
    }
    .publish(env);
    if burned > 0 {
        Burn {
            from: from.clone(),
            amount: burned,
        }
        .publish(env);
    }
}

fn burn_tokens(env: &Env, from: &Address, amount: i128) {
    check_nonnegative(env, amount);
    let held = storage::balance(env, from);
    if held < amount {
        panic_with_error!(env, ZooError::InsufficientBalance);
    }
    storage::set_balance(env, from, held - amount);
    Burn {
        from: from.clone(),
        amount,
    }
    .publish(env);
}
