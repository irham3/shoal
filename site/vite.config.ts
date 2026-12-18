import { readFileSync } from "node:fs";
import { defineConfig, type Plugin } from "vite";

type Group = {
  result: string;
  sequences: string[];
  invariant: string;
  causes: string[];
  classes: string[];
  rows: number;
  detail: string;
  repro: string;
};
type Report = {
  summary: { checks: number; pass: number; fail: number; known_design: number; note: number; fail_root_causes: number };
  groups: Group[];
};

const REPO = "https://github.com/irham3/shoal";
const TARGETS = [
  { file: "comet-ef4cbfad", name: "Comet <code>ef4cbfad</code>", note: "exploited on 2026-08-25" },
  { file: "comet-d2fa3a4b", name: "Comet <code>d2fa3a4b</code>", note: "the fix" },
  { file: "soroswap-pair-2adfed2", name: "Soroswap pair <code>2adfed2</code>", note: "Uniswap V2 style" },
  { file: "curve-pool2-5e9a846", name: "Curve StableSwap <code>5e9a846</code>", note: "published test build, 2 coins" },
  { file: "naive-pool", name: "naive pool", note: "ours, broken on purpose" },
];

const esc = (s: string) =>
  s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const load = (file: string): Report =>
  JSON.parse(readFileSync(new URL(`../docs/reports/${file}.json`, import.meta.url), "utf8"));
const count = (r: Report, result: string) => r.groups.filter((g) => g.result === result).length;

function resultsTable(): string {
  const rows = TARGETS.map(({ file, name, note }) => {
    const r = load(file);
    const fails = count(r, "FAIL");
    const fail = fails
      ? `<td class="num fail">${fails} <span class="muted">(${r.summary.fail} rows)</span></td>`
      : `<td class="num">0</td>`;
    return `<tr class="${fails ? "is-fail" : ""}">
      <th scope="row"><span class="token" aria-hidden="true"></span>${name}<span class="note">${esc(note)}</span></th>
      ${fail}
      <td class="num">${count(r, "KNOWN-DESIGN")} <span class="muted">(${r.summary.known_design} rows)</span></td>
      <td class="num">${r.summary.pass}</td>
      <td><a href="${REPO}/blob/main/docs/reports/${file}.md">report</a></td>
    </tr>`;
  }).join("");
  return `<table class="results">
    <thead><tr><th scope="col">Target</th><th scope="col" class="num">FAIL root causes</th><th scope="col" class="num">KNOWN-DESIGN root causes</th><th scope="col" class="num">PASS</th><th scope="col"><span class="sr">Report</span></th></tr></thead>
    <tbody>${rows}</tbody></table>`;
}

function heroReport(): string {
  const r = load("comet-ef4cbfad");
  const g = r.groups.find((x) => x.result === "FAIL");
  if (!g) throw new Error("expected a FAIL group in comet-ef4cbfad.json");
  const s = r.summary;
  const kd = count(r, "KNOWN-DESIGN");
  return `<pre class="term" aria-label="shoal output for Comet ef4cbfad"><code><span class="prompt">$</span> shoal matrix --target comet-ef4cbfad.wasm --adapter balancer-v1
<span class="fail">FAIL</span>  ${esc(g.sequences[0])} ${esc(g.invariant)} (${esc(g.causes[0])}), ${g.classes.length} token classes
      ${esc(g.detail)}
      <span class="muted">repro: ${esc(g.repro.replace("cargo run -p shoal-cli --", "shoal"))}</span>
<span class="muted">...</span>
${s.checks} checks: ${s.pass} PASS, <span class="fail">${s.fail} FAIL rows in ${s.fail_root_causes} root cause</span>, ${s.known_design} KNOWN-DESIGN rows in ${kd} root causes
<span class="prompt">$</span> echo $?
1</code></pre>`;
}

function reports(): Plugin {
  return {
    name: "shoal-reports",
    transformIndexHtml(html) {
      return html.replace("<!--results-->", resultsTable()).replace("<!--hero-report-->", heroReport());
    },
  };
}

export default defineConfig({
  base: "/shoal/",
  plugins: [reports()],
  server: { fs: { allow: [".."] } },
  build: { target: "es2022", sourcemap: false },
});
