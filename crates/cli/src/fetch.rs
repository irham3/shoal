//! `shoal fetch`: download a deployed contract's wasm over read-only RPC so the
//! harness can run it offline. Only for contracts you own or are authorized to
//! test. This module never signs or sends a transaction.

use std::{
    fs,
    io::Write,
    path::PathBuf,
    process::{Command, ExitCode, Stdio},
};

use serde_json::Value;
use sha2::{Digest, Sha256};
use stellar_xdr::{
    ContractDataDurability, ContractExecutable, ContractId, Hash, LedgerEntryData, LedgerKey,
    LedgerKeyContractCode, LedgerKeyContractData, Limits, ReadXdr, ScAddress, ScVal, WriteXdr,
};

use crate::args::Args;

const TESTNET_RPC: &str = "https://soroban-testnet.stellar.org";
const FETCH_DIR: &str = "targets/fetched";
/// Bounds for decoding a response from an RPC we do not control. Soroban caps
/// contract code far below this.
const DECODE_LIMITS: Limits = Limits {
    depth: 200,
    len: 4 * 1024 * 1024,
};

pub fn fetch(contract: &str, args: &Args) -> Result<ExitCode, String> {
    args.only(&["network", "rpc-url"])?;
    let id = stellar_strkey::Contract::from_string(contract)
        .map_err(|_| format!("'{contract}' is not a contract id (C...)"))?;
    let rpc = rpc_url(
        args.get("network").unwrap_or("testnet"),
        args.get("rpc-url"),
    )?;

    let instance = rpc_entries(&rpc, &instance_key(id.0)?)?;
    let wasm_hash = wasm_hash_from_instance(&instance)?;
    let code = rpc_entries(&rpc, &code_key(wasm_hash)?)?;
    let wasm = wasm_from_code(&code, wasm_hash)?;

    fs::create_dir_all(FETCH_DIR).map_err(|e| format!("cannot create {FETCH_DIR}: {e}"))?;
    let path: PathBuf = [FETCH_DIR, &format!("{contract}.wasm")].iter().collect();
    fs::write(&path, &wasm).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    println!(
        "saved {} ({} bytes, sha256 {} matches the on-chain hash)",
        path.display(),
        wasm.len(),
        hex(&wasm_hash)
    );
    println!(
        "next: shoal matrix --adapter <name> --target {}",
        path.display()
    );
    Ok(ExitCode::SUCCESS)
}

/// Mainnet has no SDF-run public RPC, so it needs an explicit `--rpc-url`.
fn rpc_url(network: &str, explicit: Option<&str>) -> Result<String, String> {
    let url = match (network, explicit) {
        ("testnet" | "mainnet", Some(url)) => url,
        ("testnet", None) => TESTNET_RPC,
        ("mainnet", None) => return Err("mainnet needs --rpc-url <https://...>".into()),
        (other, _) => return Err(format!("unknown network '{other}', use testnet or mainnet")),
    };
    if !url.starts_with("https://") {
        return Err(format!("--rpc-url must start with https://, got '{url}'"));
    }
    Ok(url.to_string())
}

fn instance_key(contract: [u8; 32]) -> Result<String, String> {
    LedgerKey::ContractData(LedgerKeyContractData {
        contract: ScAddress::Contract(ContractId(Hash(contract))),
        key: ScVal::LedgerKeyContractInstance,
        durability: ContractDataDurability::Persistent,
    })
    .to_xdr_base64(Limits::none())
    .map_err(|e| format!("cannot encode the instance key: {e}"))
}

fn code_key(hash: [u8; 32]) -> Result<String, String> {
    LedgerKey::ContractCode(LedgerKeyContractCode { hash: Hash(hash) })
        .to_xdr_base64(Limits::none())
        .map_err(|e| format!("cannot encode the code key: {e}"))
}

/// Sends one `getLedgerEntries` call with curl (no shell) and returns the
/// decoded entry data.
fn rpc_entries(rpc: &str, key: &str) -> Result<LedgerEntryData, String> {
    let body = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "getLedgerEntries",
        "params": { "keys": [key] },
    })
    .to_string();
    let mut child = Command::new("curl")
        .args(["-sS", "--fail", "--max-time", "30", "--proto", "=https"])
        .args(["--max-filesize", "8388608"])
        .args([
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
            rpc,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run curl: {e}"))?;
    child
        .stdin
        .take()
        .ok_or("cannot write to curl")?
        .write_all(body.as_bytes())
        .map_err(|e| format!("cannot write to curl: {e}"))?;
    let output = child
        .wait_with_output()
        .map_err(|e| format!("curl failed: {e}"))?;
    if !output.status.success() {
        return Err(format!("RPC request to {rpc} failed"));
    }
    entry_data(&String::from_utf8_lossy(&output.stdout))
}

/// Takes the first entry of a `getLedgerEntries` response.
fn entry_data(response: &str) -> Result<LedgerEntryData, String> {
    let json: Value =
        serde_json::from_str(response).map_err(|e| format!("RPC response is not JSON: {e}"))?;
    if let Some(error) = json.get("error") {
        return Err(format!("RPC error: {error}"));
    }
    let xdr = json["result"]["entries"][0]["xdr"]
        .as_str()
        .ok_or("no ledger entry found; check the contract id and network")?;
    LedgerEntryData::from_xdr_base64(xdr, DECODE_LIMITS)
        .map_err(|e| format!("cannot decode the ledger entry: {e}"))
}

fn wasm_hash_from_instance(data: &LedgerEntryData) -> Result<[u8; 32], String> {
    let LedgerEntryData::ContractData(entry) = data else {
        return Err("expected a contract instance entry".into());
    };
    let ScVal::ContractInstance(instance) = &entry.val else {
        return Err("expected a contract instance value".into());
    };
    match &instance.executable {
        ContractExecutable::Wasm(Hash(hash)) => Ok(*hash),
        ContractExecutable::StellarAsset => {
            Err("this is a Stellar Asset Contract; it has no wasm to fetch".into())
        }
        ContractExecutable::ExternalRef(_) => {
            Err("this contract points to external code, not a wasm entry".into())
        }
    }
}

/// Returns the wasm only if its sha256 equals the hash the instance points to.
fn wasm_from_code(data: &LedgerEntryData, expected: [u8; 32]) -> Result<Vec<u8>, String> {
    let LedgerEntryData::ContractCode(entry) = data else {
        return Err("expected a contract code entry".into());
    };
    let wasm = entry.code.to_vec();
    let actual: [u8; 32] = Sha256::digest(&wasm).into();
    if actual != expected {
        return Err(format!(
            "hash mismatch: on-chain {}, downloaded {}",
            hex(&expected),
            hex(&actual)
        ));
    }
    Ok(wasm)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Recorded getLedgerEntries responses for our own testnet naive pool,
    // CCP5NJYVXN7JVKCTXZ6DDVJAHWDRP3LZYPCQ56TNDMVF6TCXJNI3IYKH.
    const INSTANCE: &str = include_str!("../tests/fixtures/naive-pool-instance.json");
    const CODE: &str = include_str!("../tests/fixtures/naive-pool-code.json");
    const POOL_HASH: &str = "12671202e687cc66b53afdea3b4cf681084c8e236b7a15d17244aaf57e92cf0f";

    #[test]
    fn instance_key_matches_the_recorded_request() {
        let id = stellar_strkey::Contract::from_string(
            "CCP5NJYVXN7JVKCTXZ6DDVJAHWDRP3LZYPCQ56TNDMVF6TCXJNI3IYKH",
        )
        .unwrap();
        let json: Value = serde_json::from_str(INSTANCE).unwrap();
        assert_eq!(
            instance_key(id.0).unwrap(),
            json["result"]["entries"][0]["key"].as_str().unwrap()
        );
    }

    #[test]
    fn recorded_pool_resolves_to_wasm_with_matching_hash() {
        let hash = wasm_hash_from_instance(&entry_data(INSTANCE).unwrap()).unwrap();
        assert_eq!(hex(&hash), POOL_HASH);

        let code = entry_data(CODE).unwrap();
        let wasm = wasm_from_code(&code, hash).unwrap();
        assert!(wasm.starts_with(b"\0asm"));

        let mut wrong = hash;
        wrong[0] ^= 1;
        assert!(wasm_from_code(&code, wrong)
            .unwrap_err()
            .contains("hash mismatch"));
    }
}
