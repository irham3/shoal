//! The four pool invariants and the checks behind them.

use crate::adapter::Accounting;

/// The invariants, numbered as in the README.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Invariant {
    /// Setup of the pool with this token. Not an invariant; a setup failure
    /// means the other four were not checked.
    Setup,
    /// I1: the action under test keeps the books honest.
    Books,
    /// I2: a swap does not lower K, counted on what the pool really received.
    K,
    /// I3: an outside caller ends a sequence with no profit.
    Value,
    /// I4: after a permissionless resync the pool works again.
    Liveness,
}

impl Invariant {
    pub const CHECKED: [Invariant; 4] = [
        Invariant::Books,
        Invariant::K,
        Invariant::Value,
        Invariant::Liveness,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Invariant::Setup => "setup",
            Invariant::Books => "I1",
            Invariant::K => "I2",
            Invariant::Value => "I3",
            Invariant::Liveness => "I4",
        }
    }

    pub fn from_code(code: &str) -> Option<Invariant> {
        [Invariant::Setup]
            .into_iter()
            .chain(Self::CHECKED)
            .find(|inv| inv.code() == code)
    }
}

/// I1. `gap` is held minus recorded, per token, before and after one pool
/// action. Drift the token causes between actions (a rebase, a clawback) is
/// not the pool's doing, so I1 judges only what the action changed.
///
/// - Internal books: the action must leave the gap unchanged.
/// - Balance-based books: the action must not leave recorded above held, or
///   make an existing shortfall worse.
pub fn books_broken(accounting: Accounting, gap_before: &[i128], gap_after: &[i128]) -> bool {
    gap_before
        .iter()
        .zip(gap_after)
        .any(|(&before, &after)| match accounting {
            Accounting::Internal => after != before,
            Accounting::BalanceBased => after < 0 && after < before,
        })
}

/// I2. True when the weighted product of `after`, the product of each
/// balance raised to its weight, is below that of `before`. Comparing it is
/// comparing the sum of `w_i * ln(B_i)`, the Balancer v1 invariant; with
/// equal weights it is the constant product. The runner passes the reserves
/// a swap was priced on as `before`, and those reserves moved by the pool's
/// actual balance changes as `after`, so a token that delivers less than the
/// amount named shows up here. `weights` are the layout's small integers.
pub fn k_decreased(weights: &[i128], before: &[i128], after: &[i128]) -> bool {
    match (
        weighted_product(weights, before),
        weighted_product(weights, after),
    ) {
        (Some(b), Some(a)) => a < b,
        // Too large for i128: compare the ratio instead. Precision loss
        // only matters for changes far below one part in 10^12.
        _ => {
            weights
                .iter()
                .zip(before.iter().zip(after))
                .map(|(&w, (&b, &a))| (a as f64 / b as f64).powi(w as i32))
                .product::<f64>()
                < 1.0
        }
    }
}

fn weighted_product(weights: &[i128], values: &[i128]) -> Option<i128> {
    weights.iter().zip(values).try_fold(1i128, |acc, (&w, &v)| {
        acc.checked_mul(v.checked_pow(u32::try_from(w).ok()?)?)
    })
}

/// I3. The caller's change in held balances, valued in token 0 at the spot
/// price of the pool's held balances before the sequence. Token `i` is worth
/// `(B_0 / w_0) / (B_i / w_i)` of token 0. Tokens the pool held none of have
/// no price and are left out. Rounds toward zero, so dust from integer math
/// does not count as profit.
pub fn value_in_token0(weights: &[i128], delta: &[i128], held_before: &[i128]) -> i128 {
    let priced: Vec<usize> = (1..delta.len()).filter(|&i| held_before[i] != 0).collect();
    // Sum over the common denominator w_0 * prod(B_i) so the sum, not each
    // term, is rounded once.
    let exact = || {
        let balances = priced
            .iter()
            .try_fold(1i128, |acc, &i| acc.checked_mul(held_before[i]))?;
        let denominator = balances.checked_mul(weights[0])?;
        let mut numerator = delta[0].checked_mul(denominator)?;
        for &i in &priced {
            let term = delta[i]
                .checked_mul(held_before[0])?
                .checked_mul(weights[i])?
                .checked_mul(balances / held_before[i])?;
            numerator = numerator.checked_add(term)?;
        }
        Some(numerator / denominator)
    };
    exact().unwrap_or_else(|| {
        let others: f64 = priced
            .iter()
            .map(|&i| {
                delta[i] as f64 * (held_before[0] as f64 / weights[0] as f64)
                    / (held_before[i] as f64 / weights[i] as f64)
            })
            .sum();
        (delta[0] as f64 + others) as i128
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_books_must_not_move_against_holdings() {
        assert!(!books_broken(Accounting::Internal, &[5, 0], &[5, 0]));
        assert!(books_broken(Accounting::Internal, &[0, 0], &[10, 0]));
    }

    #[test]
    fn balance_based_books_may_lag_but_not_overstate() {
        assert!(!books_broken(Accounting::BalanceBased, &[0, 0], &[7, 0]));
        assert!(books_broken(Accounting::BalanceBased, &[0, 0], &[-1, 0]));
        assert!(!books_broken(Accounting::BalanceBased, &[-5, 0], &[-5, 0]));
    }

    #[test]
    fn k_comparison_survives_overflow() {
        assert!(k_decreased(&[1, 1], &[10, 10], &[9, 11]));
        assert!(!k_decreased(
            &[1, 1],
            &[i128::MAX / 2, 4],
            &[i128::MAX / 2, 5]
        ));
    }

    #[test]
    fn value_is_priced_at_the_starting_spot() {
        // Pool holds 100 A and 200 B, so 1 B is worth 0.5 A.
        assert_eq!(value_in_token0(&[1, 1], &[-10, 20], &[100, 200]), 0);
        assert_eq!(value_in_token0(&[1, 1], &[-10, 22], &[100, 200]), 1);
    }

    #[test]
    fn weighted_k_counts_each_balance_by_its_weight() {
        // 80/20: 10^4 * 10 = 100000. Moving 1 from the heavy token to the
        // light one loses more than the light token gains.
        assert!(k_decreased(&[4, 1], &[10, 10], &[9, 11]));
        assert!(!k_decreased(&[4, 1], &[10, 10], &[11, 9]));
    }

    #[test]
    fn weighted_value_uses_the_weighted_spot_price() {
        // 80/20 with equal balances: 1 of token 1 is worth 1/4 of token 0.
        assert_eq!(value_in_token0(&[4, 1], &[-10, 40], &[100, 100]), 0);
        assert_eq!(value_in_token0(&[4, 1], &[-10, 44], &[100, 100]), 1);
        // Three equal weights, 1 of each other token worth half of token 0.
        assert_eq!(
            value_in_token0(&[1, 1, 1], &[-2, 2, 2], &[100, 200, 200]),
            0
        );
    }
}
