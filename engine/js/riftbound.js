// Riftbound engine: JavaScript API around the WebAssembly build. See docs/INTERFACE.md.
const enc = new TextEncoder(), dec = new TextDecoder();

/** Loads the engine. `src` is a URL, an ArrayBuffer, or nothing (the .wasm next to this file). */
export async function load(src) {
  const bytes = src instanceof ArrayBuffer || ArrayBuffer.isView(src) ? src
    : await (await fetch(src ?? defaultUrl())).arrayBuffer();
  const mod = await WebAssembly.compile(bytes);
  return new Engine(mod);
}
function defaultUrl() { return new URL("./riftbound_engine.wasm", import.meta.url); }

class Engine {
  constructor(mod) { this.mod = mod; this.boot(); }
  boot() { this.x = new WebAssembly.Instance(this.mod, {}).exports; this.epoch = (this.epoch ?? 0) + 1; }
  read(p) { const n = new DataView(this.x.memory.buffer).getUint32(p, true); const s = dec.decode(new Uint8Array(this.x.memory.buffer, p + 4, n)); this.x.rb_free(p, n + 4); return s; }
  call(q) {
    const b = enc.encode(JSON.stringify(q)); let r;
    try {
      const p = this.x.rb_alloc(b.length); new Uint8Array(this.x.memory.buffer, p, b.length).set(b);
      r = JSON.parse(this.read(this.x.rb_call(p, b.length))); this.x.rb_free(p, b.length);
    } catch (e) {
      // the instance can't be trusted after a crash: start a fresh one, games rebuild themselves from their log
      let why = String(e); try { why = this.read(this.x.rb_panic()) || why; } catch { /* keep the first message */ }
      this.boot(); throw new Error("engine crash: " + why);
    }
    if ("err" in r) throw new Error(r.err);
    return r.ok;
  }
  cards() { return (this._cards ??= this.call({ m: "cards" })); }
  decks() { return (this._decks ??= this.call({ m: "decks" })); }
  newGame({ seed = 1, decks, first = null }) { return new Game(this, { seed, decks, first }, []); }
  replay({ seed = 1, decks, first = null, log = [] }) { return new Game(this, { seed, decks, first }, log); }
}
class Game {
  constructor(e, setup, log, h) { this.e = e; this.setup = setup; this.saved = [...log]; if (h === undefined) this.build(); else { this.h = h; this.epoch = e.epoch; } }
  build() { this.h = this.e.call({ m: "new", ...this.setup, log: this.saved }); this.epoch = this.e.epoch; }
  q(m, a) { if (this.epoch !== this.e.epoch) this.build(); return this.e.call({ m, h: this.h, ...a }); }
  /** Events from before the first decision (opening hands). */
  start(seat = null) { return this.q("start", { seat }); }
  view(seat = null) { return this.q("view", { seat }); }
  decision() { return this.q("decision"); }
  legalActions(seat) { const d = this.decision(); return d && d.seat === seat ? d.actions : []; }
  apply(id, seat = null) { const r = this.q("apply", { id, seat }); this.saved.push(id); return r; }
  botAction(seat, { level = "greedy", iterations = 40 } = {}) { return this.q("bot", { seat, level, iterations }); }
  log() { return [...this.saved]; }
  clone() { if (this.epoch !== this.e.epoch) this.build(); return new Game(this.e, this.setup, this.saved, this.e.call({ m: "clone", h: this.h })); }
  free() { if (this.epoch === this.e.epoch) this.e.call({ m: "free", h: this.h }); }
}
