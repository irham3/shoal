import { useEffect, useRef } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";
import { motion } from "motion/react";
import { ArrowDownIcon } from "@phosphor-icons/react";
import { SplitTitle } from "@/components/SplitTitle";
import type { Sea } from "../sea";

export function Hero({ sea }: { sea: Sea | null }) {
  const scope = useRef<HTMLElement>(null);
  const tag = useRef<HTMLParagraphElement>(null);

  useEffect(() => {
    if (!sea) return;
    sea.onRogue = (x, y) => {
      const label = tag.current;
      if (!label) return;
      const floor = label.parentElement!.querySelector(".hero-copy")!.getBoundingClientRect().top - label.offsetHeight - 14;
      const left = Math.min(innerWidth - label.offsetWidth - 12, Math.max(12, x - 26));
      label.style.translate = `${left}px ${Math.max(84, y + 26 > floor ? Math.min(floor, y - 26 - label.offsetHeight) : y + 26)}px`;
    };
  }, [sea]);

  useGSAP(
    () => {
      gsap.fromTo(tag.current, { autoAlpha: 1 }, { autoAlpha: 0, immediateRender: false, ease: "none", scrollTrigger: { trigger: scope.current, start: "8% top", end: "26% top", scrub: true } });
      gsap.to(".hero-copy", { y: -70, ease: "none", scrollTrigger: { trigger: scope.current, start: "top top", end: "bottom top", scrub: true } });
    },
    { scope },
  );

  return (
    <section className="hero" id="top" ref={scope}>
      <div className="word" data-word aria-hidden="true" />
      <p className="rogue-tag" ref={tag}>One of the 9 checks that the exploited Comet build fails</p>
      <div className="hero-copy">
        <div data-calm><SplitTitle text="Test your Soroban pool against the tokens that break pools" className="hero-title" /></div>
        <div className="hero-side" data-calm>
          <p>
            shoal loads your compiled pool, feeds it 11 kinds of misbehaving token, and checks the books after every action.
            Each bug comes back once, with a command that replays it.
          </p>
          <div className="actions">
            <motion.a className="button solid" href="#start" whileHover={{ y: -2 }} whileTap={{ scale: 0.97 }}>Run it</motion.a>
            <motion.a className="button line" href="#checks" whileHover={{ y: -2 }} whileTap={{ scale: 0.97 }}>See it catch a bug <ArrowDownIcon weight="bold" aria-hidden="true" /></motion.a>
          </div>
        </div>
      </div>
    </section>
  );
}
