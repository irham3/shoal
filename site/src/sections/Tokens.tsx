import { useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { Crossing } from "@/components/Crossing";
import { CoinPaints, TokenCoin } from "@/components/TokenCoin";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { TOKENS } from "../words";

type Reading = [label: string, value: string];
type Lie = { say: string; claim: Reading; truth: Reading };
const books = (value = "100"): Reading => ["the pool thinks", value];
const has = (value: string): Reading => ["it really has", value];
const stuck: Reading = ["it can pay out", "0"];

const LIES: Record<string, Lie> = {
  fee_on_transfer: { say: "You send 100, one is burned on the way.", claim: books(), truth: has("99") },
  rebase_up: { say: "Ten appear with no transfer.", claim: books(), truth: has("110") },
  rebase_down: { say: "Ten vanish with no transfer.", claim: books(), truth: has("90") },
  balance_liar: { say: "It counts one that nobody can move.", claim: ["the token says", "101"], truth: ["it can move", "100"] },
  freezable: { say: "All there, and none of it can leave.", claim: books(), truth: stuck },
  seizable: { say: "The issuer takes 40 from the pool.", claim: books(), truth: has("60") },
  decimals_0: { say: "One whole token is the smallest payment.", claim: ["decimals on a Stellar asset", "7"], truth: ["decimals on this token", "0"] },
  decimals_18: { say: "Every token splits into finer dust.", claim: ["decimals on a Stellar asset", "7"], truth: ["decimals on this token", "18"] },
  transfer_returns_quietly: { say: "It reports success. Nothing arrived.", claim: books(), truth: has("0") },
  sac_revoke: { say: "The issuer revokes the pool's right to move it.", claim: books(), truth: stuck },
  sac_clawback: { say: "A real Stellar asset, clawed back.", claim: books(), truth: has("60") },
};

export function Tokens() {
  const [token, setToken] = useState<string>(TOKENS[0].id);
  const [run, setRun] = useState(0);
  return (
    <section className="tokens" id="tokens" aria-labelledby="tokens-h">
      <CoinPaints />
      <h2 data-calm id="tokens-h">Eleven ways a token can lie to a pool</h2>
      <Tabs value={token} onValueChange={setToken} className="token-tabs">
        <TabsList data-calm className="token-list" aria-label="Token behaviors">
          {TOKENS.map((t) => (
            <TabsTrigger key={t.id} value={t.id} className="token-name" onMouseDown={() => token === t.id && setRun((n) => n + 1)}>
              <TokenCoin id={t.id} />
              <span>{t.name}</span>
            </TabsTrigger>
          ))}
        </TabsList>
        {TOKENS.map((t) => {
          const { say, claim, truth } = LIES[t.id];
          return (
            <TabsContent key={t.id} value={t.id} className="token-panel">
              <Crossing id={t.id} run={run} />
              <AnimatePresence>
                <motion.div className="token-words" data-calm initial={{ opacity: 0, y: 14 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.3, ease: [0.16, 1, 0.3, 1] }}>
                  <h3>{say}</h3>
                  <dl>
                    <div><dt>{claim[0]}</dt><dd>{claim[1]}</dd></div>
                    <div data-truth><dt>{truth[0]}</dt><dd>{truth[1]}</dd></div>
                  </dl>
                </motion.div>
              </AnimatePresence>
            </TabsContent>
          );
        })}
      </Tabs>
      <p className="fine" data-calm>Pictured with 100 tokens. The 1% fee and the 1% lie are real settings, the other sizes are for the picture.</p>
    </section>
  );
}
