import { readFileSync, rmSync, writeFileSync } from "node:fs";
import type { ReactNode } from "react";
import { renderToString } from "react-dom/server";
import { App } from "./App";
import { DocsPage } from "./DocsPage";

const EMPTY_ROOT = '<div id="root"></div>';
const FONTS = ["dela-gothic-one-latin-400-normal.woff2", "reddit-sans-latin-wght-normal.woff2"];

const manifest: Record<string, { file: string; assets?: string[] }> = JSON.parse(readFileSync("dist/.vite/manifest.json", "utf8"));
const files = new Set(Object.values(manifest).flatMap(({ file, assets = [] }) => [file, ...assets]));
const preloads = FONTS.map((font) => {
  const name = font.replace(".woff2", "-");
  const file = [...files].find((f) => f.startsWith(`assets/${name}`) && f.endsWith(".woff2"));
  if (!file) throw new Error(`the build has no ${font}`);
  return `<link rel="preload" href="/${file}" as="font" type="font/woff2" crossorigin>`;
}).join("\n");

/** Puts the rendered page into the built HTML, so it reads without JavaScript. */
function fill(file: string, page: ReactNode) {
  const html = readFileSync(file, "utf8");
  if (!html.includes(EMPTY_ROOT)) throw new Error(`${file} has no empty root`);
  const rendered = renderToString(page);
  writeFileSync(file, html.replace(EMPTY_ROOT, () => `<div id="root">${rendered}</div>`).replace("</title>", () => `</title>\n${preloads}`));
}

fill("dist/index.html", <App />);
fill("dist/docs.html", <DocsPage />);
rmSync("dist/.vite", { recursive: true });
