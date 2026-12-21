import { useEffect, useRef, useState } from "react";
import gsap from "gsap";
import { ScrollTrigger } from "gsap/ScrollTrigger";
import { useGSAP } from "@gsap/react";
import { type LenisRef, ReactLenis, useLenis } from "lenis/react";
import { MotionConfig } from "motion/react";
import { GithubLogoIcon } from "@phosphor-icons/react";
import { Fish } from "@/components/Fish";
import { WetSandFilter } from "@/components/WetSand";
import CHAPTERS from "virtual:chapters";
import { Mark } from "./sections/Nav";
import { HOME, REPO } from "./words";
import shoreline from "./shoreline.webp";

gsap.registerPlugin(ScrollTrigger, useGSAP);

function ScrollSync() {
  useLenis(ScrollTrigger.update);
  return null;
}

export function DocsPage() {
  const page = useRef<HTMLDivElement>(null);
  const lenis = useRef<LenisRef>(null);
  const [here, setHere] = useState(CHAPTERS[0].id);

  useEffect(() => {
    const drive = (time: number) => lenis.current?.lenis?.raf(time * 1000);
    gsap.ticker.add(drive);
    gsap.ticker.lagSmoothing(0);
    return () => gsap.ticker.remove(drive);
  }, []);

  useEffect(() => {
    void document.fonts.ready.then(() => ScrollTrigger.refresh());
  }, []);

  useGSAP(
    () => {
      for (const { id } of CHAPTERS) {
        ScrollTrigger.create({ trigger: `#${id}`, start: "top 40%", end: "bottom 40%", onToggle: (self) => self.isActive && setHere(id) });
      }
      const mm = gsap.matchMedia();
      mm.add("(prefers-reduced-motion: no-preference)", () => {
        gsap.to(".docs-top img", { yPercent: 9, ease: "none", scrollTrigger: { trigger: ".docs-top", start: "top top", end: "bottom top", scrub: true } });
      });
    },
    { scope: page },
  );

  return (
    <MotionConfig reducedMotion="user">
      <ReactLenis root options={{ autoRaf: false, anchors: true }} ref={lenis}>
        <ScrollSync />
        <WetSandFilter />
        <div className="docs" ref={page}>
          <a className="skip" href="#main">Skip to content</a>
          <header className="docs-top">
            <img src={shoreline} width={1280} height={640} alt="" fetchPriority="high" />
            <div className="docs-bar">
              <a className="brand" href={HOME} aria-label="shoal, home"><Mark /><span>shoal</span></a>
              <a className="github" href={REPO}><GithubLogoIcon weight="fill" aria-hidden="true" /><span>GitHub</span></a>
            </div>
            <h1>From a clone to a red check in CI</h1>
          </header>
          <div className="docs-body">
            <nav className="docs-nav" aria-label="Chapters">
              {CHAPTERS.map(({ id, title }) => (
                <a key={id} href={`#${id}`} aria-current={here === id ? "location" : undefined}>
                  {here === id && <Fish group="chapter" />}
                  <span>{title}</span>
                </a>
              ))}
            </nav>
            <main id="main">
              {CHAPTERS.map(({ id, title, html }) => (
                <section key={id} id={id} aria-labelledby={`${id}-h`}>
                  <h2 id={`${id}-h`}>{title}</h2>
                  <div className="prose" dangerouslySetInnerHTML={{ __html: html }} />
                </section>
              ))}
            </main>
          </div>
        </div>
      </ReactLenis>
    </MotionConfig>
  );
}
