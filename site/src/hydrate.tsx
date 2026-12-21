import type { ReactNode } from "react";
import { createRoot, hydrateRoot } from "react-dom/client";

/** Takes over the prerendered page. The dev server sends an empty root, so it renders from scratch there. */
export function start(page: ReactNode) {
  const root = document.getElementById("root");
  if (!root) throw new Error("missing #root");
  if (root.firstElementChild) hydrateRoot(root, page);
  else createRoot(root).render(page);
}
