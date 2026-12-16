//! The interface every pool under test is driven through.

use soroban_sdk::{Address, Env};

use crate::{asset::Asset, comet::BalancerV1, naive::NaivePool, univ2::UniV2Pair};

/// How a pool knows its reserves.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Accounting {
    /// The pool keeps its own books and updates them on every action.
    Internal,
    /// The pool reads token balances and stores them as reserves.
    BalanceBased,
}

/// Why a pool call did not go through. The text is for reports only.
pub type CallError = std::string::String;

/// A two-token pool the harness can drive. Index 0 and 1 refer to the
/// `tokens()` order.
pub trait PoolAdapter {
    fn accounting(&self) -> Accounting;
    fn address(&self) -> &Address;
    fn tokens(&self) -> &[Asset; 2];

    /// Sells `amount` of token `token_in` for token `token_out`. Both may be
    /// the same index. Returns the amount the pool says it paid out.
    fn swap(
        &self,
        user: &Address,
        token_in: usize,
        token_out: usize,
        amount: i128,
    ) -> Result<i128, CallError>;

    /// Adds liquidity worth up to `amounts` of each token.
    fn deposit(&self, user: &Address, amounts: [i128; 2]) -> Result<(), CallError>;

    /// Removes `share_bps` basis points of `user`'s liquidity.
    fn withdraw(&self, user: &Address, share_bps: i128) -> Result<(), CallError>;

    /// Reserves as the pool has recorded them.
    fn books(&self) -> [i128; 2];

    /// Permissionless resync of books to balances (`gulp`, `sync`), if any.
    fn resync(&self) -> Result<(), CallError>;

    /// Permissionless payout of any surplus to `to` (`skim`), if the pool has it.
    fn skim(&self, to: &Address) -> Option<Result<(), CallError>>;
}

/// The adapters the CLI knows by name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdapterKind {
    /// Comet and other Balancer v1 ports.
    BalancerV1,
    /// Soroswap pair and other Uniswap V2 style pairs.
    UniV2Pair,
    /// `fixtures/naive-pool`, deliberately vulnerable.
    NaivePool,
}

impl AdapterKind {
    pub const ALL: [AdapterKind; 3] = [
        AdapterKind::BalancerV1,
        AdapterKind::UniV2Pair,
        AdapterKind::NaivePool,
    ];

    pub fn name(self) -> &'static str {
        match self {
            AdapterKind::BalancerV1 => "balancer-v1",
            AdapterKind::UniV2Pair => "univ2-pair",
            AdapterKind::NaivePool => "naive-pool",
        }
    }

    pub fn from_name(name: &str) -> Option<AdapterKind> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// Deploys `wasm` and seeds it from `lp` with `amounts` of each token.
    /// `lp` must already hold the tokens.
    pub fn setup(
        self,
        env: &Env,
        wasm: &[u8],
        tokens: [Asset; 2],
        lp: &Address,
        amounts: [i128; 2],
    ) -> Result<Box<dyn PoolAdapter>, CallError> {
        Ok(match self {
            AdapterKind::BalancerV1 => Box::new(BalancerV1::setup(env, wasm, tokens, lp, amounts)?),
            AdapterKind::UniV2Pair => Box::new(UniV2Pair::setup(env, wasm, tokens, lp, amounts)?),
            AdapterKind::NaivePool => Box::new(NaivePool::setup(env, wasm, tokens, lp, amounts)?),
        })
    }
}

/// Formats a failed contract call for a report.
pub fn call_error<E: core::fmt::Debug>(err: E) -> CallError {
    format!("{err:?}")
}
