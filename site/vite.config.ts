import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import tailwind from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";
import { chapters, reports, SOURCES } from "./build/content.ts";

const path = (relative: string) => fileURLToPath(new URL(relative, import.meta.url));

/** Serves the repository's own reports and Markdown as `virtual:reports` and `virtual:chapters`. */
function repositoryContent(): Plugin {
  const modules: Record<string, () => unknown> = { "virtual:chapters": chapters, "virtual:reports": reports };
  return {
    name: "shoal-content",
    resolveId: (id) => (id in modules ? `\0${id}` : undefined),
    load(id) {
      const make = modules[id.slice(1)];
      if (!id.startsWith("\0") || !make) return undefined;
      for (const source of SOURCES) this.addWatchFile(path(`../${source}`));
      return `export default ${JSON.stringify(make())}`;
    },
  };
}

/** The production headers, so `vite preview` runs under the same Content-Security-Policy. */
function productionHeaders(): Record<string, string> {
  const config: { headers: { source: string; headers: { key: string; value: string }[] }[] } = JSON.parse(readFileSync(path("./vercel.json"), "utf8"));
  const everywhere = config.headers.find(({ source }) => source === "/(.*)");
  if (!everywhere) throw new Error("vercel.json has no headers for every path");
  return Object.fromEntries(everywhere.headers.map(({ key, value }) => [key, value]));
}

export default defineConfig(({ isSsrBuild }) => ({
  plugins: [react(), tailwind(), repositoryContent()],
  resolve: { alias: { "@": path("./src") } },
  server: { port: 4191, strictPort: true },
  preview: { port: 4192, strictPort: true, headers: productionHeaders() },
  build: isSsrBuild
    ? { outDir: ".prerender", target: "node22", copyPublicDir: false }
    : {
        target: "es2022",
        // three.js is one lazy chunk of about 540 kB, loaded after the page has rendered.
        chunkSizeWarningLimit: 600,
        manifest: true,
        rolldownOptions: { input: [path("./index.html"), path("./docs.html")] },
      },
}));
