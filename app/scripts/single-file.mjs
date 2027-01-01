// Packs the whole app into one page that opens by double-click: node scripts/single-file.mjs <out.html>
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { build } from "vite";
await build({ logLevel: "warn", build: { outDir: "dist-single", assetsInlineLimit: 1e8, chunkSizeWarningLimit: 1e5 } });
const files = readdirSync("dist-single/assets");
const read = (ext) => readFileSync(`dist-single/assets/${files.find((f) => f.endsWith(ext))}`, "utf8");
const css = read(".css").replace(/,url\(data:font\/woff;[^)]*\)\s*format\("?woff"?\)/g, "");
const js = read(".js").replace(/<\/script/gi, "<\\/script");
const html = readFileSync("dist-single/index.html", "utf8")
  .replace(/<link rel="stylesheet"[^>]*>/, () => `<style>${css}</style>`)
  .replace(/<script type="module"[^>]*><\/script>/, "")
  .replace("</body>", () => `<script type="module">${js}</script></body>`);
writeFileSync(process.argv[2], html);
console.log(process.argv[2], (html.length / 1e6).toFixed(2), "MB");
