import { useRef } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";
import { ArrowUpRightIcon } from "@phosphor-icons/react";

export function Losses() {
  const scope = useRef<HTMLElement>(null);
  useGSAP(
    () => {
      const mm = gsap.matchMedia();
      mm.add("(prefers-reduced-motion: no-preference) and (min-width: 701px)", () => {
        gsap.fromTo(".loss-a .sum", { xPercent: 9 }, { xPercent: -3, ease: "none", scrollTrigger: { trigger: ".loss-a", start: "top bottom", end: "bottom top", scrub: 0.6 } });
        gsap.fromTo(".loss-b .sum", { xPercent: -9 }, { xPercent: 4, ease: "none", scrollTrigger: { trigger: ".loss-b", start: "top bottom", end: "bottom top", scrub: 0.6 } });
      });
    },
    { scope },
  );
  return (
    <section className="losses" id="losses" ref={scope} aria-labelledby="losses-h">
      <h2 data-calm id="losses-h">Two pools on Stellar lost money in four months. Both times it started where a token meets the books.</h2>
      <article className="loss-a">
        <p className="sum" data-calm>717,518.92</p>
        <div className="story" data-calm>
          <h3>USDC, Comet BLND-USDC pool, <time>2026-08-25</time></h3>
          <p>The pool accepted a swap with the same token in and out. Its second write to the books overwrote the first, so the books fell while the tokens stayed.</p>
          <a href="https://olympix.security/exploits/cometdexs-718k-loss-and-how-olympix-would-have-prevented-it">Olympix write-up <ArrowUpRightIcon weight="bold" aria-hidden="true" /></a>
        </div>
      </article>
      <article className="loss-b">
        <div className="story" data-calm>
          <h3>About this many dollars, six Aquarius pools, <time>2026-12-06</time></h3>
          <p>The pool turned an oversized swap into a negative amount, and the token treated a negative transfer as a success that moved nothing. Ultra Stellar covered the loss. No user funds were lost.</p>
          <a href="https://lumenloop.com/news/ultra-token-aquarius-post-mortem-december-6-incident">Lumen Loop summary <ArrowUpRightIcon weight="bold" aria-hidden="true" /></a>
        </div>
        <p className="sum" data-calm>119,600</p>
      </article>
    </section>
  );
}
