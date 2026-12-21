import { useRef, useState } from "react";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import { useGSAP } from "@gsap/react";
import { motion, useMotionValueEvent, useScroll } from "motion/react";
import { GithubLogoIcon, PauseIcon, PlayIcon } from "@phosphor-icons/react";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { DOCS, REPO } from "../words";

export function Mark() {
  return (
    <svg viewBox="30 30 196 196" aria-hidden="true" fill="currentColor">
      <path d="M65.68 66 163.01 39.92A27 27 0 1 1 163.01 92.08Z" />
      <path className="contrary" d="M190.32 128 92.99 101.92A27 27 0 1 0 92.99 154.08Z" />
      <path d="M65.68 190 163.01 163.92A27 27 0 1 1 163.01 216.08Z" />
    </svg>
  );
}

export function Nav({ still, onStill }: { still: boolean; onStill: (still: boolean) => void }) {
  const [shallow, setShallow] = useState(true);
  const [ashore, setAshore] = useState(false);
  const header = useRef<HTMLElement>(null);
  const [away, setAway] = useState(false);
  const { scrollY } = useScroll();
  useMotionValueEvent(scrollY, "change", (y) => {
    const before = scrollY.getPrevious() ?? 0;
    if (Math.abs(y - before) > 2) setAway(y > before && y > 160);
  });
  useGSAP(() => {
    ScrollTrigger.create({ trigger: "#checks", start: "top 55%", endTrigger: "html", end: "bottom top", onToggle: (self) => setShallow(!self.isActive) });
    ScrollTrigger.create({ trigger: "[data-shore]", start: "top 90px", endTrigger: "html", end: "bottom top", onToggle: (self) => setAshore(self.isActive) });
  });
  return (
    <motion.header ref={header} className="nav" data-ink={ashore || shallow} onFocus={() => setAway(false)} animate={{ y: away ? "-100%" : "0%" }} transition={{ duration: 0.35, ease: [0.16, 1, 0.3, 1] }}>
      <a className="brand" href="#top" aria-label="shoal, top of page"><Mark /><span>shoal</span></a>
      <nav aria-label="Sections">
        <a href="#checks">Checks</a>
        <a href="#tokens">Tokens</a>
        <a href="#gap">The bug</a>
        <a href="#start">Your pool</a>
        <a href={DOCS}>Docs</a>
      </nav>
      <Tooltip>
        <TooltipTrigger asChild>
          <button type="button" className="icon-button" onClick={() => onStill(!still)} aria-label={still ? "Let the water move" : "Hold the water still"}>
            {still ? <PlayIcon weight="fill" /> : <PauseIcon weight="fill" />}
          </button>
        </TooltipTrigger>
        <TooltipContent sideOffset={8}>{still ? "Let the water move" : "Hold the water still"}</TooltipContent>
      </Tooltip>
      <a className="github" href={REPO}><GithubLogoIcon weight="fill" aria-hidden="true" /><span>GitHub</span></a>
    </motion.header>
  );
}
