//! Known-design entries: documented or inherent pool behavior that should be
//! reported as KNOWN-DESIGN instead of FAIL. One file per adapter under
//! `known_design/`, in a small TOML subset: `[[entry]]` tables of
//! `key = "string"` lines.

use crate::{adapter::AdapterKind, scenario::Verdict};

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct KnownDesign {
    pub subject: String,
    pub sequence: String,
    pub invariant: String,
    pub reason: String,
    pub source: String,
    /// "FAIL" or "NOTE" to match only that verdict; empty matches both.
    pub result: String,
}

impl KnownDesign {
    /// Whether this entry explains a non-PASS check.
    pub fn matches(
        &self,
        subject: &str,
        sequence: &str,
        invariant: &str,
        verdict: Verdict,
    ) -> bool {
        let field = |pattern: &str, value: &str| match pattern.strip_suffix('*') {
            Some(prefix) => value.starts_with(prefix),
            None => pattern == value,
        };
        let verdict_ok = match self.result.as_str() {
            "FAIL" => verdict == Verdict::Fail,
            "NOTE" => verdict == Verdict::Note,
            _ => verdict != Verdict::Pass,
        };
        verdict_ok
            && field(&self.subject, subject)
            && field(&self.sequence, sequence)
            && self.invariant == invariant
    }
}

/// The entries shipped for an adapter. The naive pool has none: its bugs are
/// the point.
pub fn for_adapter(kind: AdapterKind) -> Vec<KnownDesign> {
    let text = match kind {
        AdapterKind::BalancerV1 => include_str!("../known_design/balancer-v1.toml"),
        AdapterKind::UniV2Pair => include_str!("../known_design/univ2-pair.toml"),
        AdapterKind::NaivePool => "",
        AdapterKind::CurveStableSwap => include_str!("../known_design/curve-stableswap.toml"),
        AdapterKind::Aquarius => include_str!("../known_design/aquarius.toml"),
        AdapterKind::StellarExample => {
            include_str!("../known_design/stellar-example.toml")
        }
    };
    parse(text).expect("shipped known-design files parse")
}

/// Parses the TOML subset. Returns the 1-based line of the first error.
pub fn parse(text: &str) -> Result<Vec<KnownDesign>, usize> {
    let mut entries: Vec<KnownDesign> = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[entry]]" {
            entries.push(KnownDesign::default());
            continue;
        }
        let entry = entries.last_mut().ok_or(n + 1)?;
        let (key, value) = line.split_once('=').ok_or(n + 1)?;
        let value = value
            .trim()
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .ok_or(n + 1)?
            .to_string();
        let slot = match key.trim() {
            "subject" => &mut entry.subject,
            "sequence" => &mut entry.sequence,
            "invariant" => &mut entry.invariant,
            "reason" => &mut entry.reason,
            "source" => &mut entry.source,
            "result" => &mut entry.result,
            _ => return Err(n + 1),
        };
        *slot = value;
    }
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_files_parse_and_cite_sources() {
        for kind in AdapterKind::ALL {
            for entry in for_adapter(kind) {
                assert!(entry.source.starts_with("https://"), "{entry:?}");
                assert!(!entry.reason.is_empty(), "{entry:?}");
            }
        }
    }

    #[test]
    fn wildcards_and_result_filter() {
        let entries = parse(
            "[[entry]]\nsubject = \"*\"\nsequence = \"*\"\ninvariant = \"I4\"\nresult = \"NOTE\"\n",
        )
        .unwrap();
        assert!(entries[0].matches("x", "y", "I4", Verdict::Note));
        assert!(!entries[0].matches("x", "y", "I4", Verdict::Fail));
        assert!(!entries[0].matches("x", "y", "I1", Verdict::Note));
    }

    #[test]
    fn a_trailing_star_matches_a_prefix() {
        let entries =
            parse("[[entry]]\nsubject = \"*\"\nsequence = \"fuzz:*\"\ninvariant = \"I1\"\n")
                .unwrap();
        assert!(entries[0].matches("x", "fuzz:seed=1:steps=2", "I1", Verdict::Fail));
        assert!(!entries[0].matches("x", "exact_output_swap", "I1", Verdict::Fail));
    }

    #[test]
    fn bad_line_is_reported() {
        assert_eq!(parse("[[entry]]\nsubject = nope\n"), Err(2));
    }
}
