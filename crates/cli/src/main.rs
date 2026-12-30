//! `shoal`: run a Soroban pool against misbehaving tokens and report which
//! invariant breaks.

mod args;
mod fetch;
mod zoo;

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use args::Args;
use shoal_harness::{
    adapter::AdapterKind,
    asset::Subject,
    known_design,
    layout::Layout,
    report::{self, Row, Status},
    scenario::{fixed_sequences, fuzz_sequence, run, Outcome, Placement, Sequence, Verdict},
};
use shoal_zoo::Class;

const USAGE: &str = "\
shoal: throw misbehaving tokens at a Soroban pool and see which invariant breaks

USAGE:
  shoal demo   run the exploited Comet build, its fix and the Aquarius pool from before its fix
  shoal matrix --adapter <name> [--target <pool.wasm>] [--layout <layout>] [--md <file>] [--json <file>]
  shoal run    --adapter <name> [--target <pool.wasm>] [--layout <layout>] --class <class> --sequence <name>
  shoal fuzz   --adapter <name> [--target <pool.wasm>] [--layout <layout>] [--class <class>|all] [--seed N] [--steps N] [--runs N]
  shoal zoo list
  shoal zoo mint --class <class> --to <G... or C...> [--amount <whole tokens>]
                 [--network testnet] [--source <stellar identity>] [--deployments <file>]
  shoal help | version
  shoal fetch <C... contract id> [--network testnet|mainnet] [--rpc-url <https://...>]
              read-only: saves the wasm to targets/fetched/ after checking its on-chain hash.
              Use it only on contracts you own or are authorized to test.

Adapters: balancer-v1 (Comet), univ2-pair (Soroswap pair), curve-stableswap (Curve
StableSwap, deployed through Curve's factory), aquarius (Aquarius constant-product pool,
version 1.5.0), stellar-example (the liquidity pool in Stellar's soroban-examples),
naive-pool (our broken fixture; --target is optional and defaults to the built-in copy).

Layouts: 50/50 (default), 80/20 and 3x33 (three tokens, equal weights). Only
balancer-v1 takes weights; balancer-v1 and curve-stableswap take a third token. The
50/50 pool tests the token against a plain token; the others put it last and swap it
against token 0.

Reports group non-PASS rows by root cause. Add --verbose to matrix, run or fuzz
to list every row as well.

Exit codes: 0 no FAIL rows, 1 at least one FAIL row, 2 usage or setup error.";

/// The two Comet builds `shoal demo` compares, and whether each should FAIL.
const DEMO: [(&str, &str, bool); 2] = [
    (
        "Comet ef4cbfad, the build exploited on 2026-08-25",
        "targets/comet-ef4cbfad.wasm",
        true,
    ),
    (
        "Comet d2fa3a4b, the fix",
        "targets/comet-d2fa3a4b.wasm",
        false,
    ),
];

/// The Aquarius pool `shoal demo` sends an oversized maximum to.
const DEMO_AQUARIUS: &str = "targets/aquarius-pool-03a865a.wasm";

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if raw.iter().any(|word| word == "--help" || word == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if matches!(
        raw.first().map(String::as_str),
        Some("version" | "--version" | "-V")
    ) {
        println!("shoal {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let args = match Args::parse(raw) {
        Ok(args) => args,
        Err(e) => return usage_error(&e),
    };
    let command: Vec<&str> = args.command.iter().map(String::as_str).collect();
    let result = match command.as_slice() {
        ["demo"] => demo(&args),
        ["matrix"] => matrix(&args),
        ["run"] => run_one(&args),
        ["fuzz"] => fuzz(&args),
        ["zoo", "list"] => zoo::list(&args),
        ["zoo", "mint"] => zoo::mint(&args),
        ["fetch", contract] => fetch::fetch(contract, &args),
        ["fetch"] => Err("fetch needs one contract id (C...)".into()),
        ["zoo"] => Err("zoo needs a subcommand: list or mint".into()),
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
    eprintln!("error: {message}\nRun `shoal help` for the commands and options.");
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
        read_wasm(&path)?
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

fn read_wasm(path: &str) -> Result<Vec<u8>, String> {
    let bytes = fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    if !bytes.starts_with(b"\0asm") {
        return Err(format!("{path} is not a wasm file"));
    }
    Ok(bytes)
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
        eprintln!(
            "error: no invariant was checked. Is the wasm intact, and does --adapter match it?"
        );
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

/// Finds a file of the `targets/` folder in the current folder, as in a clone,
/// or next to the binary, as in a release archive. The installer links to the
/// binary, so the link is resolved first.
fn bundled(path: &str) -> Result<PathBuf, String> {
    if Path::new(path).is_file() {
        return Ok(path.into());
    }
    env::current_exe()
        .and_then(fs::canonicalize)
        .ok()
        .and_then(|exe| Some(exe.parent()?.join(path)))
        .filter(|file| file.is_file())
        .ok_or_else(|| {
            format!("cannot find {path}. Run the demo from a shoal clone or a release archive")
        })
}

/// Runs the matrix on both builds in `DEMO`, then one oversized maximum on the
/// Aquarius pool from before its fix. Succeeds only when the exploited build
/// and the Aquarius pool fail and the fixed build does not.
fn demo(args: &Args) -> Result<ExitCode, String> {
    args.only(&[])?;
    let target = |kind, path: &str| -> Result<Target, String> {
        let path = bundled(path)?.display().to_string();
        let wasm = read_wasm(&path)?;
        Ok(Target {
            kind,
            layout: Layout::default(),
            path,
            wasm,
        })
    };
    let mut as_expected = true;
    for (title, path, should_fail) in DEMO {
        let t = target(AdapterKind::BalancerV1, path)?;
        println!("{title}\n");
        let rows = rows_for(&t, &run_all(&t, &Subject::all(), &fixed_sequences()));
        println!("{}", report::failures(&rows));
        as_expected &= (report::count(&rows, Status::Fail) > 0) == should_fail;
    }
    let aquarius = target(AdapterKind::Aquarius, DEMO_AQUARIUS)?;
    println!("Aquarius pool v1.5.0, from before the fix of 2026-12-06\n");
    let oversized: Vec<Sequence> = fixed_sequences()
        .into_iter()
        .filter(|s| s.name == "exact_output_swap")
        .collect();
    let quiet = Subject::Zoo(Class::TransferReturnsQuietly);
    let rows = rows_for(&aquarius, &run_all(&aquarius, &[quiet], &oversized));
    println!("{}", report::failures(&rows));
    as_expected &= report::count(&rows, Status::Fail) > 0;

    if as_expected {
        println!(
            "shoal reports both bugs in the code from before each fix, and none in the Comet fix."
        );
        Ok(ExitCode::SUCCESS)
    } else {
        eprintln!("error: the result differs from the published one, see docs/results.md");
        Ok(ExitCode::from(1))
    }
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
            "sequence {name} needs an issuer power that {class} lacks, or a function that the pool lacks"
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
    if steps == 0 || runs == 0 {
        return Err("--steps and --runs must be at least 1".into());
    }
    let end = seed
        .checked_add(runs)
        .ok_or("--seed plus --runs is too large")?;
    println!("fuzz: seeds {seed}..{end} with {steps} steps each");
    let sequences: Vec<Sequence> = (seed..end).map(|s| fuzz_sequence(s, steps)).collect();
    let rows = rows_for(&t, &run_all(&t, &subjects(args)?, &sequences));
    print!("{}", report::text(&rows, args.flag("verbose")));
    Ok(exit_for(&rows))
}
