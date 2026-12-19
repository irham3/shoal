#!/usr/bin/env bash
# Breaks our own naive-pool on testnet with a same-token swap and prints the
# pool's books and real balance before and after, with every tx hash.
#
# Touches only contracts listed in deployments/testnet.json, which
# scripts/deploy-testnet.sh deployed. Needs the stellar CLI. Creates and funds
# a throwaway testnet identity "shoal-demo" if it does not exist.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEPLOYMENTS="$ROOT/deployments/testnet.json"
NETWORK=testnet
DEMO="${DEMO:-shoal-demo}"
AMOUNT=500000000 # 50 tokens, 7 decimals

field() { sed -n "s/.*\"$1\": \"\([A-Z0-9]*\)\".*/\1/p" "$DEPLOYMENTS" | head -1; }
POOL="$(field pool)"
TOKEN_B="$(field token_b)"
[[ -n "$POOL" && -n "$TOKEN_B" ]] || { echo "no naive_pool in $DEPLOYMENTS; run scripts/deploy-testnet.sh" >&2; exit 2; }

if ! stellar keys address "$DEMO" >/dev/null 2>&1; then
  stellar keys generate "$DEMO" --network "$NETWORK" --fund >/dev/null 2>&1
fi
USER_ADDR="$(stellar keys address "$DEMO")"

# Read-only calls are simulated and never sent.
read_call() { # id, function args...
  local id="$1"; shift
  stellar contract invoke --id "$id" --source "$DEMO" --network "$NETWORK" --send=no -- "$@" 2>/dev/null | tr -d '"'
}

# Sends a transaction and prints its hash.
send() { # id, function args...
  local id="$1"; shift
  local log
  log="$(stellar contract invoke --id "$id" --source "$DEMO" --network "$NETWORK" -- "$@" 2>&1)" || {
    echo "$log" >&2
    exit 1
  }
  grep -oE 'tx/[0-9a-f]{64}' <<<"$log" | head -1 | cut -c4-
}

books() { read_call "$POOL" reserves | sed 's/[][]//g' | cut -d, -f2; }
held() { read_call "$TOKEN_B" balance --id "$POOL"; }

report() { # label
  local b h
  b="$(books)"; h="$(held)"
  printf '%-7s books(B)=%s  held(B)=%s  held-books=%s\n' "$1" "$b" "$h" "$((h - b))"
}

echo "pool    $POOL"
echo "token B $TOKEN_B"
echo "caller  $USER_ADDR"
MINT_TX="$(send "$TOKEN_B" mint --to "$USER_ADDR" --amount "$AMOUNT")"
echo "mint tx  https://stellar.expert/explorer/testnet/tx/$MINT_TX"
report before
SWAP_TX="$(send "$POOL" swap --user "$USER_ADDR" --token_in "$TOKEN_B" --token_out "$TOKEN_B" \
  --amount_in "$AMOUNT" --min_out 0)"
echo "swap tx  https://stellar.expert/explorer/testnet/tx/$SWAP_TX  (token B in, token B out)"
report after
echo "The pool still holds the tokens, but the gap between its books and its balance grew by the amount paid in."
echo "shoal invariant I1 flags exactly this: the books moved against the holdings."
