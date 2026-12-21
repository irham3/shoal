import { useRef } from "react";
import gsap from "gsap";
import { SplitText } from "gsap/SplitText";
import { useGSAP } from "@gsap/react";

gsap.registerPlugin(SplitText, useGSAP);

/** The page title, whose words rise into place once its font is ready. */
export function SplitTitle({ text, className }: { text: string; className: string }) {
  const title = useRef<HTMLHeadingElement>(null);
  useGSAP((_context, contextSafe) => {
    const rise = contextSafe?.(() => {
      if (!title.current) return;
      gsap.set(title.current, { visibility: "visible" });
      if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
      const { words } = SplitText.create(title.current, { type: "words" });
      gsap.from(words, { autoAlpha: 0, y: 40, duration: 0.9, ease: "power3.out", stagger: 0.045 });
    });
    void document.fonts.ready.then(rise);
  });
  return <h1 ref={title} className={className}>{text}</h1>;
}
