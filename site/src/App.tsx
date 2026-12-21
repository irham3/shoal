import { useEffect, useRef, useState } from "react";
import gsap from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import { useGSAP } from "@gsap/react";
import { type LenisRef, ReactLenis, useLenis } from "lenis/react";
import { MotionConfig } from "motion/react";
import { TooltipProvider } from "@/components/ui/tooltip";
import { WetSandFilter } from "./components/WetSand";
import type { Sea } from "./sea";
import { Nav } from "./sections/Nav";
import { Hero } from "./sections/Hero";
import { Checks } from "./sections/Checks";
import { Losses } from "./sections/Losses";
import { Gauge } from "./sections/Gauge";
import { Tokens } from "./sections/Tokens";
import { Shore } from "./sections/Shore";

gsap.registerPlugin(ScrollTrigger, useGSAP);

/** Without WebGL the page keeps its text on a plain sea: the same stylesheet the no-JavaScript page uses. */
function calmFallback() {
  const link = document.createElement("link");
  link.rel = "stylesheet";
  link.href = "/still.css";
  document.head.append(link);
}

function ScrollSync() {
  useLenis(ScrollTrigger.update);
  return null;
}

export function App() {
  const canvas = useRef<HTMLCanvasElement>(null);
  const page = useRef<HTMLDivElement>(null);
  const lenis = useRef<LenisRef>(null);
  const [sea, setSea] = useState<Sea | null>(null);
  const [still, setStill] = useState(false);

  useEffect(() => {
    const drive = (time: number) => lenis.current?.lenis?.raf(time * 1000);
    gsap.ticker.add(drive);
    gsap.ticker.lagSmoothing(0);
    return () => gsap.ticker.remove(drive);
  }, []);

  useEffect(() => setStill(matchMedia("(prefers-reduced-motion: reduce)").matches), []);

  useEffect(() => {
    let left = false;
    let stop = () => {};
    const begin = async () => {
      // The seabed spells the name in the display face, so the scene waits for that font.
      const [{ Sea }] = await Promise.all([import("./sea"), document.fonts.load("400 100px 'Dela Gothic One'", "shoal")]);
      const surface = canvas.current;
      const root = page.current;
      if (left || !surface || !root) return;
      const find = (selector: string) => {
        const element = root.querySelector<HTMLElement>(selector);
        if (!element) throw new Error(`missing ${selector}`);
        return element;
      };
      const scene = new Sea(surface, { word: find("[data-word]"), drop: find(".hero-copy"), grid: find("[data-grid]"), shore: find("[data-shore]"), text: () => root.querySelectorAll<HTMLElement>("[data-calm]") });
      const tick = (_time: number, delta: number) => scene.frame(delta / 1000);
      const watcher = new ResizeObserver(() => {
        scene.resize();
        scene.frame(0);
      });
      const listening = new AbortController();
      const { signal } = listening;
      gsap.ticker.add(tick);
      watcher.observe(surface);
      addEventListener("pointermove", (e) => scene.movePointer(e.clientX, e.clientY), { passive: true, signal });
      addEventListener("pointerdown", (e) => scene.ring(e.clientX, e.clientY), { passive: true, signal });
      document.documentElement.addEventListener("pointerleave", () => scene.movePointer(-9999, -9999), { signal });
      setSea(scene);
      stop = () => {
        gsap.ticker.remove(tick);
        watcher.disconnect();
        listening.abort();
        scene.dispose();
      };
    };
    begin().catch(calmFallback);
    return () => {
      left = true;
      stop();
    };
  }, []);

  useEffect(() => {
    if (sea) sea.still = still;
  }, [sea, still]);

  // One timeline per stretch of water: gather, release, come ashore.
  useGSAP(
    () => {
      if (!sea) return;
      const leg = (trigger: string, start: string, end: string, from: object, to: object) =>
        gsap.fromTo(sea, from, { ...to, ease: "none", immediateRender: false, scrollTrigger: { trigger, start, end, scrub: true } });
      leg("#checks", "top 70%", "top top", { formation: 0, deep: 0, pale: 0 }, { formation: 1, deep: 0.36, pale: 1 });
      leg("#losses", "top 95%", "top 30%", { formation: 1, far: 0 }, { formation: 0, far: 0.82 });
      leg("#start", "top 140%", "top 60%", { deep: 0.36, pale: 1, far: 0.82 }, { deep: 0.05, pale: 0.25, far: 0.45 });
    },
    { dependencies: [sea], scope: page },
  );

  return (
    <MotionConfig reducedMotion="user">
      <TooltipProvider delayDuration={150}>
        <ReactLenis root options={{ autoRaf: false, anchors: true }} ref={lenis}>
          <ScrollSync />
          <WetSandFilter />
          <canvas ref={canvas} className="sea" aria-hidden="true" />
          <div ref={page} className="page">
            <a className="skip" href="#main">Skip to content</a>
            <Nav still={still} onStill={setStill} />
            <main id="main">
              <Hero sea={sea} />
              <Checks sea={sea} />
              <Losses />
              <Gauge />
              <Tokens />
              <Shore />
            </main>
          </div>
        </ReactLenis>
      </TooltipProvider>
    </MotionConfig>
  );
}
