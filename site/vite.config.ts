import { statSync } from "node:fs";
import { ui } from "@risinghq/ui/vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

const wasm = new URL("src/wasm/lunario_bg.wasm", import.meta.url);

export default defineConfig({
  base: "/lunario/",
  build: { outDir: "dist/lunario", emptyOutDir: true },
  // The size a compressed download reports is not the size that arrives.
  define: { WASM_BYTES: statSync(wasm).size },
  plugins: [svelte(), ui({ context: "app" })],
  server: { port: Number(process.env.PORT) || 5173 },
});
