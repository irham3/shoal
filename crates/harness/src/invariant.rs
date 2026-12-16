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
pub fn books_broken(accounting: Accounting, gap_before: [i128; 2], gap_after: [i128; 2]) -> bool {
    (0..2).any(|i| match accounting {
        Accounting::Internal => gap_after[i] != gap_before[i],
        Accounting::BalanceBased => gap_after[i] < 0 && gap_after[i] < gap_before[i],
    })
}

/// I2. True when `after[0] * after[1] < before[0] * before[1]`. The runner
/// passes the reserves a swap was priced on as `before`, and those reserves
/// moved by the pool's actual balance changes as `after`, so a token that
/// delivers less than the amount named shows up here.
pub fn k_decreased(before: [i128; 2], after: [i128; 2]) -> bool {
    match (
        before[0].checked_mul(before[1]),
        after[0].checked_mul(after[1]),
    ) {
        (Some(b), Some(a)) => a < b,
        // Too large for i128: compare the ratio instead. Precision loss
        // only matters for changes far below one part in 10^12.
        _ => (after[0] as f64 / before[0] as f64) * (after[1] as f64 / before[1] as f64) < 1.0,
    }
}

/// I3. The caller's change in held balances, valued in token 0 at the spot
/// price of the pool's held balances before the sequence (equal weights).
/// Rounds toward zero, so dust from integer math does not count as profit.
pub fn value_in_token0(delta: [i128; 2], held_before: [i128; 2]) -> i128 {
    if held_before[1] == 0 {
        return delta[0];
    }
    let scaled = delta[0]
        .saturating_mul(held_before[1])
        .saturating_add(delta[1].saturating_mul(held_before[0]));
    scaled / held_before[1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn internal_books_must_not_move_against_holdings() {
        assert!(!books_broken(Accounting::Internal, [5, 0], [5, 0]));
        assert!(books_broken(Accounting::Internal, [0, 0], [10, 0]));
    }

    #[test]
    fn balance_based_books_may_lag_but_not_overstate() {
        assert!(!books_broken(Accounting::BalanceBased, [0, 0], [7, 0]));
        assert!(books_broken(Accounting::BalanceBased, [0, 0], [-1, 0]));
        assert!(!books_broken(Accounting::BalanceBased, [-5, 0], [-5, 0]));
    }

    #[test]
    fn k_comparison_survives_overflow() {
        assert!(k_decreased([10, 10], [9, 11]));
        assert!(!k_decreased([i128::MAX / 2, 4], [i128::MAX / 2, 5]));
    }

    #[test]
    fn value_is_priced_at_the_starting_spot() {
        // Pool holds 100 A and 200 B, so 1 B is worth 0.5 A.
        assert_eq!(value_in_token0([-10, 20], [100, 200]), 0);
        assert_eq!(value_in_token0([-10, 22], [100, 200]), 1);
    }
}
