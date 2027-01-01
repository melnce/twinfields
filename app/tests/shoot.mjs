// Screenshots with stand-in card pictures: node tests/shoot.mjs <outdir> <scene:WxH[:noart]>...
import { chromium } from "@playwright/test";
const [out, ...jobs] = process.argv.slice(2);
const b = await chromium.launch({ executablePath: process.env.CHROMIUM ?? "/opt/pw-browsers/chromium-1243/chrome-linux64/chrome" });
for (const j of jobs) {
  const [scene, size, noart] = j.split(":"); const [width, height] = size.split("x").map(Number);
  const p = await b.newPage({ viewport: { width, height }, hasTouch: width < 760 });
  p.on("pageerror", (e) => console.log("PAGEERROR", e.message));
  await p.route("https://cmsassets.rgpub.io/**", (r) => {
    if (noart) return r.abort();
    const h = [...r.request().url()].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7); const wide = /1039x744|1038x744/.test(r.request().url());
    const [w, hh] = wide ? [1039, 744] : [744, 1039]; const c = h % 360;
    r.fulfill({ contentType: "image/svg+xml", body: `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${hh}"><defs><linearGradient id="g" x2="0" y2="1"><stop stop-color="hsl(${c} 45% 62%)"/><stop offset="1" stop-color="hsl(${(c + 60) % 360} 50% 22%)"/></linearGradient></defs><rect width="100%" height="100%" fill="url(#g)"/><circle cx="50%" cy="30%" r="130" fill="hsl(${c} 40% 82%)"/><path d="M${w / 2 - 230} ${hh * 0.66}q230-420 460 0z" fill="hsl(${c} 40% 30%)"/><circle cx="75" cy="75" r="50" fill="#fff"/><rect y="62%" width="100%" height="38%" fill="#f4efe2"/><text x="40" y="70%" font-size="48">Card picture</text></svg>` });
  });
  await p.goto(`http://127.0.0.1:4173/${scene === "start" ? "" : `?scene=${scene}`}`); await p.waitForTimeout(500);
  await p.screenshot({ path: `${out}/${scene}-${size}${noart ? "-noart" : ""}.png` });
  const over = await p.evaluate(() => [document.documentElement.scrollWidth - innerWidth, document.documentElement.scrollHeight - innerHeight]);
  console.log(j, "overflow", over); await p.close();
}
await b.close();
