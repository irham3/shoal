//! `shoal zoo`: list the token classes and mint them on testnet.

use std::{
    fs,
    process::{Command, ExitCode},
};

use shoal_zoo::Class;

use crate::args::Args;

/// Our testnet contracts, used unless `--deployments` names another file.
const DEPLOYMENTS: &str = include_str!("../../../deployments/testnet.json");

pub fn list(args: &Args) -> Result<ExitCode, String> {
    args.only(&[])?;
    for class in Class::ADVERSARIAL {
        println!("{:<26} {} decimals", class.name(), class.decimals());
    }
    println!(
        "{:<26} real SAC, issuer revokes authorization (harness only)",
        "sac_revoke"
    );
    println!(
        "{:<26} real SAC, issuer claws back (harness only)",
        "sac_clawback"
    );
    Ok(ExitCode::SUCCESS)
}

/// A Stellar account (G...) or contract (C...) strkey.
fn is_strkey(text: &str) -> bool {
    text.len() == 56
        && (text.starts_with('G') || text.starts_with('C'))
        && text
            .bytes()
            .all(|b| b.is_ascii_uppercase() || (b'2'..=b'7').contains(&b))
}

/// Finds `"<key>": "<value>"` in our own deployments file. The file is
/// written by scripts/deploy-testnet.sh with one such pair per line.
fn lookup(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\": \"");
    let start = json.find(&needle)? + needle.len();
    let end = json[start..].find('"')? + start;
    Some(json[start..end].to_string())
}

/// Mints zoo tokens on testnet by calling the stellar CLI. `mint` on a zoo
/// token is open to anyone, so any funded identity works as `--source`.
pub fn mint(args: &Args) -> Result<ExitCode, String> {
    args.only(&["class", "to", "amount", "network", "source", "deployments"])?;
    let network = args.get("network").unwrap_or("testnet");
    if network != "testnet" {
        return Err("zoo tokens are deployed on testnet only".into());
    }
    let class_name = args.require("class")?;
    let class = Class::from_name(class_name)
        .ok_or_else(|| format!("unknown class '{class_name}', see `shoal zoo list`"))?;
    let to = args.require("to")?;
    if !is_strkey(to) {
        return Err(format!("--to must be a G... or C... address, got '{to}'"));
    }
    let whole: i128 = args.number("amount", 1_000)?;
    if !(1..=1_000_000_000).contains(&whole) {
        return Err("--amount must be between 1 and 1000000000 whole tokens".into());
    }
    let amount = whole * 10i128.pow(class.decimals());
    let (file, json) = match args.get("deployments") {
        Some(file) => (
            file,
            fs::read_to_string(file).map_err(|e| format!("cannot read {file}: {e}"))?,
        ),
        None => ("the built-in deployments", DEPLOYMENTS.to_string()),
    };
    let id = lookup(&json, class.name())
        .filter(|id| is_strkey(id))
        .ok_or_else(|| format!("no contract id for {} in {file}", class.name()))?;
    let source = args.get("source").unwrap_or("shoal-deployer");

    println!("minting {whole} {} to {to} via {id}", class.name());
    let status = Command::new("stellar")
        .args([
            "contract",
            "invoke",
            "--id",
            &id,
            "--source",
            source,
            "--network",
            network,
        ])
        .args(["--", "mint", "--to", to, "--amount", &amount.to_string()])
        .status()
        .map_err(|e| format!("cannot run the stellar CLI: {e}"))?;
    Ok(if status.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strkeys_are_checked() {
        assert!(is_strkey(
            "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
        ));
        assert!(!is_strkey("--source=evil"));
        assert!(!is_strkey(
            "SAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
        ));
    }

    #[test]
    fn deployment_lookup_reads_one_pair() {
        let json = "{\n  \"zoo\": {\n    \"fee_on_transfer\": \"CABC\"\n  }\n}";
        assert_eq!(lookup(json, "fee_on_transfer").as_deref(), Some("CABC"));
        assert_eq!(lookup(json, "rebase_up"), None);
    }
}
