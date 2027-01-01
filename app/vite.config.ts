import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { defineConfig } from "vite";
const build = createHash("sha256").update(readFileSync(new URL("./src/wasm/riftbound.inline.js", import.meta.url))).digest("hex").slice(0, 8);
export default defineConfig({ define: { ENGINE_BUILD: JSON.stringify(build) }, build: { chunkSizeWarningLimit: 6000 } });
