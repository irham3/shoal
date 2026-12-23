#!/usr/bin/env python3
"""Counts mainnet contracts by the functions they export.

Reads a checkout of github.com/stellar-experimental/contract-wasms, a daily
public copy of the contracts seen on Stellar mainnet. It only reads interface
files: it runs no contract and sends nothing to the network. An upgraded
contract appears under each code it has used, so addresses are counted once.

    git clone --depth 1 --filter=blob:none --sparse \\
        https://github.com/stellar-experimental/contract-wasms
    git -C contract-wasms sparse-checkout set specs instances
    scripts/mainnet-survey.py contract-wasms
"""

import json
import pathlib
import sys

SEP41 = {"allowance", "approve", "balance", "burn", "burn_from", "decimals",
         "name", "symbol", "transfer", "transfer_from"}
# What each adapter calls, setup included.
ADAPTERS = {
    "balancer-v1 interface": {"init", "swap_exact_amount_in", "join_pool", "exit_pool", "gulp"},
    "univ2-pair interface": {"initialize", "swap", "skim", "sync", "get_reserves", "deposit",
                             "withdraw"},
    "curve-stableswap interface": {"exchange", "add_liquidity", "remove_liquidity",
                                   "get_virtual_price"},
}
EXACT_OUT = {"swap_exact_amount_out", "swap_strict_receive", "swap_exact_out"}
LIQUIDITY = {"deposit", "add_liquidity", "join_pool", "provide_liquidity"}
RESERVES = {"get_reserves", "reserves", "get_virtual_price", "query_pool_info", "gulp"}
# Routers and factories swap too, but hold no reserves of their own.
ROUTER = {"get_pools", "init_pool", "query_pools", "all_pairs", "router_pair_for", "swap_chained"}
POOLS = "AMM pools: a swap, a liquidity call and readable reserves"


def functions(spec):
    return {entry["function_v0"]["name"] for entry in spec if "function_v0" in entry}


def groups(names):
    is_token = SEP41 <= names
    swaps = any(name.startswith(("swap", "exchange")) for name in names)
    own_adapter = any(required <= names for required in ADAPTERS.values())
    is_pool = own_adapter or (swaps and bool(names & LIQUIDITY) and bool(names & RESERVES)
                              and not names & ROUTER)
    if is_token and not swaps:
        yield "SEP-41 token contracts (not the built-in SAC)"
    if is_pool:
        yield POOLS
        if names & EXACT_OUT:
            yield "  of those, with an exact-output swap"
    for label, required in ADAPTERS.items():
        if required <= names:
            yield f"  {label}"


def main(root):
    codes, contracts, versions, total = {}, {}, {}, 0
    for path in sorted((root / "specs").glob("*.json")):
        total += 1
        names = functions(json.loads(path.read_text()))
        listed = root / "instances" / path.name
        deployed = set(json.loads(listed.read_text())) if listed.exists() else set()
        for group in groups(names):
            codes[group] = codes.get(group, 0) + 1
            contracts.setdefault(group, set()).update(deployed)
            if group == POOLS:
                for address in deployed:
                    versions[address] = versions.get(address, 0) + 1
            if "-v" in sys.argv:
                print(group.strip()[:14], len(deployed), path.stem[:12], *sorted(names))
    print(f"{total} distinct contract codes read")
    for group in sorted(codes, key=lambda g: (-len(contracts[g]), g)):
        print(f"{codes[group]:5} codes {len(contracts[group]):6} contracts  {group}")
    changed = sum(count > 1 for count in versions.values())
    print(f"{changed} of the {len(versions)} pool contracts have run more than one code")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    main(pathlib.Path(sys.argv[1]))
