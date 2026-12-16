use soroban_sdk::{contracttype, Address, Env, String};

use crate::Class;

const DAY_IN_LEDGERS: u32 = 17_280;
const BUMP: u32 = 30 * DAY_IN_LEDGERS;
const THRESHOLD: u32 = BUMP - DAY_IN_LEDGERS;

#[contracttype]
#[derive(Clone)]
pub struct Config {
    pub admin: Address,
    pub class: Class,
    pub param: i128,
    pub name: String,
    pub symbol: String,
}

#[contracttype]
#[derive(Clone)]
pub struct AllowanceValue {
    pub amount: i128,
    pub live_until_ledger: u32,
}

#[contracttype]
enum Key {
    Config,
    Balance(Address),
    Frozen(Address),
    Allowance(Address, Address),
}

pub fn write_config(env: &Env, config: &Config) {
    env.storage().instance().set(&Key::Config, config);
    env.storage().instance().extend_ttl(THRESHOLD, BUMP);
}

pub fn config(env: &Env) -> Config {
    env.storage().instance().extend_ttl(THRESHOLD, BUMP);
    env.storage()
        .instance()
        .get(&Key::Config)
        .expect("constructor sets the config")
}

pub fn balance(env: &Env, id: &Address) -> i128 {
    let key = Key::Balance(id.clone());
    let value = env.storage().persistent().get(&key);
    if value.is_some() {
        env.storage().persistent().extend_ttl(&key, THRESHOLD, BUMP);
    }
    value.unwrap_or(0)
}

pub fn set_balance(env: &Env, id: &Address, amount: i128) {
    let key = Key::Balance(id.clone());
    env.storage().persistent().set(&key, &amount);
    env.storage().persistent().extend_ttl(&key, THRESHOLD, BUMP);
}

pub fn is_frozen(env: &Env, id: &Address) -> bool {
    env.storage()
        .persistent()
        .get(&Key::Frozen(id.clone()))
        .unwrap_or(false)
}

pub fn set_frozen(env: &Env, id: &Address, frozen: bool) {
    let key = Key::Frozen(id.clone());
    if frozen {
        env.storage().persistent().set(&key, &true);
        env.storage().persistent().extend_ttl(&key, THRESHOLD, BUMP);
    } else {
        env.storage().persistent().remove(&key);
    }
}

pub fn allowance(env: &Env, from: &Address, spender: &Address) -> AllowanceValue {
    let key = Key::Allowance(from.clone(), spender.clone());
    match env.storage().temporary().get::<_, AllowanceValue>(&key) {
        Some(value) if value.live_until_ledger >= env.ledger().sequence() => value,
        _ => AllowanceValue {
            amount: 0,
            live_until_ledger: 0,
        },
    }
}

pub fn set_allowance(env: &Env, from: &Address, spender: &Address, value: &AllowanceValue) {
    let key = Key::Allowance(from.clone(), spender.clone());
    env.storage().temporary().set(&key, value);
    let ledger = env.ledger().sequence();
    if value.amount > 0 && value.live_until_ledger > ledger {
        let live_for = value.live_until_ledger - ledger;
        env.storage()
            .temporary()
            .extend_ttl(&key, live_for, live_for);
    }
}
