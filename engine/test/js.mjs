// Plays games through the JavaScript API: node test/js.mjs [dist folder]
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import assert from "node:assert";
const dir = (process.argv[2] ?? "dist").replace(/\/$/, "");
for (const f of ["riftbound.js", "riftbound.inline.js"]) {
  const { load } = await import(pathToFileURL(`${dir}/${f}`));
  const rb = await load(f.includes("inline") ? undefined : readFileSync(`${dir}/riftbound_engine.wasm`));
  const d = rb.decks(); assert(d.length >= 2); assert(rb.cards().length > 1000);
  const t = performance.now(); let n = 0;
  for (let s = 0; s < 6; s++) {
    const setup = { seed: 50 + s, decks: [d[s % d.length].id, d[(s + 1) % d.length]] };
    const g = rb.newGame(setup); g.start(0);
    for (let q; (q = g.decision());) {
      assert(q.actions.length); assert.equal(g.legalActions(1 - q.seat).length, 0);
      const v = g.view(0); assert.equal(v.players[1].hand, null); assert.equal(v.toAct, q.seat);
      const c = q.actions.find(a => a.kind === "cancel");
      if (c && n % 7 === 0) { const before = JSON.stringify(g.view()).length; assert(before); g.apply(c.id); n++; continue; }
      const ev = g.apply(g.botAction(q.seat), 0); assert(ev.every(e => e.type)); n++;
      assert(ev.every(e => !(e.type === "draw" && e.player === 1 && e.card)));
    }
    const r = rb.replay({ ...setup, log: g.log() }); assert.equal(JSON.stringify(r.view()), JSON.stringify(g.view())); assert(g.view().winner !== null);
    g.free(); r.free();
  }
  console.log(f, "ok:", n, "decisions,", ((performance.now() - t) / n).toFixed(2), "ms each");
}
