import { readFileSync } from "node:fs";
import { marked } from "marked";
import type { Chapter, Reports } from "../src/content";

const REPO = "https://github.com/irham3/shoal";
const repoFile = (path: string) => readFileSync(new URL(`../../${path}`, import.meta.url), "utf8");

/** Files the pages are built from, so the dev server can reload when one changes. */
export const SOURCES = ["README.md", "docs/github-action.md"];

/** The Markdown under one heading, up to the next heading of the same or a higher level. */
function under(source: string, heading: string) {
  const start = source.indexOf(`\n${heading}\n`);
  if (start < 0) throw new Error(`missing heading ${heading}`);
  const body = source.slice(start + heading.length + 2);
  const end = body.search(new RegExp(`^#{1,${heading.indexOf(" ")}} `, "m"));
  return end < 0 ? body : body.slice(0, end);
}

const html = (markdown: string) =>
  marked
    .parse(markdown, { async: false })
    .replaceAll(/href="(?!https?:|#)([^"]+)"/g, `href="${REPO}/blob/main/$1"`)
    .replaceAll("<table>", '<div class="table" tabindex="0" role="group" aria-label="Table"><table>')
    .replaceAll("</table>", "</table></div>");

export function chapters(): Chapter[] {
  const [readme, action] = SOURCES.map(repoFile);
  return [
    { id: "run", title: "Run it", html: html(under(readme, "## How to run")) },
    { id: "tokens", title: "The tokens", html: html(under(readme, "### The token zoo")) },
    { id: "rules", title: "The four rules", html: html(under(readme, "### The invariants")) },
    { id: "labels", title: "Read a report", html: html(`${under(readme, "### Sequences")}\n${under(readme, "### Results labels")}`) },
    { id: "results", title: "Results so far", html: html(under(readme, "## Results")) },
    { id: "ci", title: "In CI", html: html(action.slice(action.indexOf("\n")).replaceAll(/^## /gm, "### ")) },
    { id: "limits", title: "Limits", html: html(under(readme, "## Limits")) },
  ];
}

type Row = { class: string; sequence: string; invariant: string; result: string; detail: string; repro: string };
type Report = { summary: Reports["pools"][number]["summary"]; rows: Row[] };

const POOLS = [
  { id: "comet-ef4cbfad", name: "Comet, exploited", note: "Balancer v1 math, commit ef4cbfad" },
  { id: "comet-d2fa3a4b", name: "Comet, fixed", note: "The patched build, commit d2fa3a4b" },
  { id: "soroswap-pair-2adfed2", name: "Soroswap pair", note: "Uniswap v2 pair, commit 2adfed2" },
  { id: "curve-pool2-5e9a846", name: "Curve, two coins", note: "StableSwap-NG, commit 5e9a846" },
  { id: "naive-pool", name: "Our naive pool", note: "Written with the bugs left in" },
];
const CLASSES = ["fee_on_transfer", "rebase_up", "rebase_down", "balance_liar", "freezable", "seizable", "decimals_0", "decimals_18", "transfer_returns_quietly", "sac_revoke", "sac_clawback"];
/** The sequences that need no issuer. The last group is whichever one uses the token's issuer. */
const SHARED = ["swap_round_trip", "same_token_swap", "zero_and_negative", "deposit_withdraw", "donation", "overdraft_swap", "exact_output_swap"];
const VERDICTS = ["PASS", "FAIL", "KNOWN-DESIGN"];
/** A check the pool has no function for, which the grid leaves empty. */
const ABSENT = VERDICTS.length;

const position = (list: string[], value: string) => {
  const at = list.indexOf(value);
  if (at < 0) throw new Error(`unknown value ${value} in a report`);
  return at;
};

/** Every check of every pool, placed on one shared token by sequence grid. */
export function reports(): Reports {
  const parsed = POOLS.map((pool) => {
    const report: Report = JSON.parse(repoFile(`docs/reports/${pool.id}.json`));
    const cells = report.rows
      .map((row) => {
        const group = SHARED.includes(row.sequence) ? SHARED.indexOf(row.sequence) : SHARED.length;
        return { row, at: [position(CLASSES, row.class), group * 4 + Number(row.invariant.slice(1)) - 1] as const };
      })
      .sort((a, b) => a.at[0] - b.at[0] || a.at[1] - b.at[1]);
    return { pool, cells, summary: report.summary };
  });
  const slots = parsed[0].cells.map(({ row, at }): Reports["slots"][number] => [at[0], at[1], row.sequence]);
  const pools = parsed.map(({ pool, cells, summary }) => {
    const odd: Reports["pools"][number]["odd"] = {};
    let placed = 0;
    slots.forEach(([token, column, sequence], i) => {
      const cell = cells[placed];
      if (cell?.at[0] === token && cell.at[1] === column && cell.row.sequence === sequence) {
        placed++;
        const verdict = position(VERDICTS, cell.row.result);
        if (verdict > 0) odd[i] = [verdict, cell.row.detail];
      } else if (sequence === "exact_output_swap") {
        odd[i] = [ABSENT, "This pool has no exact-output swap to call."];
      }
    });
    if (placed !== cells.length) throw new Error(`${pool.id} has checks that ${POOLS[0].id} does not`);
    const { row } = cells[0];
    return { ...pool, summary, odd, repro: row.repro.replace(row.sequence, "{s}").replace(row.class, "{t}") };
  });
  return { slots, pools };
}
