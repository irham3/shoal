#!/usr/bin/env bash
# Breaks our own naive-pool on testnet and prints the state before and after,
# with every tx hash.
#
#   scripts/live-demo.sh                 a same-token swap breaks the books
#   scripts/live-demo.sh oversized-max   an oversized maximum buys tokens for nothing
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

need() { # deployments field
  local value
  value="$(field "$1")"
  [[ -n "$value" ]] || { echo "no $1 in $DEPLOYMENTS; run scripts/deploy-testnet.sh" >&2; exit 2; }
  echo "$value"
}

books() { read_call "$POOL" reserves | sed 's/[][]//g' | cut -d, -f2; }
held() { read_call "$TOKEN_B" balance --id "$POOL"; }

report() { # label
  local b h
  b="$(books)"; h="$(held)"
  printf '%-7s books(B)=%s  held(B)=%s  held-books=%s\n' "$1" "$b" "$h" "$((h - b))"
}

same_token() {
  POOL="$(need pool)"
  TOKEN_B="$(need token_b)"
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
  echo "The books missed the tokens paid in, so the gap between them and the balance grew by that amount."
  echo "shoal invariant I1 flags exactly this: the books moved against the holdings."
}

oversized_max() {
  local pool paid bought tx
  pool="$(need exact_out_pool)"
  paid="$(need exact_out_token_in)"
  bought="$(need exact_out_token_out)"
  wallet() { # label
    printf '%-7s caller holds: paid-with token=%s  bought token=%s\n' "$1" \
      "$(read_call "$paid" balance --id "$USER_ADDR")" "$(read_call "$bought" balance --id "$USER_ADDR")"
  }
  echo "pool    $pool"
  echo "caller  $USER_ADDR"
  wallet before
  tx="$(send "$pool" swap_exact_out --user "$USER_ADDR" --token_in "$paid" --token_out "$bought" \
    --amount_out "$AMOUNT" --max_in 340282366920938463463374607431768211455)"
  echo "swap tx  https://stellar.expert/explorer/testnet/tx/$tx  (maximum: 2^128 - 1)"
  wallet after
  echo "The caller got 50 tokens and paid nothing. shoal reports this as I1, I2 and I3."
}

case "${1:-same-token}" in
  same-token) same_token ;;
  oversized-max) oversized_max ;;
  *) echo "usage: scripts/live-demo.sh [same-token|oversized-max]" >&2; exit 2 ;;
esac
