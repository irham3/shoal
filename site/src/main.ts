import "@fontsource/ibm-plex-sans/latin-400.css";
import "@fontsource/ibm-plex-sans/latin-500.css";
import "@fontsource/ibm-plex-sans/latin-600.css";
import "@fontsource/ibm-plex-mono/latin-400.css";
import "./style.css";
import { animate, stagger } from "motion";
import { gsap } from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import Lenis from "lenis";

const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

function setupCopy(): void {
  document.querySelectorAll<HTMLButtonElement>("button[data-copy]").forEach((button) => {
    button.addEventListener("click", async () => {
      const source = document.getElementById(button.dataset.copy ?? "");
      if (!source) return;
      try {
        await navigator.clipboard.writeText(source.textContent ?? "");
        button.textContent = "Copied";
      } catch {
        button.textContent = "Select and copy";
      }
      if (!reduced) animate(button, { scale: [0.96, 1] }, { duration: 0.18 });
      window.setTimeout(() => (button.textContent = "Copy"), 1600);
    });
  });
}

function enterHero(): void {
  animate(
    "[data-enter]",
    { opacity: [0, 1], transform: ["translateY(12px)", "translateY(0)"] },
    { duration: 0.5, delay: stagger(0.08), ease: [0.2, 0, 0, 1] },
  );
}

const format = (n: number) =>
  n.toLocaleString("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 });

/** Scrubs the testnet figure from before the swap to after it. */
function scrubBooks(): void {
  const chart = document.querySelector<HTMLElement>(".books");
  const bar = chart?.querySelector<HTMLElement>(".bar.books");
  if (!chart || !bar) return;
  const counters = [...chart.querySelectorAll<HTMLElement>("span[data-to]")];
  const timeline = gsap.timeline({
    scrollTrigger: { trigger: chart, start: "top 80%", end: "center 45%", scrub: 0.6 },
  });
  timeline.fromTo(
    bar,
    { scaleX: Number(bar.dataset.from) },
    { scaleX: Number(bar.style.getPropertyValue("--w")), ease: "none" },
    0,
  );
  counters.forEach((el) => {
    const state = { value: Number(el.dataset.from) };
    timeline.to(
      state,
      { value: Number(el.dataset.to), ease: "none", onUpdate: () => void (el.textContent = format(state.value)) },
      0,
    );
  });
}

function smoothScroll(): void {
  const lenis = new Lenis({ anchors: true });
  lenis.on("scroll", ScrollTrigger.update);
  gsap.ticker.add((time) => lenis.raf(time * 1000));
  gsap.ticker.lagSmoothing(0);
}

setupCopy();
if (!reduced) {
  gsap.registerPlugin(ScrollTrigger);
  smoothScroll();
  enterHero();
  scrubBooks();
}
