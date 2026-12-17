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

/// I2. True when the product of `after` is below the product of `before`.
/// The runner passes the reserves a swap was priced on as `before`, and those
/// reserves moved by the pool's actual balance changes as `after`, so a token
/// that delivers less than the amount named shows up here.
pub fn k_decreased(before: &[i128], after: &[i128]) -> bool {
    match (product(before), product(after)) {
        (Some(b), Some(a)) => a < b,
        // Too large for i128: compare the ratio instead. Precision loss
        // only matters for changes far below one part in 10^12.
        _ => {
            before
                .iter()
                .zip(after)
                .map(|(&b, &a)| a as f64 / b as f64)
                .product::<f64>()
                < 1.0
        }
    }
}

fn product(values: &[i128]) -> Option<i128> {
    values.iter().try_fold(1i128, |acc, &v| acc.checked_mul(v))
}

/// I3. The caller's change in held balances, valued in token 0 at the spot
/// price of the pool's held balances before the sequence (equal weights).
/// Tokens the pool held none of have no price and are left out. Rounds
/// toward zero, so dust from integer math does not count as profit.
pub fn value_in_token0(delta: &[i128], held_before: &[i128]) -> i128 {
    let priced: Vec<usize> = (1..delta.len()).filter(|&i| held_before[i] != 0).collect();
    // Token i is worth held_before[0] / held_before[i] of token 0. Sum over a
    // common denominator so the sum, not each term, is rounded once.
    let exact = || {
        let denominator = priced
            .iter()
            .try_fold(1i128, |acc, &i| acc.checked_mul(held_before[i]))?;
        let mut numerator = delta[0].checked_mul(denominator)?;
        for &i in &priced {
            let term = delta[i]
                .checked_mul(held_before[0])?
                .checked_mul(denominator / held_before[i])?;
            numerator = numerator.checked_add(term)?;
        }
        Some(numerator / denominator)
    };
    exact().unwrap_or_else(|| {
        let others: f64 = priced
            .iter()
            .map(|&i| delta[i] as f64 * held_before[0] as f64 / held_before[i] as f64)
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
        assert!(k_decreased(&[10, 10], &[9, 11]));
        assert!(!k_decreased(&[i128::MAX / 2, 4], &[i128::MAX / 2, 5]));
    }

    #[test]
    fn value_is_priced_at_the_starting_spot() {
        // Pool holds 100 A and 200 B, so 1 B is worth 0.5 A.
        assert_eq!(value_in_token0(&[-10, 20], &[100, 200]), 0);
        assert_eq!(value_in_token0(&[-10, 22], &[100, 200]), 1);
    }
}
