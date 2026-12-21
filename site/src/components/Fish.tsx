import { motion } from "motion/react";

/** The school's own marker: one fish swims to whichever item is chosen. */
export function Fish({ group, bad = false }: { group: string; bad?: boolean }) {
  return (
    <motion.svg layoutId={group} className="fish" data-bad={bad} viewBox="0 0 52 24" aria-hidden="true" transition={{ type: "spring", stiffness: 320, damping: 30 }}>
      <path d="M1 3 13 11C20 4 27 3 32 4L30 0 38 5C44 7 49 10 51 13 47 17 40 20 32 20L27 24 26 20C20 19 16 17 13 14L3 21 7 12Z" />
    </motion.svg>
  );
}
