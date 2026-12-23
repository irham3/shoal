#!/usr/bin/env bash
# Deploys one zoo token per class, two plain tokens and a seeded naive-pool to
# Stellar testnet, then writes the contract IDs to deployments/testnet.json.
#
# Testnet only. Needs the stellar CLI and a funded identity, by default
# "shoal-deployer":
#   stellar keys generate shoal-deployer --network testnet --fund
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SOURCE="${SOURCE:-shoal-deployer}"
NETWORK=testnet
OUT="$ROOT/deployments/testnet.json"
WASM_DIR="$ROOT/target/wasm32v1-none/release"

cd "$ROOT"
stellar contract build --package shoal-zoo >/dev/null
stellar contract build --package shoal-naive-pool >/dev/null
ADMIN="$(stellar keys address "$SOURCE")"

invoke() { # id, function args...
  local id="$1"; shift
  stellar contract invoke --id "$id" --source "$SOURCE" --network "$NETWORK" -- "$@" >/dev/null
}

deploy_token() { # hash, class number, param, name, symbol
  stellar contract deploy --wasm-hash "$1" --source "$SOURCE" --network "$NETWORK" -- \
    --admin "$ADMIN" --class "$2" --param "$3" --name "$4" --symbol "$5"
}

ZOO_HASH="$(stellar contract upload --wasm "$WASM_DIR/shoal_zoo.wasm" --source "$SOURCE" --network "$NETWORK")"
POOL_HASH="$(stellar contract upload --wasm "$WASM_DIR/shoal_naive_pool.wasm" --source "$SOURCE" --network "$NETWORK")"

# Class numbers and default params, as in crates/zoo/src/class.rs.
CLASSES=(fee_on_transfer:1:100 rebase_up:2:0 rebase_down:3:0 balance_liar:4:100 freezable:5:0
  seizable:6:0 decimals_0:7:0 decimals_18:8:0 transfer_returns_quietly:9:0)

ZOO_LINES=()
for entry in "${CLASSES[@]}"; do
  IFS=: read -r name number param <<<"$entry"
  id="$(deploy_token "$ZOO_HASH" "$number" "$param" "shoal $name" "ZOO")"
  echo "zoo $name: $id"
  ZOO_LINES+=("    \"$name\": \"$id\"")
done

TOKEN_A="$(deploy_token "$ZOO_HASH" 0 0 "shoal plain A" "SHA")"
TOKEN_B="$(deploy_token "$ZOO_HASH" 0 0 "shoal plain B" "SHB")"
POOL="$(stellar contract deploy --wasm-hash "$POOL_HASH" --source "$SOURCE" --network "$NETWORK" -- \
  --token_a "$TOKEN_A" --token_b "$TOKEN_B")"
echo "naive pool: $POOL (tokens $TOKEN_A, $TOKEN_B)"

# Seed the pool with 10,000 of each plain token (7 decimals).
SEED=100000000000
invoke "$TOKEN_A" mint --to "$ADMIN" --amount "$SEED"
invoke "$TOKEN_B" mint --to "$ADMIN" --amount "$SEED"
invoke "$POOL" deposit --user "$ADMIN" --amount_a "$SEED" --amount_b "$SEED"

# A second pool sells plain B for the token that ignores negative transfers.
QUIET="$(printf '%s\n' "${ZOO_LINES[@]}" | sed -n 's/.*"transfer_returns_quietly": "\([A-Z0-9]*\)".*/\1/p')"
EXACT_OUT_POOL="$(stellar contract deploy --wasm-hash "$POOL_HASH" --source "$SOURCE" --network "$NETWORK" -- \
  --token_a "$QUIET" --token_b "$TOKEN_B")"
echo "exact-output pool: $EXACT_OUT_POOL (tokens $QUIET, $TOKEN_B)"
invoke "$QUIET" mint --to "$ADMIN" --amount "$SEED"
invoke "$TOKEN_B" mint --to "$ADMIN" --amount "$SEED"
invoke "$EXACT_OUT_POOL" deposit --user "$ADMIN" --amount_a "$SEED" --amount_b "$SEED"

mkdir -p "$(dirname "$OUT")"
{
  echo "{"
  echo "  \"network\": \"$NETWORK\","
  echo "  \"deployed_at\": \"$(date -u +%Y-%m-%dT%H:%M:%SZ)\","
  echo "  \"deployer\": \"$ADMIN\","
  echo "  \"zoo_wasm_hash\": \"$ZOO_HASH\","
  echo "  \"naive_pool_wasm_hash\": \"$POOL_HASH\","
  echo "  \"zoo\": {"
  (IFS=$'\n'; echo "${ZOO_LINES[*]}" | sed '$!s/$/,/')
  echo "  },"
  echo "  \"naive_pool\": {"
  echo "    \"pool\": \"$POOL\","
  echo "    \"token_a\": \"$TOKEN_A\","
  echo "    \"token_b\": \"$TOKEN_B\""
  echo "  },"
  echo "  \"exact_out_pool\": {"
  echo "    \"exact_out_pool\": \"$EXACT_OUT_POOL\","
  echo "    \"exact_out_wasm_hash\": \"$POOL_HASH\","
  echo "    \"exact_out_token_in\": \"$QUIET\","
  echo "    \"exact_out_token_out\": \"$TOKEN_B\""
  echo "  }"
  echo "}"
} >"$OUT"
echo "wrote $OUT"
