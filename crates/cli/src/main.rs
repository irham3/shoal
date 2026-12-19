//! `shoal`: run a Soroban pool against misbehaving tokens and report which
//! invariant breaks.

mod args;
mod fetch;
mod zoo;

use std::{fs, process::ExitCode};

use args::Args;
use shoal_harness::{
    adapter::AdapterKind,
    asset::Subject,
    known_design,
    layout::Layout,
    report::{self, Row, Status},
    scenario::{fixed_sequences, fuzz_sequence, run, Outcome, Placement, Sequence, Verdict},
};

const USAGE: &str = "\
shoal: throw misbehaving tokens at a Soroban pool and see which invariant breaks

USAGE:
  shoal matrix --adapter <name> [--target <pool.wasm>] [--layout <layout>] [--md <file>] [--json <file>]
  shoal run    --adapter <name> [--target <pool.wasm>] [--layout <layout>] --class <class> --sequence <name>
  shoal fuzz   --adapter <name> [--target <pool.wasm>] [--layout <layout>] [--class <class>|all] [--seed N] [--steps N] [--runs N]
  shoal zoo list
  shoal zoo mint --class <class> --to <G... or C...> [--amount <whole tokens>]
                 [--network testnet] [--source <stellar identity>] [--deployments <file>]
  shoal fetch <C... contract id> [--network testnet|mainnet] [--rpc-url <https://...>]
              read-only: saves the wasm to targets/fetched/ after checking its on-chain hash.
              Use it only on contracts you own or are authorized to test.

Adapters: balancer-v1 (Comet), univ2-pair (Soroswap pair), curve-stableswap (Curve
StableSwap, deployed through Curve's factory), naive-pool (our broken fixture; --target is
optional and defaults to the built-in copy).

Layouts: 50/50 (default), 80/20 and 3x33 (three tokens, equal weights). Only
balancer-v1 takes weights; balancer-v1 and curve-stableswap take a third token. The 50/50 pool tests the token against a
plain token; the others put it last and swap it against token 0.

Reports group non-PASS rows by root cause. Add --verbose to matrix, run or fuzz
to list every row as well.

Exit codes: 0 no FAIL rows, 1 at least one FAIL row, 2 usage or setup error.";

fn main() -> ExitCode {
    let args = match Args::parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(e) => return usage_error(&e),
    };
    let command: Vec<&str> = args.command.iter().map(String::as_str).collect();
    let result = match command.as_slice() {
        ["matrix"] => matrix(&args),
        ["run"] => run_one(&args),
        ["fuzz"] => fuzz(&args),
        ["zoo", "list"] => zoo::list(&args),
        ["zoo", "mint"] => zoo::mint(&args),
        ["fetch", contract] => fetch::fetch(contract, &args),
        [] | ["help"] => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => Err(format!("unknown command '{}'", command.join(" "))),
    };
    match result {
        Ok(code) => code,
        Err(e) => usage_error(&e),
    }
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("error: {message}\n\n{USAGE}");
    ExitCode::from(2)
}

/// The pool under test: adapter, layout, wasm bytes and the path for
/// reports.
struct Target {
    kind: AdapterKind,
    layout: Layout,
    path: String,
    wasm: Vec<u8>,
}

fn target(args: &Args) -> Result<Target, String> {
    let name = args.require("adapter")?;
    let kind = AdapterKind::from_name(name).ok_or_else(|| {
        let known: Vec<_> = AdapterKind::ALL.iter().map(|k| k.name()).collect();
        format!(
            "unknown adapter '{name}', expected one of {}",
            known.join(", ")
        )
    })?;
    let path = match (args.get("target"), kind) {
        (Some(path), _) => path.to_string(),
        (None, AdapterKind::NaivePool) => String::new(),
        (None, _) => return Err(format!("--target is required for {name}")),
    };
    let wasm = if path.is_empty() {
        Vec::new()
    } else {
        let bytes = fs::read(&path).map_err(|e| format!("cannot read {path}: {e}"))?;
        if !bytes.starts_with(b"\0asm") {
            return Err(format!("{path} is not a wasm file"));
        }
        bytes
    };
    let layout = match args.get("layout") {
        None => Layout::default(),
        Some(name) => Layout::from_name(name).ok_or_else(|| {
            let known: Vec<_> = Layout::ALL.iter().map(|l| l.name()).collect();
            format!(
                "unknown layout '{name}', expected one of {}",
                known.join(", ")
            )
        })?,
    };
    kind.check_weights(layout.weights())
        .map_err(|e| format!("--layout {}: {e}", layout.name()))?;
    Ok(Target {
        kind,
        layout,
        path,
        wasm,
    })
}

fn subjects(args: &Args) -> Result<Vec<Subject>, String> {
    match args.get("class") {
        None | Some("all") => Ok(Subject::all().to_vec()),
        Some(name) => Subject::from_name(name)
            .map(|s| vec![s])
            .ok_or_else(|| format!("unknown class '{name}', see `shoal zoo list`")),
    }
}

/// 1 on any FAIL. 2 when nothing was checked at all, so that a wrong
/// `--adapter` cannot pass a CI job.
fn exit_for(rows: &[Row]) -> ExitCode {
    let count = |status| report::count(rows, status);
    if count(Status::Fail) > 0 {
        ExitCode::from(1)
    } else if count(Status::Pass) + count(Status::KnownDesign) == 0 {
        eprintln!("error: no invariant was checked. Does --adapter match this pool wasm?");
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}

fn rows_for(t: &Target, outcomes: &[Outcome]) -> Vec<Row> {
    report::rows(
        &t.path,
        t.kind,
        t.layout,
        outcomes,
        &known_design::for_adapter(t.kind),
    )
}

fn run_all(t: &Target, subjects: &[Subject], sequences: &[Sequence]) -> Vec<Outcome> {
    subjects
        .iter()
        .flat_map(|&subject| {
            sequences.iter().filter_map(move |seq| {
                run(
                    t.kind,
                    &t.wasm,
                    Placement::for_layout(t.layout),
                    subject,
                    seq,
                )
            })
        })
        .collect()
}

fn matrix(args: &Args) -> Result<ExitCode, String> {
    args.only(&[
        "adapter", "target", "layout", "md", "json", "class", "verbose",
    ])?;
    let t = target(args)?;
    let rows = rows_for(&t, &run_all(&t, &subjects(args)?, &fixed_sequences()));
    print!("{}", report::text(&rows, args.flag("verbose")));
    if let Some(path) = args.get("md") {
        fs::write(path, report::markdown(&rows))
            .map_err(|e| format!("cannot write {path}: {e}"))?;
    }
    if let Some(path) = args.get("json") {
        fs::write(path, report::json(&rows)).map_err(|e| format!("cannot write {path}: {e}"))?;
    }
    Ok(exit_for(&rows))
}

fn run_one(args: &Args) -> Result<ExitCode, String> {
    args.only(&[
        "adapter", "target", "layout", "class", "sequence", "verbose",
    ])?;
    let t = target(args)?;
    let class = args.require("class")?;
    let subject = Subject::from_name(class)
        .ok_or_else(|| format!("unknown class '{class}', see `shoal zoo list`"))?;
    let name = args.require("sequence")?;
    let sequence = fixed_sequences()
        .into_iter()
        .find(|s| s.name == name)
        .ok_or_else(|| {
            let known: Vec<_> = fixed_sequences().into_iter().map(|s| s.name).collect();
            format!(
                "unknown sequence '{name}', expected one of {}",
                known.join(", ")
            )
        })?;
    let Some(outcome) = run(
        t.kind,
        &t.wasm,
        Placement::for_layout(t.layout),
        subject,
        &sequence,
    ) else {
        return Err(format!(
            "sequence {name} needs an issuer power that {class} does not have"
        ));
    };
    for line in &outcome.trace {
        println!("  {line}");
    }
    for check in &outcome.checks {
        let mark = match check.verdict {
            Verdict::Pass => "pass",
            Verdict::Fail => "FAIL",
            Verdict::Note => "note",
        };
        println!("{} {mark} {}", check.invariant.code(), check.detail);
    }
    let rows = rows_for(&t, std::slice::from_ref(&outcome));
    print!("{}", report::text(&rows, args.flag("verbose")));
    Ok(exit_for(&rows))
}

fn fuzz(args: &Args) -> Result<ExitCode, String> {
    args.only(&[
        "adapter", "target", "layout", "class", "seed", "steps", "runs", "verbose",
    ])?;
    let t = target(args)?;
    let seed: u64 = args.number("seed", 1)?;
    let steps: usize = args.number("steps", 40)?;
    let runs: u64 = args.number("runs", 1)?;
    println!(
        "fuzz: seeds {seed}..{} with {steps} steps each",
        seed + runs
    );
    let sequences: Vec<Sequence> = (seed..seed + runs)
        .map(|s| fuzz_sequence(s, steps))
        .collect();
    let rows = rows_for(&t, &run_all(&t, &subjects(args)?, &sequences));
    print!("{}", report::text(&rows, args.flag("verbose")));
    Ok(exit_for(&rows))
}
