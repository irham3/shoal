import { type ReactNode, useEffect, useRef, useState } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";

const COUNT = 100;
const GAP = 19;
const WIDE = { box: "0 0 744 346", shore: [48, 76], pool: [510, 76], arc: -150 };
const NARROW = { box: "0 0 600 346", shore: [46, 76], pool: [384, 76], arc: -110 };
type Layout = typeof WIDE;

const slot = ([x, y]: number[], i: number) => ({ x: x + (i % 10) * GAP, y: y + Math.floor(i / 10) * GAP });
const middle = ([x, y]: number[]) => ({ x: x + 4.5 * GAP, y: y + 4.5 * GAP });

const PAYS = ["fee_on_transfer", "transfer_returns_quietly"];
const TAKES = ["seizable", "sac_clawback"];
const DECIMALS = ["decimals_0", "decimals_18"];
/** What flies between the shores in place of coins. */
const ORDERS: Record<string, string> = { rebase_up: "+10", rebase_down: "\u221210", balance_liar: "101", freezable: "freeze", sac_revoke: "revoke", transfer_returns_quietly: "success" };
const leftShore = (id: string) => (DECIMALS.includes(id) ? "A Stellar asset" : id === "balance_liar" || PAYS.includes(id) ? "You" : "The issuer");
const rightShore = (id: string) => (DECIMALS.includes(id) ? "This token" : "The pool");

/** One short scene per token, on the same hundred coins. */
function play(id: string, find: gsap.utils.SelectorFunc, layout: Layout) {
  const coins = find(".c") as Element[];
  const tl = gsap.timeline({ defaults: { ease: "power2.inOut" } });
  const place = (spot: number[]) => gsap.set(coins, { ...pose(spot), scale: 1, autoAlpha: 1, fill: "url(#pearl)" });
  const pose = (spot: number[]) => ({ x: (i: number) => slot(spot, i).x, y: (i: number) => slot(spot, i).y });
  const cross = (some: Element[], to: number[], at: number, spread: number) => {
    const index = (el: Element) => coins.indexOf(el);
    tl.to(some, { x: (_i, el) => slot(to, index(el)).x, duration: 1.1, stagger: { amount: spread } }, at);
    tl.to(some, { keyframes: { y: (_i: number, el: Element) => [null, (slot(layout.shore, index(el)).y + slot(layout.pool, index(el)).y) / 2 + layout.arc, slot(to, index(el)).y] }, duration: 1.1, stagger: { amount: spread } } as gsap.TweenVars, at);
  };
  const heart = middle(layout.pool);
  gsap.set(find(".extra, .big, .dust, .net, .message, .ghost"), { autoAlpha: 0 });
  place(PAYS.includes(id) ? layout.shore : layout.pool);
  const send = (from: number[], to: number[]) => tl.fromTo(find(".message"), { autoAlpha: 1, ...middle(from) }, { ...middle(to), duration: 1.1 }, 0.3);
  // The order reaches the pool, then its flag returns to the shore it came from.
  const order = () =>
    send(layout.shore, layout.pool)
      .to(find(".message"), { autoAlpha: 0, duration: 0.25 }, 1.4)
      .set(find(".message"), middle(layout.shore), 1.7)
      .to(find(".message"), { autoAlpha: 1, duration: 0.3 }, 1.75);

  switch (id) {
    case "fee_on_transfer": {
      const lost = coins[99];
      cross(coins.slice(0, 99), layout.pool, 0.2, 0.9);
      const half = { x: (slot(layout.shore, 99).x + slot(layout.pool, 99).x) / 2, y: (slot(layout.shore, 99).y + slot(layout.pool, 99).y) / 2 };
      tl.set(lost, { fill: "url(#gold)" }, 0.9)
        .to(lost, { ...half, y: half.y - 60, scale: 2.4, duration: 0.7, ease: "power2.out" }, 0.9)
        .to(lost, { y: half.y + 20, scale: 0, duration: 0.8, ease: "power2.in" }, 1.75);
      break;
    }
    case "rebase_up":
      order().fromTo(find(".extra"), { autoAlpha: 1, scale: 0 }, { scale: 1, duration: 0.6, ease: "back.out(2.5)", stagger: 0.06 }, 1.4);
      break;
    case "rebase_down":
      order().to(coins.slice(90), { scale: 0, duration: 0.5, ease: "back.in(2)", stagger: 0.06 }, 1.4);
      break;
    case "balance_liar":
      send(layout.pool, layout.shore)
        .fromTo(find(".ghost"), { autoAlpha: 0, scale: 3 }, { autoAlpha: 1, scale: 1, duration: 0.7, ease: "power3.out" }, 0.9)
        .to(find(".ghost"), { autoAlpha: 0.25, duration: 0.45, repeat: 3, yoyo: true });
      break;
    case "freezable":
      order()
        .to(coins, { fill: "url(#ice)", duration: 0.01, stagger: { amount: 0.7, grid: [10, 10], from: "center" } }, 1.4)
        .to(coins, { x: "-=14", duration: 0.09, repeat: 5, yoyo: true, ease: "none" }, 2.3);
      break;
    case "seizable":
      cross(coins.slice(60), layout.shore, 0.5, 0.5);
      tl.set(coins.slice(60), { fill: "url(#gold)" }, 0.5);
      break;
    case "sac_clawback":
      tl.set(coins.slice(60), { fill: "url(#gold)" }, 0.4);
      for (let row = 6; row < 10; row++) cross(coins.slice(row * 10, row * 10 + 10), layout.shore, 0.5 + (row - 6) * 0.45, 0);
      break;
    case "decimals_0":
      tl.to(coins, { x: heart.x, y: heart.y, duration: 0.6, stagger: { amount: 0.25 } }, 0.3)
        .set(coins, { autoAlpha: 0 })
        .fromTo(find(".big"), { autoAlpha: 1, scale: 0.2 }, { scale: 1, duration: 0.6, ease: "back.out(1.6)" }, 0.95);
      break;
    case "decimals_18":
      tl.to(coins, { scale: 0.2, autoAlpha: 0, duration: 0.7, stagger: { amount: 0.5, from: "random" } }, 0.4)
        .fromTo(find(".dust circle"), { autoAlpha: 0 }, { autoAlpha: 1, duration: 0.3, stagger: { amount: 0.6, from: "random" } }, 0.6)
        .set(find(".dust"), { autoAlpha: 1 }, 0.4);
      break;
    case "transfer_returns_quietly":
      send(layout.shore, layout.pool);
      break;
    case "sac_revoke":
      order()
        .set(find(".net"), { autoAlpha: 1 }, 1.4)
        .fromTo(find(".net path"), { strokeDashoffset: 420 }, { strokeDashoffset: 0, duration: 0.7, stagger: 0.05 }, 1.4)
        .to(coins, { x: "-=7", duration: 0.09, repeat: 5, yoyo: true, ease: "none" }, 2.4);
  }
  return tl;
}

const Spots = ({ at, fill, r }: { at: number[]; fill: string; r: number }) =>
  Array.from({ length: COUNT }, (_, i) => { const p = slot(at, i); return <circle key={i} cx={p.x} cy={p.y} r={r} fill={fill} />; });

function Shore({ at, name, children }: { at: number[]; name: string; children?: ReactNode }) {
  const [x, y] = [at[0] - 32, at[1] - 30];
  return (
    <g>
      <g filter="url(#washed-island)">
        <rect x={x - 16} y={y - 16} width="267" height="284" rx="88" fill="#5fcdcd" opacity=".5" />
        <rect x={x - 5} y={y - 5} width="245" height="262" rx="76" fill="#f6fbf4" />
        <rect x={x} y={y} width="235" height="252" rx="72" fill="#e9d7a9" />
      </g>
      {children}
      <text className="shore-name" x={middle(at).x} y={y - 28}>{name}</text>
    </g>
  );
}

/** A hundred coins between a shore and the pool, showing what one token does to them. */
export function Crossing({ id, run }: { id: string; run: number }) {
  const scope = useRef<SVGSVGElement>(null);
  const [narrow, setNarrow] = useState(false);
  useEffect(() => {
    const query = matchMedia("(max-width: 700px)");
    const follow = () => setNarrow(query.matches);
    follow();
    query.addEventListener("change", follow);
    return () => query.removeEventListener("change", follow);
  }, []);
  const layout = narrow ? NARROW : WIDE;

  useGSAP(
    (context) => {
      if (!context.selector) return;
      const scene = play(id, context.selector as gsap.utils.SelectorFunc, layout).pause();
      if (matchMedia("(prefers-reduced-motion: reduce)").matches) {
        scene.progress(1);
        return;
      }
      const seen = new IntersectionObserver(([entry]) => {
        if (!entry.isIntersecting) return;
        scene.play();
        seen.disconnect();
      }, { threshold: 0.35 });
      if (scope.current) seen.observe(scope.current);
      return () => seen.disconnect();
    },
    { scope, dependencies: [id, run, narrow], revertOnUpdate: true },
  );

  const heart = middle(layout.pool);
  return (
    <svg ref={scope} className="crossing" viewBox={layout.box} aria-hidden="true">
      <Shore at={layout.shore} name={leftShore(id)}>
        {PAYS.includes(id) || TAKES.includes(id) ? <Spots at={layout.shore} fill="#d3bd86" r={7.6} /> : null}
        {DECIMALS.includes(id) ? <Spots at={layout.shore} fill="url(#pearl)" r={8.4} /> : null}
      </Shore>
      <Shore at={layout.pool} name={rightShore(id)}>
        {DECIMALS.includes(id) ? null : <Spots at={layout.pool} fill="#d3bd86" r={7.6} />}
      </Shore>
      {Array.from({ length: COUNT }, (_, i) => { const p = slot(layout.pool, i); return <circle key={i} className="c" r="8.4" fill="url(#pearl)" transform={`translate(${p.x} ${p.y})`} />; })}
      {Array.from({ length: 10 }, (_, i) => <circle key={i} className="extra" r="8.4" fill="url(#gold)" transform={`translate(${slot(layout.pool, i).x} ${layout.pool[1] + 10 * GAP})`} visibility="hidden" />)}
      <circle className="ghost" r="8.4" fill="none" stroke="#b3311b" strokeWidth="3" strokeDasharray="4 4" transform={`translate(${layout.pool[0]} ${layout.pool[1] + 10 * GAP})`} visibility="hidden" />
      <g className="big" transform={`translate(${heart.x} ${heart.y})`} visibility="hidden">
        <circle r="90" fill="url(#pearl)" />
        <text className="big-one" y="32">1</text>
      </g>
      <g className="dust" visibility="hidden" fill="#2c7f88">
        {id === "decimals_18" && Array.from({ length: 700 }, (_, i) => <circle key={i} cx={(heart.x + Math.sqrt(i) * 3.7 * Math.cos(i * 2.4)).toFixed(1)} cy={(heart.y + Math.sqrt(i) * 3.7 * Math.sin(i * 2.4)).toFixed(1)} r="1.7" />)}
      </g>
      <g className="net" visibility="hidden" fill="none" stroke="#06303b" strokeWidth="3.5" strokeDasharray="420">
        {Array.from({ length: 6 }, (_, i) => { const d = i * 38 - 95; return <path key={i} d={`M${heart.x + d} ${heart.y - 100}q14 100 0 200M${heart.x - 100} ${heart.y + d}q100 14 200 0`} />; })}
      </g>
      <g className="message" visibility="hidden">
        <path d="M-66 -25H84L66 0 84 25H-66Z" fill="#ffc94d" />
        <text className="message-text" x="0" y="9">{ORDERS[id]}</text>
      </g>
    </svg>
  );
}
