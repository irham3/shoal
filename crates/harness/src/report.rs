//! Turns outcomes into report rows, and rows into text, Markdown and JSON.

use crate::{
    adapter::AdapterKind,
    known_design::KnownDesign,
    scenario::{Outcome, Verdict},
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
    pub detail: String,
    /// For KNOWN-DESIGN rows: why, and where it is documented.
    pub reason: String,
    pub source: String,
    pub repro: String,
}

/// The command that replays one outcome.
pub fn repro(target: &str, kind: AdapterKind, subject: &str, sequence: &str) -> String {
    let mut cmd = String::from("cargo run -p shoal-cli --");
    match parse_fuzz_name(sequence) {
        Some((seed, steps)) => cmd.push_str(&format!(" fuzz --seed {seed} --steps {steps}")),
        None => cmd.push_str(&format!(" run --sequence {sequence}")),
    }
    if !target.is_empty() {
        cmd.push_str(&format!(" --target {target}"));
    }
    cmd.push_str(&format!(" --adapter {} --class {subject}", kind.name()));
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
                detail: check.detail.clone(),
                reason: entry.map(|e| e.reason.clone()).unwrap_or_default(),
                source: entry.map(|e| e.source.clone()).unwrap_or_default(),
                repro: repro(target, kind, subject, &outcome.sequence),
            });
        }
    }
    rows
}

pub fn count(rows: &[Row], status: Status) -> usize {
    rows.iter().filter(|r| r.status == status).count()
}

fn summary(rows: &[Row]) -> String {
    format!(
        "{} checks: {} PASS, {} FAIL, {} KNOWN-DESIGN, {} NOTE",
        rows.len(),
        count(rows, Status::Pass),
        count(rows, Status::Fail),
        count(rows, Status::KnownDesign),
        count(rows, Status::Note),
    )
}

/// Terminal output: one line per non-PASS row, then the summary.
pub fn text(rows: &[Row]) -> String {
    let mut out = String::new();
    for r in rows.iter().filter(|r| r.status != Status::Pass) {
        out.push_str(&format!(
            "{:<12} {:<24} {:<18} {:<5} {}\n",
            r.status.label(),
            r.subject,
            r.sequence,
            r.invariant,
            if r.status == Status::KnownDesign {
                &r.reason
            } else {
                &r.detail
            }
        ));
        if r.status == Status::Fail {
            out.push_str(&format!("{:>13}repro: {}\n", "", r.repro));
        }
    }
    out.push_str(&summary(rows));
    out.push('\n');
    out
}

fn md_cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

/// Markdown: the summary, then a table of every non-PASS row.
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
    out.push_str("\n\n| target | class | sequence | invariant | result | detail | repro |\n|---|---|---|---|---|---|---|\n");
    for r in rows.iter().filter(|r| r.status != Status::Pass) {
        let detail = if r.status == Status::KnownDesign {
            format!("{} ([source]({}))", r.reason, r.source)
        } else {
            r.detail.clone()
        };
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | `{}` |\n",
            md_cell(&r.target),
            r.subject,
            md_cell(&r.sequence),
            r.invariant,
            r.status.label(),
            md_cell(&detail),
            md_cell(&r.repro),
        ));
    }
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

/// JSON: an array of every row, PASS included.
pub fn json(rows: &[Row]) -> String {
    let items: Vec<String> = rows
        .iter()
        .map(|r| {
            let fields = [
                ("target", json_str(&r.target)),
                ("adapter", json_str(r.adapter)),
                ("class", json_str(r.subject)),
                ("sequence", json_str(&r.sequence)),
                ("invariant", json_str(r.invariant)),
                ("result", json_str(r.status.label())),
                ("detail", json_str(&r.detail)),
                ("reason", json_str(&r.reason)),
                ("source", json_str(&r.source)),
                ("repro", json_str(&r.repro)),
            ];
            let body: Vec<String> = fields
                .iter()
                .map(|(k, v)| format!("\"{k}\": {v}"))
                .collect();
            format!("  {{{}}}", body.join(", "))
        })
        .collect();
    format!("[\n{}\n]\n", items.join(",\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_escapes_quotes_and_control_characters() {
        assert_eq!(json_str("a\"b\\c\nd\u{1}"), "\"a\\\"b\\\\c\\nd\\u0001\"");
    }

    #[test]
    fn fuzz_names_round_trip() {
        assert_eq!(parse_fuzz_name("fuzz:seed=7:steps=40"), Some((7, 40)));
        assert_eq!(parse_fuzz_name("swap_round_trip"), None);
    }
}
