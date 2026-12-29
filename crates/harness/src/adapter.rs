//! The interface every pool under test is driven through.

use std::panic::AssertUnwindSafe;

use soroban_env_host::testutils::call_with_suppressed_panic_hook;
use soroban_sdk::{Address, Env};

use crate::{
    aquarius::AquariusPool, asset::Asset, comet::BalancerV1, curve::CurveStableSwap,
    layout::equal_weights, naive::NaivePool, stellar_example::ExamplePool, univ2::UniV2Pair,
};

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

/// A pool of two or more tokens the harness can drive. Token indexes refer
/// to the `tokens()` order, and every per-token slice has one entry per token.
pub trait PoolAdapter {
    fn accounting(&self) -> Accounting;
    fn address(&self) -> &Address;
    fn tokens(&self) -> &[Asset];

    /// Sells `amount` of token `token_in` for token `token_out`. Both may be
    /// the same index. Returns the amount the pool says it paid out.
    fn swap(
        &self,
        user: &Address,
        token_in: usize,
        token_out: usize,
        amount: i128,
    ) -> Result<i128, CallError>;

    /// The pool's exact-output swap, if it has one.
    fn exact_out(&self) -> Option<&dyn ExactOut> {
        None
    }

    /// Adds liquidity worth up to `amounts` of each token.
    fn deposit(&self, user: &Address, amounts: &[i128]) -> Result<(), CallError>;

    /// Removes `share_bps` basis points of `user`'s liquidity.
    fn withdraw(&self, user: &Address, share_bps: i128) -> Result<(), CallError>;

    /// Reserves as the pool has recorded them.
    fn books(&self) -> Vec<i128>;

    /// Permissionless resync of books to balances (`gulp`, `sync`), if any.
    fn resync(&self) -> Result<(), CallError>;

    /// Permissionless payout of any surplus to `to` (`skim`), if the pool has it.
    fn skim(&self, to: &Address) -> Option<Result<(), CallError>>;

    /// The pool's own virtual price (value of one LP share), for pools whose
    /// curve is not a weighted product. I2 then checks that a swap does not
    /// lower it. `None` keeps the weighted product check.
    fn virtual_price(&self) -> Option<i128> {
        None
    }
}

/// Pools where the trader names the amount to receive and a maximum to pay.
pub trait ExactOut {
    /// Buys `amount_out` of token `token_out`, paying at most `max_in` of
    /// token `token_in`. `None` sends the largest maximum the pool's argument
    /// type can hold, far beyond any balance.
    fn swap_exact_out(
        &self,
        user: &Address,
        token_in: usize,
        token_out: usize,
        amount_out: i128,
        max_in: Option<i128>,
    ) -> Result<(), CallError>;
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
    /// Curve StableSwap plain pools, deployed through Curve's factory.
    CurveStableSwap,
    /// Aquarius constant-product pools.
    Aquarius,
    /// The liquidity pool from Stellar's `soroban-examples`.
    StellarExample,
}

impl AdapterKind {
    pub const ALL: [AdapterKind; 6] = [
        AdapterKind::BalancerV1,
        AdapterKind::UniV2Pair,
        AdapterKind::NaivePool,
        AdapterKind::CurveStableSwap,
        AdapterKind::Aquarius,
        AdapterKind::StellarExample,
    ];

    pub fn name(self) -> &'static str {
        match self {
            AdapterKind::BalancerV1 => "balancer-v1",
            AdapterKind::UniV2Pair => "univ2-pair",
            AdapterKind::NaivePool => "naive-pool",
            AdapterKind::CurveStableSwap => "curve-stableswap",
            AdapterKind::Aquarius => "aquarius",
            AdapterKind::StellarExample => "stellar-example",
        }
    }

    pub fn from_name(name: &str) -> Option<AdapterKind> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// Whether this kind of pool can be set up with these relative weights,
    /// one per token.
    pub fn check_weights(self, weights: &[i128]) -> Result<(), CallError> {
        let (counts, what) = match self {
            AdapterKind::BalancerV1 => return Ok(()),
            AdapterKind::CurveStableSwap => (2..=3, "two or three tokens"),
            AdapterKind::UniV2Pair
            | AdapterKind::NaivePool
            | AdapterKind::Aquarius
            | AdapterKind::StellarExample => (2..=2, "two tokens"),
        };
        if counts.contains(&weights.len()) && equal_weights(weights) {
            Ok(())
        } else {
            Err(format!("{} pools take {what} at equal weight", self.name()))
        }
    }

    /// Deploys `wasm` with `tokens` at relative `weights` and seeds it from
    /// `lp` with `amounts` of each token. `lp` must already hold the tokens.
    /// Only Balancer v1 pools take uneven weights.
    pub fn setup(
        self,
        env: &Env,
        wasm: &[u8],
        tokens: Vec<Asset>,
        weights: &[i128],
        lp: &Address,
        amounts: &[i128],
    ) -> Result<Box<dyn PoolAdapter>, CallError> {
        self.check_weights(weights)?;
        // Registering a contract has no fallible variant in the SDK: it panics
        // on a malformed wasm and on constructor arguments that do not fit.
        let build = || -> Result<Box<dyn PoolAdapter>, CallError> {
            Ok(match self {
                AdapterKind::BalancerV1 => {
                    Box::new(BalancerV1::setup(env, wasm, tokens, weights, lp, amounts)?)
                }
                AdapterKind::UniV2Pair => {
                    Box::new(UniV2Pair::setup(env, wasm, tokens, lp, amounts)?)
                }
                AdapterKind::NaivePool => {
                    Box::new(NaivePool::setup(env, wasm, tokens, lp, amounts)?)
                }
                AdapterKind::CurveStableSwap => {
                    Box::new(CurveStableSwap::setup(env, wasm, tokens, lp, amounts)?)
                }
                AdapterKind::Aquarius => {
                    Box::new(AquariusPool::setup(env, wasm, tokens, lp, amounts)?)
                }
                AdapterKind::StellarExample => {
                    Box::new(ExamplePool::setup(env, wasm, tokens, lp, amounts)?)
                }
            })
        };
        call_with_suppressed_panic_hook(AssertUnwindSafe(build))
            .unwrap_or_else(|_| Err(format!("the wasm does not load as a {} pool", self.name())))
    }
}

/// Whether a compiled contract exports `function`. Contract wasm carries its
/// function names as plain text, so an older build without one is told apart
/// from a build that rejects the call.
pub fn exports(wasm: &[u8], function: &str) -> bool {
    wasm.windows(function.len())
        .any(|bytes| bytes == function.as_bytes())
}

/// Splits the tokens of a pool that only takes two, or explains why not.
pub fn two_of<T>(kind: AdapterKind, items: Vec<T>) -> Result<[T; 2], CallError> {
    let found = items.len();
    <[T; 2]>::try_from(items)
        .map_err(|_| format!("{} pools take exactly two tokens, got {found}", kind.name()))
}

/// Formats a failed contract call for a report.
pub fn call_error<E: core::fmt::Debug>(err: E) -> CallError {
    format!("{err:?}")
}
