import { useEffect, useRef } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";
import { motion } from "motion/react";
import { Command } from "@/components/Command";
import { SplitTitle } from "@/components/SplitTitle";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import type { Sea } from "../sea";
import { DOCS, INSTALL, REPO, SOURCE } from "../words";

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
      <p className="rogue-tag" ref={tag}>This fish is a failed check</p>
      <div className="hero-copy">
        <div className="hero-words" data-calm>
          <SplitTitle text="Test your Soroban pool with tokens that misbehave" className="hero-title" />
          <p>One command runs up to 332 checks on your compiled pool and shows which rule breaks.</p>
        </div>
        <div className="hero-side" data-calm>
          <Tabs defaultValue="unix" className="install">
            <TabsContent value="unix"><Command code={INSTALL} /></TabsContent>
            <TabsContent value="source"><Command code={SOURCE} /></TabsContent>
            <div className="install-foot">
              <TabsList className="systems" aria-label="How to install">
                <TabsTrigger className="system" value="unix">macOS, Linux</TabsTrigger>
                <TabsTrigger className="system" value="source">From source</TabsTrigger>
              </TabsList>
              <a href={`${REPO}/releases/latest`}>Windows zip</a>
            </div>
          </Tabs>
          <div className="actions">
            <motion.a className="button solid" href="#checks" whileHover={{ y: -2 }} whileTap={{ scale: 0.97 }}>See it catch a bug</motion.a>
            <motion.a className="button line" href={DOCS} whileHover={{ y: -2 }} whileTap={{ scale: 0.97 }}>Read the docs</motion.a>
          </div>
        </div>
      </div>
    </section>
  );
}
