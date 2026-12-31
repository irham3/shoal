//! Scenario runner: sets up a pool with one subject token, plays a sequence of
//! actions, and checks the invariants after every step.

use soroban_sdk::{testutils::Address as _, Address, Env};

use crate::{
    adapter::{Accounting, AdapterKind, PoolAdapter},
    asset::{Asset, Subject},
    invariant::{books_broken, k_decreased, value_in_token0, Invariant},
    layout::Layout,
    rng::XorShift,
};

/// Whole tokens each side of the pool starts with.
pub const SEED_UNITS: i128 = 10_000;
/// Whole tokens of each kind the trader starts with.
pub const TRADER_UNITS: i128 = 1_000;

/// Which pool token an action refers to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    /// The token under test.
    Subject,
    /// The plain SAC token the subject is swapped against.
    Other,
}

/// One step of a sequence. Amounts are in whole tokens of the side named,
/// except `pct_bps` and `share_bps`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    /// Trader sells `units` of `from` for `to`. `from == to` is a same-token swap.
    Swap { from: Side, to: Side, units: i128 },
    /// Trader buys `units` of `to`, paying at most `max_units` of `from`.
    /// `None` names the largest maximum the pool's argument type can hold.
    SwapExactOut {
        from: Side,
        to: Side,
        units: i128,
        max_units: Option<i128>,
    },
    /// Trader adds `units` of each token.
    Deposit { units: i128 },
    /// Trader removes `share_bps` of their liquidity.
    Withdraw { share_bps: i128 },
    /// Trader sends tokens straight to the pool.
    Donate { side: Side, units: i128 },
    /// Trader calls the pool's surplus payout, if it has one.
    Skim,
    /// Anyone calls the pool's resync.
    Resync,
    /// Issuer raises the pool's subject balance by `pct_bps`.
    Grow { pct_bps: i128 },
    /// Issuer lowers the pool's subject balance by `pct_bps`.
    Shrink { pct_bps: i128 },
    /// Issuer blocks or unblocks the trader.
    BlockTrader { blocked: bool },
}

impl Action {
    /// Whether the pool and its subject token support this action.
    fn applies_to(self, pool: &dyn PoolAdapter, subject: Subject, asset: &Asset) -> bool {
        match self {
            Action::SwapExactOut { .. } => pool.exact_out().is_some(),
            Action::Grow { .. } => asset.can_grow(),
            Action::Shrink { .. } => asset.can_shrink(subject),
            Action::BlockTrader { .. } => asset.can_block(subject),
            _ => true,
        }
    }

    /// Short text for traces and reports.
    pub fn describe(self) -> String {
        match self {
            Action::Swap { from, to, units } => format!("swap {units} {from:?}->{to:?}"),
            Action::SwapExactOut {
                from,
                to,
                units,
                max_units,
            } => {
                let max =
                    max_units.map_or("an oversized maximum".into(), |max| format!("max {max}"));
                format!("swap {from:?}->{units} {to:?} with {max}")
            }
            Action::Deposit { units } => format!("deposit {units}+{units}"),
            Action::Withdraw { share_bps } => format!("withdraw {share_bps}bps"),
            Action::Donate { side, units } => format!("donate {units} {side:?}"),
            Action::Skim => "skim".into(),
            Action::Resync => "resync".into(),
            Action::Grow { pct_bps } => format!("issuer grows pool {pct_bps}bps"),
            Action::Shrink { pct_bps } => format!("issuer shrinks pool {pct_bps}bps"),
            Action::BlockTrader { blocked } => format!("issuer blocks trader={blocked}"),
        }
    }

    /// The kind of pool action, without amounts. Reports group findings by
    /// it, so one bug repeated across token classes reads as one cause.
    pub fn cause(self) -> &'static str {
        match self {
            Action::Swap { from, to, .. } if from == to => "same-token swap",
            Action::Swap { .. } => "swap",
            Action::SwapExactOut { .. } => "exact-output swap",
            Action::Deposit { .. } => "deposit",
            Action::Withdraw { .. } => "withdraw",
            Action::Donate { .. } => "donation",
            Action::Skim => "skim",
            Action::Resync => "resync",
            Action::Grow { .. } => "issuer rebase up",
            Action::Shrink { .. } => "issuer rebase down",
            Action::BlockTrader { .. } => "issuer block",
        }
    }

    fn is_swap(self) -> bool {
        matches!(self, Action::Swap { .. } | Action::SwapExactOut { .. })
    }

    fn is_pool_action(self) -> bool {
        self.is_swap()
            || matches!(
                self,
                Action::Deposit { .. } | Action::Withdraw { .. } | Action::Skim
            )
    }
}

/// A named list of actions.
#[derive(Clone, Debug)]
pub struct Sequence {
    pub name: String,
    pub actions: Vec<Action>,
}

/// The fixed sequences `matrix` runs for every subject. Sequences that need
/// an issuer power the subject lacks, or a swap the pool lacks, are skipped.
pub fn fixed_sequences() -> Vec<Sequence> {
    use Action::*;
    use Side::*;
    let seq = |name: &str, actions: Vec<Action>| Sequence {
        name: name.into(),
        actions,
    };
    vec![
        seq(
            "swap_round_trip",
            vec![
                Swap {
                    from: Subject,
                    to: Other,
                    units: 100,
                },
                Swap {
                    from: Other,
                    to: Subject,
                    units: 100,
                },
            ],
        ),
        seq(
            "same_token_swap",
            vec![
                Swap {
                    from: Subject,
                    to: Subject,
                    units: 100,
                },
                Swap {
                    from: Other,
                    to: Other,
                    units: 100,
                },
            ],
        ),
        seq(
            "zero_and_negative",
            vec![
                Swap {
                    from: Subject,
                    to: Other,
                    units: 0,
                },
                Swap {
                    from: Subject,
                    to: Other,
                    units: -100,
                },
                Deposit { units: 0 },
            ],
        ),
        seq(
            "deposit_withdraw",
            vec![Deposit { units: 100 }, Withdraw { share_bps: 10_000 }],
        ),
        seq(
            "donation",
            vec![
                Donate {
                    side: Subject,
                    units: 100,
                },
                Swap {
                    from: Other,
                    to: Subject,
                    units: 50,
                },
                Resync,
                Swap {
                    from: Subject,
                    to: Other,
                    units: 50,
                },
            ],
        ),
        seq(
            "overdraft_swap",
            vec![Swap {
                from: Subject,
                to: Other,
                units: 2 * TRADER_UNITS,
            }],
        ),
        seq(
            "exact_output_swap",
            vec![
                SwapExactOut {
                    from: Subject,
                    to: Other,
                    units: 50,
                    max_units: None,
                },
                SwapExactOut {
                    from: Subject,
                    to: Other,
                    units: 50,
                    max_units: Some(500),
                },
                SwapExactOut {
                    from: Other,
                    to: Subject,
                    units: 50,
                    max_units: Some(500),
                },
            ],
        ),
        seq(
            "rebase_up",
            vec![
                Grow { pct_bps: 500 },
                Skim,
                Swap {
                    from: Other,
                    to: Subject,
                    units: 100,
                },
            ],
        ),
        seq(
            "balance_drop",
            vec![
                Shrink { pct_bps: 500 },
                Swap {
                    from: Other,
                    to: Subject,
                    units: 100,
                },
                Swap {
                    from: Subject,
                    to: Other,
                    units: 100,
                },
            ],
        ),
        seq(
            "blocked_trader",
            vec![
                BlockTrader { blocked: true },
                Swap {
                    from: Subject,
                    to: Other,
                    units: 100,
                },
                Deposit { units: 100 },
            ],
        ),
    ]
}

/// A seeded random sequence of `steps` actions. The same seed always gives
/// the same sequence.
pub fn fuzz_sequence(seed: u64, steps: usize) -> Sequence {
    let mut rng = XorShift::new(seed);
    let side = |rng: &mut XorShift| {
        if rng.below(2) == 0 {
            Side::Subject
        } else {
            Side::Other
        }
    };
    let actions = (0..steps)
        .map(|_| match rng.below(9) {
            0..=3 => Action::Swap {
                from: side(&mut rng),
                to: side(&mut rng),
                units: 1 + rng.below(300) as i128,
            },
            4 => Action::Deposit {
                units: 1 + rng.below(200) as i128,
            },
            5 => Action::Withdraw {
                share_bps: 1 + rng.below(10_000) as i128,
            },
            6 => Action::Donate {
                side: side(&mut rng),
                units: 1 + rng.below(50) as i128,
            },
            7 => Action::Resync,
            _ => match rng.below(3) {
                0 => Action::Grow {
                    pct_bps: 1 + rng.below(500) as i128,
                },
                1 => Action::Shrink {
                    pct_bps: 1 + rng.below(500) as i128,
                },
                _ => Action::Skim,
            },
        })
        .collect();
    Sequence {
        name: format!("fuzz:seed={seed}:steps={steps}"),
        actions,
    }
}

/// The verdict on one invariant for one sequence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Verdict {
    Pass,
    Fail,
    /// Something worth reading that is not a broken invariant, such as a
    /// pool that works again only after a resync.
    Note,
}

/// The cause of a trader profit. It is measured once, after the last step, so
/// it names no action.
pub const END_OF_SEQUENCE: &str = "end of sequence";

/// The cause of a pool that no longer works. The same probe runs after every
/// sequence, so it names no action either.
pub const LIVENESS_PROBE: &str = "liveness probe";

#[derive(Clone, Debug)]
pub struct Check {
    pub invariant: Invariant,
    pub verdict: Verdict,
    /// What triggered the finding, such as `same-token swap` or
    /// [`END_OF_SEQUENCE`]. Empty for PASS.
    pub cause: &'static str,
    pub detail: String,
}

/// Everything one sequence produced.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub subject: Subject,
    pub sequence: String,
    pub checks: Vec<Check>,
    pub trace: Vec<String>,
}

/// Pool tokens a run sets up. The pool has the tokens and weights of
/// `layout`; the subject takes slot `subject` and `Side::Other` is slot
/// `other`; every other slot holds a plain SAC token. Adapters may reorder
/// tokens, so slots name the setup order, not the pool's.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Placement {
    pub layout: Layout,
    pub subject: usize,
    pub other: usize,
}

impl Placement {
    /// 50/50 keeps the subject first, against the second token. Other layouts
    /// put the subject last, against token 0: in 80/20 it is the light
    /// token, and in 3x33 token 1 is a bystander whose books must not move.
    pub fn for_layout(layout: Layout) -> Placement {
        match layout {
            Layout::Even2 => Placement {
                layout,
                subject: 0,
                other: 1,
            },
            _ => Placement {
                layout,
                subject: layout.tokens() - 1,
                other: 0,
            },
        }
    }
}

/// A pool seeded with one subject token and the actors around it.
struct World {
    env: Env,
    pool: Box<dyn PoolAdapter>,
    subject_index: usize,
    other_index: usize,
    trader: Address,
}

impl World {
    fn new(
        kind: AdapterKind,
        wasm: &[u8],
        placement: Placement,
        subject: Subject,
    ) -> Result<World, String> {
        let env = Env::default();
        env.mock_all_auths();
        env.cost_estimate().budget().reset_unlimited();
        let tokens: Vec<Asset> = (0..placement.layout.tokens())
            .map(|slot| {
                if slot == placement.subject {
                    Asset::for_subject(&env, subject)
                } else {
                    Asset::plain_sac(&env)
                }
            })
            .collect();
        let lp = Address::generate(&env);
        let trader = Address::generate(&env);
        for asset in &tokens {
            let unit = asset.unit(&env);
            asset.mint(&env, &lp, SEED_UNITS * unit);
            asset.mint(&env, &trader, TRADER_UNITS * unit);
        }
        let amounts: Vec<i128> = tokens.iter().map(|t| SEED_UNITS * t.unit(&env)).collect();
        let subject_address = tokens[placement.subject].address.clone();
        let other_address = tokens[placement.other].address.clone();
        let weights = placement.layout.weights();
        let pool = kind.setup(&env, wasm, tokens, weights, &lp, &amounts)?;
        let position = |address: &Address| {
            pool.tokens()
                .iter()
                .position(|t| &t.address == address)
                .ok_or_else(|| String::from("the pool does not list a token it was set up with"))
        };
        let subject_index = position(&subject_address)?;
        let other_index = position(&other_address)?;
        Ok(World {
            env,
            pool,
            subject_index,
            other_index,
            trader,
        })
    }

    fn index(&self, side: Side) -> usize {
        match side {
            Side::Subject => self.subject_index,
            Side::Other => self.other_index,
        }
    }

    fn amount(&self, side: Side, units: i128) -> i128 {
        units * self.pool.tokens()[self.index(side)].unit(&self.env)
    }

    fn held(&self, who: &Address) -> Vec<i128> {
        self.pool
            .tokens()
            .iter()
            .map(|t| t.held(&self.env, who))
            .collect()
    }

    fn pool_held(&self) -> Vec<i128> {
        self.held(self.pool.address())
    }

    fn gap(&self) -> Vec<i128> {
        let books = self.pool.books();
        self.pool_held()
            .iter()
            .zip(books)
            .map(|(held, book)| held - book)
            .collect()
    }

    fn units_each(&self, units: i128) -> Vec<i128> {
        self.pool
            .tokens()
            .iter()
            .map(|t| t.unit(&self.env) * units)
            .collect()
    }

    fn subject_asset(&self) -> &Asset {
        &self.pool.tokens()[self.subject_index]
    }

    /// Runs one action. Returns whether the call went through.
    fn apply(&self, action: Action) -> Result<(), String> {
        let trader = &self.trader;
        match action {
            Action::Swap { from, to, units } => self
                .pool
                .swap(
                    trader,
                    self.index(from),
                    self.index(to),
                    self.amount(from, units),
                )
                .map(|_| ()),
            Action::SwapExactOut {
                from,
                to,
                units,
                max_units,
            } => self
                .pool
                .exact_out()
                .ok_or("the pool has no exact-output swap")?
                .swap_exact_out(
                    trader,
                    self.index(from),
                    self.index(to),
                    self.amount(to, units),
                    max_units.map(|max| self.amount(from, max)),
                ),
            Action::Deposit { units } => self.pool.deposit(trader, &self.units_each(units)),
            Action::Withdraw { share_bps } => self.pool.withdraw(trader, share_bps),
            Action::Donate { side, units } => {
                let asset = &self.pool.tokens()[self.index(side)];
                if asset.transfer(
                    &self.env,
                    trader,
                    self.pool.address(),
                    self.amount(side, units),
                ) {
                    Ok(())
                } else {
                    Err("transfer failed".into())
                }
            }
            Action::Skim => self.pool.skim(trader).unwrap_or(Ok(())),
            Action::Resync => self.pool.resync(),
            Action::Grow { pct_bps } => {
                let pool = self.pool.address();
                let amount = self.pool_held()[self.subject_index] * pct_bps / 10_000;
                self.subject_asset().grow(&self.env, pool, amount);
                Ok(())
            }
            Action::Shrink { pct_bps } => {
                let pool = self.pool.address();
                let amount = self.pool_held()[self.subject_index] * pct_bps / 10_000;
                self.subject_asset().shrink(&self.env, pool, amount);
                Ok(())
            }
            Action::BlockTrader { blocked } => {
                self.subject_asset().block(&self.env, trader, blocked);
                Ok(())
            }
        }
    }

    /// Small swaps both ways between each adjacent pair of tokens, a deposit
    /// and a full withdrawal by a fresh account. Returns the first step that
    /// failed.
    fn probe(&self) -> Result<(), String> {
        let prober = Address::generate(&self.env);
        for asset in self.pool.tokens() {
            asset.mint(&self.env, &prober, 100 * asset.unit(&self.env));
        }
        let unit = |i: usize| self.pool.tokens()[i].unit(&self.env);
        for a in 1..self.pool.tokens().len() {
            for (from, to) in [(a - 1, a), (a, a - 1)] {
                self.pool
                    .swap(&prober, from, to, 10 * unit(from))
                    .map_err(|e| format!("swap {from}->{to}: {e}"))?;
            }
        }
        self.pool
            .deposit(&prober, &self.units_each(10))
            .map_err(|e| format!("deposit: {e}"))?;
        self.pool
            .withdraw(&prober, 10_000)
            .map_err(|e| format!("withdraw: {e}"))
    }
}

/// Collects the first finding per invariant.
struct Recorder {
    checks: Vec<Check>,
}

impl Recorder {
    fn record(
        &mut self,
        invariant: Invariant,
        verdict: Verdict,
        cause: &'static str,
        detail: String,
    ) {
        if verdict == Verdict::Pass {
            return;
        }
        let existing = self.checks.iter().position(|c| c.invariant == invariant);
        match existing {
            Some(i) if self.checks[i].verdict == Verdict::Fail || verdict == Verdict::Note => {}
            Some(i) => {
                self.checks[i] = Check {
                    invariant,
                    verdict,
                    cause,
                    detail,
                }
            }
            None => self.checks.push(Check {
                invariant,
                verdict,
                cause,
                detail,
            }),
        }
    }

    fn finish(mut self) -> Vec<Check> {
        for invariant in Invariant::CHECKED {
            if !self.checks.iter().any(|c| c.invariant == invariant) {
                self.checks.push(Check {
                    invariant,
                    verdict: Verdict::Pass,
                    cause: "",
                    detail: String::new(),
                });
            }
        }
        self.checks.sort_by_key(|c| c.invariant);
        self.checks
    }
}

/// Runs `sequence` against a fresh pool built from `wasm` with `subject` as
/// one of its tokens, placed as `placement` says. Returns `None` when the
/// sequence needs an issuer power the subject, or a swap the pool, does not
/// have.
pub fn run(
    kind: AdapterKind,
    wasm: &[u8],
    placement: Placement,
    subject: Subject,
    sequence: &Sequence,
) -> Option<Outcome> {
    let mut outcome = Outcome {
        subject,
        sequence: sequence.name.clone(),
        checks: Vec::new(),
        trace: Vec::new(),
    };
    let world = match World::new(kind, wasm, placement, subject) {
        Ok(world) => world,
        Err(err) => {
            outcome.checks.push(Check {
                invariant: Invariant::Setup,
                verdict: Verdict::Note,
                cause: "pool setup",
                detail: format!("pool setup failed with this token: {err}"),
            });
            return Some(outcome);
        }
    };
    let fixed = !sequence.name.starts_with("fuzz:");
    let subject_asset = world.subject_asset().clone();
    if fixed
        && !sequence
            .actions
            .iter()
            .all(|a| a.applies_to(&*world.pool, subject, &subject_asset))
    {
        return None;
    }

    let mut rec = Recorder { checks: Vec::new() };
    let trader_before = world.held(&world.trader);
    let pool_before = world.pool_held();
    let accounting = world.pool.accounting();
    // Pool order. Only equal-weight adapters reorder tokens, so the layout's
    // order holds.
    let weights = placement.layout.weights();

    for (step, action) in sequence.actions.iter().copied().enumerate() {
        if !action.applies_to(&*world.pool, subject, &subject_asset) {
            continue;
        }
        let label = format!("step {}: {}", step + 1, action.describe());
        let gap_before = world.gap();
        let books_before = world.pool.books();
        let held_before = world.pool_held();
        let price_before = world.pool.virtual_price();
        let result = world.apply(action);
        match &result {
            Ok(()) => outcome.trace.push(format!("{label}: ok")),
            Err(e) => outcome
                .trace
                .push(format!("{label}: rejected ({})", short(e))),
        }
        if result.is_err() || !action.is_pool_action() {
            continue;
        }
        let gap_after = world.gap();
        if books_broken(accounting, &gap_before, &gap_after) {
            rec.record(
                Invariant::Books,
                Verdict::Fail,
                action.cause(),
                format!("{label}: held minus recorded went from {gap_before:?} to {gap_after:?}"),
            );
        }
        if action.is_swap() {
            if let Some(before) = price_before {
                // StableSwap: K is not a product, so I2 is the pool's own
                // virtual price, which a swap's fee can only raise.
                if let Some(after) = world.pool.virtual_price().filter(|&a| a < before) {
                    rec.record(
                        Invariant::K,
                        Verdict::Fail,
                        action.cause(),
                        format!("{label}: virtual price fell from {before} to {after}"),
                    );
                }
                continue;
            }
            // Internal books: the reserves the swap was priced on, moved by
            // what the pool actually received and paid. Balance-based books
            // are reset from balances by the swap itself, and any surplus
            // above them is anyone's to take by design, so compare reserves.
            let held_after = world.pool_held();
            let settled: Vec<i128> = match accounting {
                Accounting::Internal => (0..books_before.len())
                    .map(|i| books_before[i] + held_after[i] - held_before[i])
                    .collect(),
                Accounting::BalanceBased => world.pool.books(),
            };
            if k_decreased(weights, &books_before, &settled) {
                rec.record(
                    Invariant::K,
                    Verdict::Fail,
                    action.cause(),
                    format!(
                        "{label}: reserves {books_before:?} settled at {settled:?} on what the pool received"
                    ),
                );
            }
        }
    }

    let trader_after = world.held(&world.trader);
    let delta: Vec<i128> = trader_after
        .iter()
        .zip(&trader_before)
        .map(|(after, before)| after - before)
        .collect();
    let value = value_in_token0(weights, &delta, &pool_before);
    if value > 0 {
        rec.record(
            Invariant::Value,
            Verdict::Fail,
            END_OF_SEQUENCE,
            format!(
                "trader ended up {value} base units of token 0 ahead (balance change {delta:?})"
            ),
        );
    }

    if let Err(first) = world.probe() {
        let resynced = world.pool.resync();
        match resynced.and_then(|()| world.probe()) {
            Ok(()) => rec.record(
                Invariant::Liveness,
                Verdict::Note,
                LIVENESS_PROBE,
                format!("pool blocked until resync ({})", short(&first)),
            ),
            Err(after) => rec.record(
                Invariant::Liveness,
                Verdict::Fail,
                LIVENESS_PROBE,
                format!("pool still blocked after resync ({})", short(&after)),
            ),
        }
    }

    outcome.checks = rec.finish();
    Some(outcome)
}

/// Keeps host error dumps readable in reports.
fn short(text: &str) -> String {
    const MAX: usize = 120;
    let line = text.lines().next().unwrap_or_default();
    match line.char_indices().nth(MAX) {
        Some((cut, _)) => format!("{}...", &line[..cut]),
        None => line.to_string(),
    }
}
