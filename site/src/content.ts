/** Shapes of the data `build/content.ts` derives from the repository at build time. */
export type Chapter = { id: string; title: string; html: string };

export type Reports = {
  /** Token row, column and sequence of each check, in the order the fish are numbered. */
  slots: [row: number, col: number, sequence: string][];
  pools: {
    id: string;
    name: string;
    note: string;
    summary: { checks: number; pass: number; fail: number; known_design: number; note: number; fail_root_causes: number };
    /** Verdict and detail of every check that did not pass, by fish number. */
    odd: Record<number, [verdict: number, detail: string]>;
    repro: string;
  }[];
};
