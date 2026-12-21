import { useState } from "react";
import { motion } from "motion/react";
import { GithubLogoIcon } from "@phosphor-icons/react";
import { CopyButton } from "@/components/motion/copy-button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Fish } from "@/components/Fish";
import { DOCS, REPO } from "../words";
import { Mark } from "./Nav";

const WAYS = [
  {
    id: "demo", name: "Catch the Comet bug",
    code: "git clone https://github.com/irham3/shoal && cd shoal\ncargo run -p shoal-cli -- matrix \\\n  --target targets/comet-ef4cbfad.wasm --adapter balancer-v1",
    out: ["FAIL  same_token_swap I1, 9 token classes", "288 checks: 269 PASS, 9 FAIL rows in 1 root cause"],
    note: "You need Rust through rustup, and git. The first build takes a few minutes, then a run takes seconds.",
  },
  {
    id: "yours", name: "Test your pool",
    code: "cargo run -p shoal-cli -- matrix \\\n  --target path/to/your_pool.wasm --adapter balancer-v1",
    out: [],
    note: "Point it at the wasm you ship, built with any soroban-sdk version. Adapters exist for Balancer v1, Uniswap v2 and Curve StableSwap math.",
  },
  {
    id: "ci", name: "Guard every pull request",
    code: "- uses: irham3/shoal@main   # pin a commit SHA in real use\n  with:\n    adapter: balancer-v1\n    target: target/wasm32v1-none/release/my_pool.wasm",
    out: [],
    note: "The action fails the job on any FAIL and writes the report into the job summary.",
  },
];

export function Shore() {
  const [way, setWay] = useState("demo");
  return (
    <div className="shore" data-shore>
      <section className="start" data-calm id="start" aria-labelledby="start-h">
        <h2 id="start-h">Find it here, not on mainnet</h2>
        <Tabs value={way} onValueChange={setWay} className="ways">
          <TabsList className="ways-list" aria-label="Ways to run shoal">
            {WAYS.map((w) => (
              <TabsTrigger key={w.id} value={w.id} className="way">
                {way === w.id && <Fish group="way" />}
                <span>{w.name}</span>
              </TabsTrigger>
            ))}
          </TabsList>
          {WAYS.map((w) => (
            <TabsContent key={w.id} value={w.id}>
              <motion.div className="slate" initial={{ opacity: 0, x: 24 }} animate={{ opacity: 1, x: 0 }} transition={{ duration: 0.35, ease: [0.16, 1, 0.3, 1] }}>
                <pre tabIndex={0}><code>{w.code}</code>{w.out.length > 0 && <samp>{w.out.map((line) => <span key={line} data-bad={line.startsWith("FAIL")}>{line}</span>)}</samp>}</pre>
                <CopyButton value={w.code} showLabel className="copy" />
              </motion.div>
              <p className="ways-note">{w.note}</p>
            </TabsContent>
          ))}
        </Tabs>
      </section>
      <footer>
        <Mark />
        <p>Apache-2.0. Run shoal on pools you own or are authorized to test, and report what you find to the pool's team in private.</p>
        <p className="foot-links"><a href={REPO}><GithubLogoIcon weight="fill" aria-hidden="true" /> irham3/shoal</a><a href={`${REPO}/releases`}>Prebuilt binaries</a><a href={DOCS}>Docs</a></p>
      </footer>
    </div>
  );
}
