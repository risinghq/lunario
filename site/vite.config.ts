import { existsSync, readdirSync, statSync } from "node:fs";
import { ui } from "@risinghq/ui/vite";
import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";
import { defineConfig } from "vite";

const wasm = new URL("src/wasm/lunario_bg.wasm", import.meta.url);

const almanacs = new URL("public/pdf/", import.meta.url);
const almanacYears = existsSync(almanacs)
  ? readdirSync(almanacs).flatMap((name) => /(\d{4})\.pdf$/.exec(name)?.[1] ?? [])
  : [];

export default defineConfig({
  // The size a compressed download reports is not the size that arrives.
  define: {
    WASM_BYTES: statSync(wasm).size,
    PDF_YEARS: almanacYears.map(Number),
  },
  plugins: [
    sveltekit({
      // The Worker's route keeps the base path, so the files sit under it too.
      adapter: adapter({ pages: "dist/lunario" }),
      paths: { base: "/lunario" },
      files: { assets: "public" },
    }),
    // SvelteKit does not pass app.html to plugins, so name it for the purge.
    ui({ context: "app", content: ["src/app.html"] }),
  ],
  server: { port: Number(process.env.PORT) || 5173 },
});
