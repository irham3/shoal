//! Turns outcomes into report rows, and rows into text, Markdown and JSON.

use crate::{
    adapter::AdapterKind,
    known_design::KnownDesign,
    layout::Layout,
    scenario::{Outcome, Verdict, END_OF_SEQUENCE, LIVENESS_PROBE},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Pass,
    Fail,
    KnownDesign,
    Note,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Pass => "PASS",
            Status::Fail => "FAIL",
            Status::KnownDesign => "KNOWN-DESIGN",
            Status::Note => "NOTE",
        }
    }
}

/// One invariant verdict for one (subject, sequence) on one target.
#[derive(Clone, Debug)]
pub struct Row {
    pub target: String,
    pub adapter: &'static str,
    pub subject: &'static str,
    pub sequence: String,
    pub invariant: &'static str,
    pub status: Status,
    /// What triggered the finding, such as `same-token swap`.
    pub cause: &'static str,
    pub detail: String,
    /// For KNOWN-DESIGN rows: why, and where it is documented.
    pub reason: String,
    pub source: String,
    pub repro: String,
}

impl Row {
    /// The same invariant broken by the same action in the same sequence,
    /// with any token class.
    fn same_finding(&self, other: &Row) -> bool {
        self.invariant == other.invariant
            && self.cause == other.cause
            && family(&self.sequence) == family(&other.sequence)
    }

    /// The probe failed the same way with the same token, whichever sequence
    /// ran before it.
    fn same_block(&self, other: &Row) -> bool {
        self.cause == LIVENESS_PROBE
            && other.cause == LIVENESS_PROBE
            && self.subject == other.subject
            && self.detail == other.detail
    }

    /// `later` is another symptom of what broke this row's run: the same
    /// action broke a second invariant, or the trader ended the run ahead.
    fn explains(&self, later: &Row) -> bool {
        self.subject == later.subject
            && self.sequence == later.sequence
            && (self.cause == later.cause || later.cause == END_OF_SEQUENCE)
    }
}

/// How this process was started, for commands a reader can paste. Cargo sets
/// `CARGO` for `cargo run`; a prebuilt or installed binary runs as `shoal`.
fn launcher() -> &'static str {
    if std::env::var_os("CARGO").is_some() {
        "cargo run -p shoal-cli --"
    } else {
        "shoal"
    }
}

/// The command that replays one outcome. `--layout` appears only when it is
/// not the default.
pub fn repro(
    target: &str,
    kind: AdapterKind,
    layout: Layout,
    subject: &str,
    sequence: &str,
) -> String {
    let mut cmd = String::from(launcher());
    match parse_fuzz_name(sequence) {
        Some((seed, steps)) => cmd.push_str(&format!(" fuzz --seed {seed} --steps {steps}")),
        None => cmd.push_str(&format!(" run --sequence {sequence}")),
    }
    if target.contains(char::is_whitespace) {
        cmd.push_str(&format!(" --target \"{target}\""));
    } else if !target.is_empty() {
        cmd.push_str(&format!(" --target {target}"));
    }
    cmd.push_str(&format!(" --adapter {}", kind.name()));
    if layout != Layout::default() {
        cmd.push_str(&format!(" --layout {}", layout.name()));
    }
    cmd.push_str(&format!(" --class {subject}"));
    cmd
}

/// Reads `fuzz:seed=N:steps=M`.
pub fn parse_fuzz_name(name: &str) -> Option<(u64, usize)> {
    let rest = name.strip_prefix("fuzz:seed=")?;
    let (seed, steps) = rest.split_once(":steps=")?;
    Some((seed.parse().ok()?, steps.parse().ok()?))
}

pub fn rows(
    target: &str,
    kind: AdapterKind,
    layout: Layout,
    outcomes: &[Outcome],
    known: &[KnownDesign],
) -> Vec<Row> {
    let mut rows = Vec::new();
    for outcome in outcomes {
        let subject = outcome.subject.name();
        for check in &outcome.checks {
            let code = check.invariant.code();
            let entry = known
                .iter()
                .find(|k| k.matches(subject, &outcome.sequence, code, check.verdict));
            let status = match (check.verdict, entry) {
                (Verdict::Pass, _) => Status::Pass,
                (_, Some(_)) => Status::KnownDesign,
                (Verdict::Fail, None) => Status::Fail,
                (Verdict::Note, None) => Status::Note,
            };
            rows.push(Row {
                target: target.to_string(),
                adapter: kind.name(),
                subject,
                sequence: outcome.sequence.clone(),
                invariant: code,
                status,
                cause: check.cause,
                detail: check.detail.clone(),
                reason: entry.map(|e| e.reason.clone()).unwrap_or_default(),
                source: entry.map(|e| e.source.clone()).unwrap_or_default(),
                repro: repro(target, kind, layout, subject, &outcome.sequence),
            });
        }
    }
    rows
}

pub fn count(rows: &[Row], status: Status) -> usize {
    rows.iter().filter(|r| r.status == status).count()
}

/// Non-PASS rows that share one root cause. FAIL and NOTE rows share one
/// when they have the same sequence (all fuzz runs count as one), invariant
/// and triggering action, when one action breaks several invariants in the
/// same run, or when the pool stops working in the same way with the same
/// token after different sequences; KNOWN-DESIGN rows when they match the same
/// documented reason for the same invariant. A bug that shows up with every
/// token class, or that breaks I1, I2 and I3 at once, is one group.
#[derive(Clone, Debug)]
pub struct Group<'a> {
    /// Distinct sequences (`fuzz` for all fuzz runs), in first-seen order.
    pub sequences: Vec<String>,
    /// Distinct broken invariants. One for KNOWN-DESIGN groups.
    pub invariants: Vec<&'static str>,
    pub status: Status,
    /// Distinct triggering actions, the first one first.
    pub causes: Vec<&'static str>,
    /// Distinct token classes, in the order they first appear.
    pub classes: Vec<&'static str>,
    /// Every row in the group, in input order.
    pub rows: Vec<&'a Row>,
}

impl Group<'_> {
    /// The first row stands for the group: its detail and its repro.
    pub fn representative(&self) -> &Row {
        self.rows[0]
    }

    /// The first row of each broken invariant.
    fn findings(&self) -> impl Iterator<Item = &Row> {
        self.invariants
            .iter()
            .filter_map(|code| self.rows.iter().copied().find(|r| r.invariant == *code))
    }

    /// The commands that replay every finding, without repeats.
    fn repros(&self) -> Vec<&str> {
        let mut repros = Vec::new();
        for row in self.findings() {
            push_new(&mut repros, row.repro.as_str());
        }
        repros
    }

    fn title(&self) -> String {
        let classes = self.classes.len();
        let classes = format!(
            "{classes} token class{}",
            if classes == 1 { "" } else { "es" }
        );
        if self.status == Status::KnownDesign {
            format!(
                "{} {}, {classes}, {}",
                self.classes.join(", "),
                self.invariants.join(", "),
                plural(self.sequences.len(), "sequence")
            )
        } else {
            format!(
                "{} {} ({}), {classes}",
                self.sequences.join(", "),
                self.invariants.join(", "),
                self.causes[0]
            )
        }
    }

    fn same_cause(&self, row: &Row) -> bool {
        if self.status != row.status {
            return false;
        }
        match row.status {
            Status::KnownDesign => {
                let first = self.representative();
                first.invariant == row.invariant && first.reason == row.reason
            }
            _ => self
                .rows
                .iter()
                .any(|r| r.same_finding(row) || r.same_block(row) || r.explains(row)),
        }
    }
}

fn push_new<T: PartialEq>(items: &mut Vec<T>, item: T) {
    if !items.contains(&item) {
        items.push(item);
    }
}

fn family(sequence: &str) -> &str {
    if parse_fuzz_name(sequence).is_some() {
        "fuzz"
    } else {
        sequence
    }
}

/// Groups non-PASS rows, FAIL first, then NOTE, then KNOWN-DESIGN; within a
/// result, in the order the groups first appear.
pub fn groups(rows: &[Row]) -> Vec<Group<'_>> {
    let mut groups: Vec<Group> = Vec::new();
    for row in rows.iter().filter(|r| r.status != Status::Pass) {
        let fam = family(&row.sequence);
        match groups.iter_mut().find(|g| g.same_cause(row)) {
            Some(group) => {
                push_new(&mut group.classes, row.subject);
                push_new(&mut group.causes, row.cause);
                push_new(&mut group.invariants, row.invariant);
                push_new(&mut group.sequences, fam.to_string());
                group.rows.push(row);
            }
            None => groups.push(Group {
                sequences: vec![fam.to_string()],
                invariants: vec![row.invariant],
                status: row.status,
                causes: vec![row.cause],
                classes: vec![row.subject],
                rows: vec![row],
            }),
        }
    }
    groups.sort_by_key(|g| match g.status {
        Status::Fail => 0,
        Status::Note => 1,
        Status::KnownDesign => 2,
        Status::Pass => 3,
    });
    groups
}

fn group_count(groups: &[Group], status: Status) -> usize {
    groups.iter().filter(|g| g.status == status).count()
}

fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// For example `288 checks: 269 PASS, 9 FAIL rows in 1 root cause, ...`.
fn summary(rows: &[Row]) -> String {
    let groups = groups(rows);
    let part = |status: Status| {
        let n = count(rows, status);
        if n == 0 {
            format!("0 {}", status.label())
        } else {
            format!(
                "{n} {} rows in {}",
                status.label(),
                plural(group_count(&groups, status), "root cause")
            )
        }
    };
    format!(
        "{} checks: {} PASS, {}, {}, {}",
        rows.len(),
        count(rows, Status::Pass),
        part(Status::Fail),
        part(Status::KnownDesign),
        part(Status::Note),
    )
}

/// Explanation shown for a row: the documented reason for KNOWN-DESIGN,
/// otherwise what the harness saw.
fn explain(row: &Row) -> &str {
    if row.status == Status::KnownDesign {
        &row.reason
    } else {
        &row.detail
    }
}

fn group_text(group: &Group) -> String {
    let mut out = format!("{:<12} {}\n", group.status.label(), group.title());
    if group.status == Status::KnownDesign {
        out.push_str(&format!(
            "{:13}sequences: {}\n",
            "",
            group.sequences.join(", ")
        ));
    } else {
        out.push_str(&format!("{:13}classes: {}\n", "", group.classes.join(", ")));
    }
    for finding in group.findings() {
        let code = if group.invariants.len() > 1 {
            format!("{}: ", finding.invariant)
        } else {
            String::new()
        };
        out.push_str(&format!("{:13}{code}{}\n", "", explain(finding)));
    }
    if group.status == Status::Fail {
        for repro in group.repros() {
            out.push_str(&format!("{:13}repro: {repro}\n", ""));
        }
    }
    out
}

/// Only the FAIL root causes and the summary line.
pub fn failures(rows: &[Row]) -> String {
    let fails: String = groups(rows)
        .iter()
        .filter(|g| g.status == Status::Fail)
        .map(group_text)
        .collect();
    format!("{fails}{}\n", summary(rows))
}

/// Terminal output. By default one block per root cause; with `verbose`,
/// one line per non-PASS row as well.
pub fn text(rows: &[Row], verbose: bool) -> String {
    let mut out: String = groups(rows).iter().map(group_text).collect();
    if verbose {
        out.push_str("\nall non-PASS rows:\n");
        for r in rows.iter().filter(|r| r.status != Status::Pass) {
            out.push_str(&format!(
                "{:<12} {:<24} {:<18} {:<5} {}\n",
                r.status.label(),
                r.subject,
                r.sequence,
                r.invariant,
                explain(r)
            ));
            if r.status == Status::Fail {
                out.push_str(&format!("{:>13}repro: {}\n", "", r.repro));
            }
        }
    }
    out.push_str(&summary(rows));
    out.push('\n');
    out
}

/// A row's explanation for Markdown, with the source link for KNOWN-DESIGN.
fn md_detail(row: &Row) -> String {
    if row.status == Status::KnownDesign {
        md_cell(&format!("{} ([source]({}))", row.reason, row.source))
    } else {
        md_cell(&row.detail)
    }
}

fn md_cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

/// Markdown: the summary, a table of root causes, and every non-PASS row in
/// a collapsed section.
pub fn markdown(rows: &[Row]) -> String {
    let mut out = String::new();
    if let Some(first) = rows.first() {
        let target = if first.target.is_empty() {
            "built-in fixture"
        } else {
            &first.target
        };
        out.push_str(&format!(
            "# shoal report: `{target}` ({})\n\n",
            first.adapter
        ));
    }
    out.push_str(&summary(rows));
    out.push_str("\n\n## Root causes\n\n| result | sequences | invariants | causes | classes | rows | detail | repro |\n|---|---|---|---|---|---|---|---|\n");
    for group in groups(rows) {
        let details: Vec<String> = group.findings().map(md_detail).collect();
        let repros: Vec<String> = if group.status == Status::Fail {
            let repros = group.repros();
            repros.iter().map(|r| format!("`{}`", md_cell(r))).collect()
        } else {
            Vec::new()
        };
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
            group.status.label(),
            md_cell(&group.sequences.join(", ")),
            group.invariants.join(", "),
            group.causes.join(", "),
            group.classes.join(", "),
            group.rows.len(),
            details.join("<br>"),
            repros.join("<br>"),
        ));
    }
    out.push_str("\n<details>\n<summary>Every non-PASS row</summary>\n\n| class | sequence | invariant | result | detail | repro |\n|---|---|---|---|---|---|\n");
    for r in rows.iter().filter(|r| r.status != Status::Pass) {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | `{}` |\n",
            r.subject,
            md_cell(&r.sequence),
            r.invariant,
            r.status.label(),
            md_detail(r),
            md_cell(&r.repro),
        ));
    }
    out.push_str("\n</details>\n");
    out
}

fn json_str(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_array<S: AsRef<str>>(items: &[S]) -> String {
    let items: Vec<String> = items.iter().map(|i| json_str(i.as_ref())).collect();
    format!("[{}]", items.join(", "))
}

fn json_object(fields: &[(&str, String)]) -> String {
    let body: Vec<String> = fields
        .iter()
        .map(|(k, v)| format!("\"{k}\": {v}"))
        .collect();
    format!("{{{}}}", body.join(", "))
}

/// JSON: `summary` counts, `groups` (one per root cause) and `rows` (every
/// row, PASS included).
pub fn json(rows: &[Row]) -> String {
    let groups = groups(rows);
    let summary = json_object(&[
        ("checks", rows.len().to_string()),
        ("pass", count(rows, Status::Pass).to_string()),
        ("fail", count(rows, Status::Fail).to_string()),
        ("known_design", count(rows, Status::KnownDesign).to_string()),
        ("note", count(rows, Status::Note).to_string()),
        (
            "fail_root_causes",
            group_count(&groups, Status::Fail).to_string(),
        ),
    ]);
    let group_items: Vec<String> = groups
        .iter()
        .map(|g| {
            let first = g.representative();
            let fields = [
                ("result", json_str(g.status.label())),
                ("sequences", json_array(&g.sequences)),
                ("invariants", json_array(&g.invariants)),
                ("causes", json_array(&g.causes)),
                ("classes", json_array(&g.classes)),
                ("rows", g.rows.len().to_string()),
                ("detail", json_str(&first.detail)),
                ("reason", json_str(&first.reason)),
                ("source", json_str(&first.source)),
                ("repro", json_str(&first.repro)),
            ];
            format!("    {}", json_object(&fields))
        })
        .collect();
    let row_items: Vec<String> = rows
        .iter()
        .map(|r| {
            let fields = [
                ("target", json_str(&r.target)),
                ("adapter", json_str(r.adapter)),
                ("class", json_str(r.subject)),
                ("sequence", json_str(&r.sequence)),
                ("invariant", json_str(r.invariant)),
                ("result", json_str(r.status.label())),
                ("cause", json_str(r.cause)),
                ("detail", json_str(&r.detail)),
                ("reason", json_str(&r.reason)),
                ("source", json_str(&r.source)),
                ("repro", json_str(&r.repro)),
            ];
            format!("    {}", json_object(&fields))
        })
        .collect();
    format!(
        "{{\n  \"summary\": {summary},\n  \"groups\": [\n{}\n  ],\n  \"rows\": [\n{}\n  ]\n}}\n",
        group_items.join(",\n"),
        row_items.join(",\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repro_names_the_layout_unless_default() {
        let cmd = |layout| {
            repro(
                "p.wasm",
                AdapterKind::BalancerV1,
                layout,
                "plain",
                "donation",
            )
        };
        assert!(!cmd(Layout::Even2).contains("--layout"));
        assert!(cmd(Layout::Weighted80_20).contains(" --layout 80/20 "));
    }

    #[test]
    fn json_escapes_quotes_and_control_characters() {
        assert_eq!(json_str("a\"b\\c\nd\u{1}"), "\"a\\\"b\\\\c\\nd\\u0001\"");
    }

    fn row(subject: &'static str, sequence: &str, invariant: &'static str) -> Row {
        Row {
            target: String::new(),
            adapter: "naive-pool",
            subject,
            sequence: sequence.into(),
            invariant,
            status: Status::Fail,
            cause: "same-token swap",
            detail: String::new(),
            reason: String::new(),
            source: String::new(),
            repro: format!("repro {subject}"),
        }
    }

    #[test]
    fn one_bug_across_classes_and_fuzz_runs_is_one_group() {
        let rows = [
            row("fee_on_transfer", "same_token_swap", "I1"),
            row("rebase_up", "same_token_swap", "I1"),
            row("seizable", "fuzz:seed=1:steps=40", "I1"),
            row("seizable", "fuzz:seed=2:steps=40", "I1"),
        ];
        let groups = groups(&rows);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].classes, ["fee_on_transfer", "rebase_up"]);
        assert_eq!(groups[0].representative().repro, "repro fee_on_transfer");
        assert_eq!(
            (groups[1].sequences[0].as_str(), groups[1].rows.len()),
            ("fuzz", 2)
        );
    }

    #[test]
    fn one_action_breaking_several_invariants_is_one_group() {
        let profit = |subject| Row {
            cause: END_OF_SEQUENCE,
            ..row(subject, "exact_output_swap", "I3")
        };
        let rows = [
            row("rebase_up", "exact_output_swap", "I1"),
            row("rebase_up", "exact_output_swap", "I2"),
            profit("rebase_up"),
        ];
        let merged = groups(&rows);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].invariants, ["I1", "I2", "I3"]);
        assert_eq!(merged[0].repros(), ["repro rebase_up"]);
        assert!(json(&rows).contains("\"fail_root_causes\": 1"));
    }

    #[test]
    fn a_pool_blocked_the_same_way_after_any_sequence_is_one_group() {
        let blocked = |subject, sequence, detail: &str| Row {
            cause: LIVENESS_PROBE,
            detail: detail.into(),
            ..row(subject, sequence, "I4")
        };
        let rows = [
            blocked("decimals_18", "donation", "swap fails"),
            blocked("decimals_18", "deposit_withdraw", "swap fails"),
            blocked("decimals_18", "overdraft_swap", "withdraw fails"),
            blocked("seizable", "swap_round_trip", "swap fails"),
        ];
        let groups = groups(&rows);
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].sequences, ["donation", "deposit_withdraw"]);
    }

    #[test]
    fn unrelated_findings_stay_apart() {
        let other_action = Row {
            cause: "deposit",
            ..row("rebase_up", "same_token_swap", "I2")
        };
        let other_class_profit = Row {
            cause: END_OF_SEQUENCE,
            ..row("seizable", "same_token_swap", "I3")
        };
        let rows = [
            row("rebase_up", "same_token_swap", "I1"),
            other_action,
            other_class_profit,
        ];
        assert_eq!(groups(&rows).len(), 3);
    }

    #[test]
    fn known_design_rows_group_by_documented_reason() {
        let known = |sequence: &str, reason: &str| Row {
            status: Status::KnownDesign,
            reason: reason.into(),
            ..row("fee_on_transfer", sequence, "I1")
        };
        let rows = [
            known("swap_round_trip", "books the named amount"),
            known("donation", "books the named amount"),
            known("donation", "another documented reason"),
        ];
        let groups = groups(&rows);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].sequences, ["swap_round_trip", "donation"]);
    }

    #[test]
    fn fuzz_names_round_trip() {
        assert_eq!(parse_fuzz_name("fuzz:seed=7:steps=40"), Some((7, 40)));
        assert_eq!(parse_fuzz_name("swap_round_trip"), None);
    }
}
