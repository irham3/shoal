import { useRef, useState } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";
import { ArrowUpRightIcon } from "@phosphor-icons/react";

const LOW = 9930;
const HIGH = 10070;
const TX = "9847b9df78bcca4881975624e0dcab28fd1dfbc7833ff512a136496354972ffb";
const OVERSIZED_TX = "05f4bbc44d72edb849488d9cf330bb7a41f70df25e2f873146ad155e7d539e0c";
const money = (v: number) => v.toLocaleString("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const height = (v: number) => (1 - (v - LOW) / (HIGH - LOW)) * 100;
const COMET_INCIDENT = "https://smartcontractshacking.com/hacks/cometdex-hack-2026";
const STEPS = [
  { figure: "10,000", text: "Pool and books agree." },
  { figure: "+50", text: "Someone swaps a token for itself. 50 arrive." },
  { figure: "\u221249.60", text: "The payout leaves, and the books forget the 50." },
];

export function Gauge() {
  const scope = useRef<HTMLElement>(null);
  const [step, setStep] = useState(0);
  useGSAP(
    () => {
      const find = gsap.utils.selector(scope);
      const state = { held: 10000, books: 10000 };
      const [surface, line, tag, gap, held, books, missing] = [".water", ".held-line", ".books-tag", ".gap", "[data-held]", "[data-books]", "[data-gap]"].map((s) => find(s)[0] as HTMLElement | SVGElement);
      const staff = find(".staff")[0] as HTMLElement;
      const draw = () => {
        const tall = staff.clientHeight;
        const h = (height(state.held) / 100) * tall;
        const b = (height(state.books) / 100) * tall;
        surface.style.transform = `translateY(${h}px)`;
        line.style.transform = `translateY(${h}px)`;
        tag.style.transform = `translateY(${b}px)`;
        gap.style.transform = `translateY(${h}px) scaleY(${Math.max(0, b - h) / 100})`;
        held.textContent = money(state.held);
        books.textContent = money(state.books);
        missing.textContent = money(state.held - state.books);
      };
      const timeline = gsap.timeline({
        defaults: { ease: "power1.inOut", onUpdate: draw },
        scrollTrigger: { trigger: scope.current, start: "top top", end: "bottom bottom", scrub: 0.5, onRefresh: draw, onUpdate: ({ progress }) => setStep(progress < 0.14 ? 0 : progress < 0.5 ? 1 : 2) },
      });
      timeline.to({}, { duration: 0.14 }).to(state, { held: 10050, books: 10050, duration: 0.3 }).to(state, { held: 10000.4, books: 9950.4, duration: 0.34 }, 0.5).to({}, { duration: 0.16 });
      draw();
    },
    { scope },
  );
  return (
    <section className="gauge" id="gap" ref={scope} aria-labelledby="gauge-h">
      <div className="gauge-pin">
        <div className="gauge-copy" data-calm>
          <h2 id="gauge-h">This bug drained 717,518.92 USDC</h2>
          <ol>
            {STEPS.map((s, i) => <li key={s.figure} data-on={step === i}><b>{s.figure}</b><p>{s.text}</p></li>)}
          </ol>
          <p className="gauge-next">
            In December, six Aquarius pools lost about $119,600 to a different bug: an oversized maximum turned into a negative amount. shoal finds it in Aquarius's own code from before the fix. On our own test pool, <a href={`https://stellar.expert/explorer/testnet/tx/${OVERSIZED_TX}`}>the same trick buys 50 tokens for nothing</a>.
          </p>
          <p className="gauge-links">
            <a href={COMET_INCIDENT}>The Comet exploit <ArrowUpRightIcon weight="bold" aria-hidden="true" /></a>
            <a href={`https://stellar.expert/explorer/testnet/tx/${TX}`}>Our replay on testnet, pictured here <ArrowUpRightIcon weight="bold" aria-hidden="true" /></a>
          </p>
        </div>
        <div className="staff-wrap" data-calm>
          <div className="staff" role="img" aria-label="Tide staff. After the swap the pool holds 10,000.40 tokens and its books say 9,950.40, a gap of 50.">
            <div className="tide" aria-hidden="true"><svg className="water" viewBox="0 0 1200 700" preserveAspectRatio="none"><path d="M0 14C100 2 200 2 300 14S500 26 600 14 800 2 900 14 1100 26 1200 14V700H0Z" /></svg></div>
            <div className="staff-scale">
              {Array.from({ length: 14 }, (_, i) => <span key={i} data-mark={i % 2 === 0 ? (HIGH - i * 10).toLocaleString("en-US") : undefined} />)}
            </div>
            <div className="gap"><i /></div>
            <div className="held-line"><p><b data-held>10,000.00</b> held by the pool</p></div>
            <div className="books-tag"><p><b data-books>10,000.00</b> on the books</p></div>
          </div>
          <p className="gap-sum" data-open={step === 2}><b data-gap>0.00</b> tokens nobody has recorded</p>
        </div>
      </div>
    </section>
  );
}
