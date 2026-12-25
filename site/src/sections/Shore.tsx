import { useState } from "react";
import { motion } from "motion/react";
import { GithubLogoIcon } from "@phosphor-icons/react";
import { CopyButton } from "@/components/motion/copy-button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Fish } from "@/components/Fish";
import { DOCS, REPO } from "../words";
import { Mark } from "./Nav";
import stellarLogo from "../stellar-logo.png";

const WAYS = [
  {
    id: "yours", name: "A pool you built",
    code: "shoal matrix --adapter balancer-v1 \\\n  --target path/to/your_pool.wasm",
    note: "Works on any compiled pool with a Balancer v1, Uniswap v2 or Curve StableSwap interface.",
  },
  {
    id: "live", name: "A pool you deployed",
    code: "shoal fetch <your contract id>\nshoal matrix --adapter univ2-pair \\\n  --target targets/fetched/<your contract id>.wasm",
    note: "Fetch only reads. It checks the wasm against its on-chain hash and never signs anything.",
  },
  {
    id: "ci", name: "Every pull request",
    code: "- uses: irham3/shoal@main   # pin a commit SHA in real use\n  with:\n    adapter: balancer-v1\n    target: target/wasm32v1-none/release/my_pool.wasm",
    note: "The job fails when a check fails, and the report lands in the job summary.",
  },
];

export function Shore() {
  const [way, setWay] = useState("yours");
  return (
    <div className="shore" data-shore>
      <section className="start" data-calm id="start" aria-labelledby="start-h">
        <div>
          <h2 id="start-h">Now test your pool</h2>
          <p className="market">1,049 pool contracts have been seen on Stellar mainnet. 486 of them have changed code at least once. <a href={`${REPO}/blob/main/docs/market.md`}>How we counted</a></p>
        </div>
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
                <pre tabIndex={0}><code>{w.code}</code></pre>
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
        <div className="foot-stellar">
          <p>Built on <img src={stellarLogo} alt="Stellar" width="360" height="90" loading="lazy" /></p>
          <p>This is independent software, not affiliated with, sponsored or endorsed by the Stellar Development Foundation. Stellar is a trademark of the Stellar Development Foundation.</p>
        </div>
      </footer>
    </div>
  );
}
