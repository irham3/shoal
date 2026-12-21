import type { ReactNode } from "react";

const whole = <circle cx="24" cy="24" r="17" fill="url(#pearl)" />;
const rim = { fill: "none", stroke: "currentColor", strokeWidth: 2.5, strokeLinecap: "round" } as const;

/** Every token drawn as the thing it does. */
const FACES: Record<string, ReactNode> = {
  fee_on_transfer: <><path d="M24 7a17 17 0 1 0 17 17 9 9 0 0 1-9-7 9 9 0 0 1-8-10Z" fill="url(#pearl)" /><circle cx="38" cy="10" r="4" fill="url(#gold)" /></>,
  rebase_up: <><circle cx="24" cy="24" r="21" fill="url(#gold)" /><circle cx="24" cy="24" r="13" fill="url(#pearl)" /></>,
  rebase_down: <><circle cx="24" cy="24" r="19" {...rim} strokeDasharray="4 6" /><circle cx="24" cy="24" r="10" fill="url(#pearl)" /></>,
  balance_liar: <><circle cx="19" cy="26" r="15" fill="url(#pearl)" /><circle cx="31" cy="20" r="14" {...rim} stroke="#ff7a5e" strokeDasharray="4 5" /></>,
  freezable: <><circle cx="24" cy="24" r="17" fill="url(#ice)" /><path d="M24 12v24M13.6 18l20.8 12M13.6 30l20.8-12" stroke="#f6faf5" strokeWidth="2.5" strokeLinecap="round" /></>,
  seizable: <><path d="M7 26a17 17 0 0 0 34 0Z" fill="url(#pearl)" /><path d="M7 18a17 17 0 0 1 34 0Z" fill="url(#gold)" transform="rotate(-14 24 18)" /></>,
  decimals_0: <><circle cx="24" cy="24" r="20" fill="url(#pearl)" /><path d="M20 19l5-4v18" fill="none" stroke="#06303b" strokeWidth="4" strokeLinejoin="round" strokeLinecap="round" /></>,
  decimals_18: <>{Array.from({ length: 37 }, (_, i) => { const r = Math.sqrt(i) * 3.2, a = i * 2.4; return <circle key={i} cx={(24 + r * Math.cos(a)).toFixed(2)} cy={(24 + r * Math.sin(a)).toFixed(2)} r="1.9" fill="#d9f0ea" />; })}</>,
  transfer_returns_quietly: <circle cx="24" cy="24" r="17" {...rim} strokeDasharray="5 6" />,
  sac_revoke: <>{whole}<path d="M12 12l24 24M36 12L12 36M24 7v34M7 24h34" stroke="#06303b" strokeWidth="2.5" /></>,
  sac_clawback: <>{whole}<path d="M15 10c3 9 3 17-1 27M24 8c3 10 3 20-1 31M33 11c2 9 1 17-3 25" fill="none" stroke="#b3311b" strokeWidth="3.5" strokeLinecap="round" /></>,
};

export function TokenCoin({ id }: { id: string }) {
  return <svg className="coin" viewBox="0 0 48 48" aria-hidden="true">{FACES[id]}</svg>;
}

/** Paints shared by the coins and the crossing. */
export function CoinPaints() {
  const paint = (id: string, stops: [string, string][]) => (
    <radialGradient id={id} cx=".34" cy=".28" r=".8">{stops.map(([offset, color]) => <stop key={offset} offset={offset} stopColor={color} />)}</radialGradient>
  );
  return (
    <svg width="0" height="0" style={{ position: "absolute" }} aria-hidden="true">
      <defs>
        {paint("pearl", [["0", "#fff"], [".28", "#f2f8f3"], [".7", "#a9d3cd"], ["1", "#5d9c9c"]])}
        {paint("gold", [["0", "#fff6d8"], [".3", "#ffe08a"], [".7", "#f2b01f"], ["1", "#ad7404"]])}
        {paint("ice", [["0", "#eaf6ff"], [".35", "#a8cfe6"], ["1", "#3f7896"]])}
      </defs>
    </svg>
  );
}
