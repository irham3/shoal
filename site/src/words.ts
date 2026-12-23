import data from "virtual:reports";

export const REPO = "https://github.com/irham3/shoal";
export const HOME = "/";
export const DOCS = "/docs";
export const INSTALL = "curl -fsSL https://shoal-soroban.vercel.app/install.sh | sh";
export const SOURCE = "git clone https://github.com/irham3/shoal && cd shoal\ncargo run -p shoal-cli -- demo";

export const TOKENS = [
  { id: "fee_on_transfer", name: "Fee on transfer", text: "Burns 1% of every transfer, so the pool receives less than the amount named." },
  { id: "rebase_up", name: "Rebase up", text: "The issuer raises a holder's balance with no transfer." },
  { id: "rebase_down", name: "Rebase down", text: "The issuer lowers a holder's balance with no transfer." },
  { id: "balance_liar", name: "Balance liar", text: "balance() reports 1% more than the holder can move." },
  { id: "freezable", name: "Freezable", text: "The issuer blocks transfers from or to an address." },
  { id: "seizable", name: "Seizable", text: "The issuer takes tokens from any holder." },
  { id: "decimals_0", name: "0 decimals", text: "Reports 0 decimals, so one unit is a whole token." },
  { id: "decimals_18", name: "18 decimals", text: "Reports 18 decimals, far more than the 7 a Stellar asset uses." },
  { id: "transfer_returns_quietly", name: "Quiet transfer", text: "Returns without an error when it cannot pay. A negative amount moves nothing." },
  { id: "sac_revoke", name: "SAC revoke", text: "A real Stellar Asset Contract whose issuer revokes authorization." },
  { id: "sac_clawback", name: "SAC clawback", text: "A real Stellar Asset Contract whose issuer claws tokens back." },
] as const;

export const SEQUENCES: Record<string, string> = {
  swap_round_trip: "Swap and swap back",
  same_token_swap: "Swap a token for itself",
  zero_and_negative: "Zero and negative amounts",
  deposit_withdraw: "Deposit, then withdraw",
  donation: "Tokens sent in for free",
  overdraft_swap: "Swap more than you own",
  exact_output_swap: "Name the amount out, oversize the maximum",
  balance_drop: "Issuer lowers the balance",
  blocked_trader: "Issuer blocks the trader",
  rebase_up: "Issuer raises the balance",
};

/** The verdict of a check the pool has no function for. */
export const ABSENT = 3;

export const COLUMN_HEADS = ["Swap, back", "Same token", "Zero, minus", "Deposit", "Donation", "Overdraft", "Exact out", "Issuer acts"];

export const INVARIANTS = [
  "The books match what the pool holds",
  "The product of reserves never drops",
  "No trader ends up ahead",
  "The pool still works after a resync",
];

export function describe(pool: number, fish: number) {
  const [row, col, sequence] = data.slots[fish];
  const report = data.pools[pool];
  const [verdict, detail] = report.odd[fish] ?? [0, ""];
  return {
    token: TOKENS[row],
    sequence: SEQUENCES[sequence],
    invariant: col % 4,
    verdict,
    detail,
    command: report.repro.replace("{s}", sequence).replace("{t}", TOKENS[row].id).replace("cargo run -p shoal-cli -- ", "shoal "),
  };
}
