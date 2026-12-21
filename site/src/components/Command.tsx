import { CopyButton } from "@/components/motion/copy-button";

/** A shell command cut from foam-white paper, with its copy button. */
export function Command({ code }: { code: string }) {
  return (
    <div className="command">
      <pre tabIndex={0}><code>{code}</code></pre>
      <CopyButton value={code} className="command-copy" labels={{ copy: "Copy command" }} />
    </div>
  );
}
