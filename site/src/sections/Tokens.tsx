import { useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Fish } from "@/components/Fish";
import { TOKENS } from "../words";

type Shell = "held" | "gone" | "extra" | "locked";
type Trick = { books: string; pool: string; shells: (i: number) => Shell; say: string; coarse?: boolean };
const plain = (): Shell => "held";
const TRICKS: Record<string, Trick> = {
  fee_on_transfer: { books: "100", pool: "99", shells: (i) => (i === 99 ? "gone" : "held"), say: "You send 100, one is burned on the way." },
  rebase_up: { books: "100", pool: "110", shells: plain, say: "Ten appear while the pool is not looking." },
  rebase_down: { books: "100", pool: "90", shells: (i) => (i >= 90 ? "gone" : "held"), say: "Ten vanish with no transfer to notice." },
  balance_liar: { books: "101", pool: "100", shells: plain, say: "balance() counts one that cannot be moved." },
  freezable: { books: "100", pool: "100", shells: () => "locked", say: "All there, and none of it can leave." },
  seizable: { books: "100", pool: "60", shells: (i) => (i >= 60 ? "gone" : "held"), say: "The issuer takes 40 straight from the pool." },
  decimals_0: { books: "100", pool: "100", shells: plain, say: "The smallest step is one whole token." },
  decimals_18: { books: "100", pool: "100", shells: plain, say: "Each one splits into 10 to the 18th parts." },
  transfer_returns_quietly: { books: "100", pool: "0", shells: () => "gone", say: "The transfer reports success. Nothing arrived." },
  sac_revoke: { books: "100", pool: "100", shells: () => "locked", say: "The issuer revokes the pool's right to hold it." },
  sac_clawback: { books: "100", pool: "60", shells: (i) => (i >= 60 ? "gone" : "held"), say: "Clawed back, exactly as the asset allows." },
};

function Tray({ id }: { id: string }) {
  const trick = TRICKS[id];
  const extra = Math.max(0, Number(trick.pool) - 100, id === "balance_liar" ? 1 : 0);
  return (
    <div className="tray">
      <div className="shells" aria-hidden="true">
        {Array.from({ length: 100 + extra }, (_, i) => {
          const kind: Shell = i >= 100 ? "extra" : trick.shells(i);
          return (
            <motion.i
              key={i}
              data-kind={kind}
              data-ghost={id === "balance_liar" && i === 100}
              initial={{ scale: 0, y: -26 }}
              animate={{ scale: 1, y: 0 }}
              transition={{ type: "spring", stiffness: 380, damping: 24, delay: (i % 10) * 0.018 + Math.floor(i / 10) * 0.022 + (kind === "held" ? 0 : 0.25) }}
            />
          );
        })}
      </div>
      <dl>
        <div><dt>the pool thinks</dt><dd>{trick.books}</dd></div>
        <div data-off={trick.books !== trick.pool}><dt>{id === "balance_liar" ? "it can move" : "it really has"}</dt><dd>{trick.pool}</dd></div>
      </dl>
    </div>
  );
}

export function Tokens() {
  const [token, setToken] = useState<string>(TOKENS[0].id);
  return (
    <section className="tokens" id="tokens" aria-labelledby="tokens-h">
      <h2 data-calm id="tokens-h">Eleven ways a token can lie to a pool</h2>
      <Tabs value={token} onValueChange={setToken} orientation="vertical" className="token-tabs">
        <TabsList data-calm className="token-list" aria-label="Token behaviors">
          {TOKENS.map((t) => (
            <TabsTrigger key={t.id} value={t.id} className="token-name">
              {token === t.id && <Fish group="token" />}
              <span>{t.name}</span>
            </TabsTrigger>
          ))}
        </TabsList>
        {TOKENS.map((t) => (
          <TabsContent key={t.id} value={t.id} className="token-panel">
            <AnimatePresence mode="wait">
              <motion.div key={t.id} className="token-words" data-calm initial={{ opacity: 0, y: 14 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.3, ease: [0.16, 1, 0.3, 1] }}>
                <h3>{TRICKS[t.id].say}</h3>
                <p>{t.text}</p>
                <code>--class {t.id}</code>
              </motion.div>
            </AnimatePresence>
            <Tray id={t.id} />
          </TabsContent>
        ))}
      </Tabs>
      <p className="fine" data-calm>Pictured with 100 tokens. The 1% fee and the 1% lie are the real settings; the rebase, seizure and clawback sizes are only for the picture.</p>
    </section>
  );
}
