import { type KeyboardEvent, type PointerEvent, useEffect, useRef, useState } from "react";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import { useGSAP } from "@gsap/react";
import { AnimatePresence, motion } from "motion/react";
import NumberFlow from "@number-flow/react";
import { CopyButton } from "@/components/motion/copy-button";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { Fish } from "@/components/Fish";
import data from "virtual:reports";
import type { Sea } from "../sea";
import { ABSENT, COLUMN_HEADS, describe, INVARIANTS, TOKENS } from "../words";

const STORIES = [
  { title: "Nine checks fail. It is one bug.", text: "This Comet build was exploited in August 2026. Every red fish sits in the same column." },
  { title: "The fix swims straight", text: `Same ${data.pools[1].summary.checks} checks on the patched build. Nothing fails.` },
];
const VERDICTS = ["Pass", "Fail", "Known design", "Not run"];
const slotAt = (row: number, col: number) => data.slots.findIndex((s) => s[0] === row && s[1] === col);
const FIRST = slotAt(1, 4);

function Detail({ pool, fish }: { pool: number; fish: number }) {
  const check = describe(pool, fish);
  return (
    <div className="detail" aria-live="polite">
      <AnimatePresence mode="popLayout" initial={false}>
        <motion.div key={`${pool}-${fish}`} className="detail-body" initial={{ opacity: 0, x: 14 }} animate={{ opacity: 1, x: 0 }} exit={{ opacity: 0, x: -14 }} transition={{ duration: 0.22, ease: [0.16, 1, 0.3, 1] }}>
          <strong data-verdict={check.verdict}>{VERDICTS[check.verdict]}</strong>
          <p className="detail-name">{check.token.name}, {check.sequence.toLowerCase()}</p>
          <p className="detail-rule">Rule: {INVARIANTS[check.invariant]}</p>
          <code>{check.detail || "Held at every step of the sequence."}</code>
        </motion.div>
      </AnimatePresence>
      {check.verdict !== ABSENT && <CopyButton value={check.command} showLabel labels={{ copy: "Copy replay command" }} className="replay" />}
    </div>
  );
}

export function Checks({ sea }: { sea: Sea | null }) {
  const scope = useRef<HTMLElement>(null);
  const [judged, setJudged] = useState(false);
  const [pool, setPool] = useState(0);
  const [fish, setFish] = useState(FIRST);

  // The verdicts show once the school has lined up, then stay.
  useGSAP(() => void ScrollTrigger.create({ trigger: scope.current, start: "top 45%", once: true, onEnter: () => setJudged(true) }), { scope });
  useEffect(() => sea?.setPool(pool, judged), [sea, pool, judged]);
  useEffect(() => sea?.select(judged ? fish : -1), [sea, fish, judged]);

  const point = (e: PointerEvent) => {
    const found = sea?.pick(e.clientX, e.clientY) ?? -1;
    if (found >= 0) setFish(found);
  };
  const steer = (e: KeyboardEvent) => {
    const step = { ArrowRight: [0, 1], ArrowLeft: [0, -1], ArrowDown: [1, 0], ArrowUp: [-1, 0] }[e.key];
    if (!step) return;
    e.preventDefault();
    const [row, col] = data.slots[fish];
    const next = slotAt(row + step[0], col + step[1]);
    if (next >= 0) setFish(next);
  };

  const { name, note, summary } = data.pools[pool];
  const story = STORIES[pool] ?? { title: name, text: `${note}. ${verdictLine(pool)}` };
  const [row, col] = data.slots[fish];

  return (
    <section className="checks" id="checks" ref={scope} aria-labelledby="checks-h">
      <div className="checks-pin">
        <div className="checks-copy">
          <AnimatePresence mode="wait" initial={false}>
            <motion.div key={story.title} initial={{ opacity: 0, y: 18 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -12 }} transition={{ duration: 0.28, ease: [0.16, 1, 0.3, 1] }}>
              <h2 id="checks-h">{story.title}</h2>
              <p>{story.text}</p>
            </motion.div>
          </AnimatePresence>
          <Tabs value={String(pool)} onValueChange={(v) => setPool(Number(v))} orientation="vertical" className="pools">
            <TabsList aria-label="Pool" className="pools-list">
              {data.pools.map((p, i) => (
                <TabsTrigger key={p.id} value={String(i)} className="pool">
                  {pool === i && <Fish group="pool" bad={p.summary.fail > 0} />}
                  <span className="pool-name">{p.name}</span>
                  <span className="pool-fails" data-bad={p.summary.fail > 0}>{p.summary.fail ? `${p.summary.fail} fail` : "clean"}</span>
                </TabsTrigger>
              ))}
            </TabsList>
          </Tabs>
          <dl className="tally">
            <div><dt>pass</dt><dd><NumberFlow value={summary.pass} /></dd></div>
            <div data-tone="fail"><dt>fail</dt><dd><NumberFlow value={summary.fail} /></dd></div>
            <div data-tone="known"><dt>known design</dt><dd><NumberFlow value={summary.known_design} /></dd></div>
          </dl>
        </div>
        <div className="tank">
          <div className="heads" aria-hidden="true">
            {COLUMN_HEADS.map((head, i) => (
              <span key={head} data-on={judged && Math.floor(col / 4) === i} style={{ left: `${((i + 0.1) / COLUMN_HEADS.length) * 100}%` }}>{head}</span>
            ))}
          </div>
          <div className="rows" aria-hidden="true">
            {TOKENS.map((t, i) => <span key={t.id} data-on={judged && row === i}>{t.name}</span>)}
          </div>
          <div className="grid" data-grid role="group" tabIndex={0} aria-label={`${summary.checks} checks, ${TOKENS.length} token behaviors by ${COLUMN_HEADS.length} groups of sequences. Use the arrow keys to read one.`} onPointerMove={point} onPointerDown={point} onKeyDown={steer} />
          <Detail pool={pool} fish={fish} />
        </div>
      </div>
    </section>
  );
}

function verdictLine(pool: number) {
  const { checks, fail, fail_root_causes: causes, known_design: known } = data.pools[pool].summary;
  if (fail) return `${fail} of ${checks} checks fail, from ${causes} root ${causes === 1 ? "cause" : "causes"}.`;
  return `Nothing fails. ${known} checks hit a documented design limit.`;
}

