import "@fontsource/alegreya-sans/400.css";
import "@fontsource/alegreya-sans/700.css";
import "@fontsource/alegreya-sans/800.css";
import "@fontsource/grenze/600.css";
import "@fontsource/grenze/700.css";
import "./styles.css";
import cardsJson from "./data/cards.json";
import { Narrator, toActions, toView, type EGame } from "./engine.ts";
import { KEYWORDS, LOR_TABLE } from "./glossary.ts";
import { mockGame, SCENES, type Scene } from "./mock.ts";
import { cardFace, chainHtml, def, domClass, guide, logHtml, markArtFailed, phaseHtml, scoreHtml, tableHtml, tipHtml, type UiState } from "./render.ts";
import { startScreen, type StartChoice } from "./start.ts";
import { Thinker } from "./thinker.ts";
import { WASM } from "./wasm/bytes.js";
import { load, type Engine, type Setup } from "./wasm/engine.js";
import { esc } from "./text.ts";
import type { Action, CardDef, Catalog, GameEvent, GameView, Permanent, Seat } from "./types.ts";

const $ = <T extends HTMLElement>(id: string): T => document.getElementById(id) as T;
const cat: Catalog = new Map((cardsJson as unknown as CardDef[]).map((c) => [c.id, c]));
const calm = matchMedia("(prefers-reduced-motion: reduce)");

let game: EGame | null = null;
let seat: Seat = 0;
let names: [string, string] = ["You", "Bot"];
let rb: Engine;
let setup: Setup | null = null;
/** Where the log stood at the player's last click, for "just happened". */
let since = 0;
let narrator = new Narrator(cat, seat);
let view: GameView;
let run = 0;
const ui: UiState = { selected: [], live: new Set(), targets: new Set(), actions: [], log: [], thinking: false, showArt: true };

/* ---------- state ---------- */
const OPEN = ["play", "move", "hide", "ability"];
function refresh(): void {
  if (!game) return;
  const d = game.decision();
  view = toView(game.view(seat), d, seat, names);
  ui.actions = toActions(d, seat);
  ui.thinking = d != null && d.seat !== seat;
  ui.selected = ui.selected.filter((u) => ui.actions.some((a) => a.source === u));
  const picks = ui.actions.filter((a) => a.kind === "pick");
  ui.live = new Set(ui.actions.filter((a) => OPEN.includes(a.kind)).map((a) => a.source!));
  ui.targets = new Set(picks.map((a) => a.target!));
  const sel = ui.selected[0];
  if (sel) for (const a of ui.actions) if (a.source === sel && a.target) ui.targets.add(a.target);
  // Cards already picked in a multi-step choice stay marked.
  if (view.decision) ui.selected.push(...view.decision.picked);
  draw();
}

function rects(): Map<string, DOMRect> {
  const m = new Map<string, DOMRect>();
  document.querySelectorAll<HTMLElement>("#table .perm, #table .card, #table .leader").forEach((e) => m.set(e.dataset.uid!, e.getBoundingClientRect()));
  return m;
}
const NEWS = ["play", "ability", "kill", "conquer", "score", "counter", "hide", "stun"];
function draw(): void {
  const before = rects();
  const scroll = document.querySelector(".hand")?.scrollLeft ?? 0;
  const focus = (document.activeElement as HTMLElement | null)?.dataset?.uid;
  $("phase").innerHTML = phaseHtml(view);
  $("table").innerHTML = tableHtml(view, cat, ui);
  const hand = document.querySelector(".hand");
  if (hand) hand.scrollLeft = scroll;
  const g = guide(view, cat, ui);
  $("guide").innerHTML = `<h2>${esc(g.title)}</h2><p>${esc(g.text)}</p>`;
  $("chain").innerHTML = chainHtml(view, cat, ui);
  $("log").innerHTML = logHtml(view, ui.log);
  $("log").scrollTop = 1e6;
  $("last").textContent = ui.log.at(-1)?.text ?? "";
  const news = ui.log.slice(since).filter((e) => NEWS.includes(e.kind) && (e.seat !== seat || e.kind === "score")).slice(-4);
  $("recap").innerHTML = view.winner == null && !ui.thinking && news.length ? `<h3>Just happened</h3>${news.map((e) => `<p>${esc(e.text)}</p>`).join("")}` : "";
  $("their-score").innerHTML = scoreHtml(view, (1 - seat) as Seat);
  $("your-score").innerHTML = scoreHtml(view, seat);
  drawOptions();
  drawOverlay();
  $("undo").hidden = !history.can();
  if (focus) document.querySelector<HTMLElement>(`#table [data-uid="${CSS.escape(focus)}"]`)?.focus({ preventScroll: true });
  if (!calm.matches && before.size) glide(before);
}
/** Cards slide from where they were, so every move can be followed by eye. */
function glide(before: Map<string, DOMRect>): void {
  document.querySelectorAll<HTMLElement>("#table .perm, #table .card, #table .leader").forEach((e) => {
    const b = before.get(e.dataset.uid!);
    const a = e.getBoundingClientRect();
    if (!b) { e.animate([{ opacity: 0, transform: "translateY(-12px)" }, {}], { duration: 220, easing: "ease-out" }); return; }
    const dx = b.left + b.width / 2 - a.left - a.width / 2;
    const dy = b.top + b.height / 2 - a.top - a.height / 2;
    if (Math.hypot(dx, dy) < 4) return;
    e.animate([{ transform: `translate(${dx}px,${dy}px) scale(${b.width / a.width || 1})`, zIndex: 9 }, { transform: "none", zIndex: 9 }], { duration: 340, easing: "cubic-bezier(.2,.7,.2,1)" });
  });
}

function label(a: Action): string {
  const c = a.cost;
  const free = c && !c.energy && !c.power.length;
  return c && !free ? `${a.label} (${[c.energy ? `${c.energy} Energy` : "", c.power.length ? `${c.power.length} Power` : ""].filter(Boolean).join(", ")})` : a.label;
}
const btn = (a: Action, cls = ""): string => `<button type="button" class="${cls}" data-key="${a.key}"${a.card ? ` data-card="${esc(a.card)}"` : ""}>${esc(label(a))}</button>`;
function drawOptions(): void {
  const sel = ui.selected[0];
  const opts = ui.actions.filter((a) => a.kind === "option" || a.kind === "cancel" || (sel && a.source === sel && !a.target));
  $("options").innerHTML = opts.map((a) => btn(a, a.kind === "cancel" ? "quiet" : "")).join("") + (sel && view.decision && ["main", "priority", "focus"].includes(view.decision.kind) ? `<button type="button" class="quiet" data-ui="deselect">Deselect</button>` : "");
  const main = ui.actions.find((a) => a.kind === "done" || a.kind === "pass" || a.kind === "endTurn");
  $("primary").innerHTML = view.winner != null
    ? `<button type="button" class="act" data-ui="menu">New game</button>`
    : main ? btn(main.kind === "done" && view.decision ? { ...main, label: view.decision.kind === "moveMore" ? "Move now" : view.decision.picked.length ? "Done" : "Choose none" } : main, "act") : ui.thinking ? `<button type="button" class="act" disabled>Bot's move</button>` : "";
}
/** Cards to choose from that lie nowhere on the table, such as the top of the deck. */
function offTable(): boolean {
  const d = view.decision;
  return Boolean(d?.cards.length) && d!.cards.some((c) => !document.querySelector(`#table [data-uid="${CSS.escape(c.uid)}"]`));
}
let peek = false;
function drawOverlay(): void {
  const o = $("overlay");
  const d = view.decision;
  const mull = d?.kind === "mulligan";
  $("unpeek").hidden = !peek;
  if (d && (mull || offTable())) {
    if (peek) { o.hidden = true; return; }
    const done = ui.actions.find((a) => a.kind === "done");
    const n = d.picked.length;
    const rest = ui.actions.filter((a) => a.kind === "option" || a.kind === "cancel");
    o.className = mull ? "mull" : "picker";
    o.innerHTML = `<h2>${mull ? "Your opening hand" : esc(d.prompt)}</h2><p>${mull ? "Click up to 2 cards to replace. Cheap units you can play early are good to keep." : d.source ? `For ${esc(d.source)}.` : ""}</p>
      <div class="mull-cards" style="--k:${d.cards.length}">${d.cards.map((h) => `<button type="button" class="card ${domClass(def(cat, h.id))} ${d.picked.includes(h.uid) ? (mull ? "replace" : "chosen") : ui.targets.has(h.uid) ? "target" : "off"}" data-uid="${esc(h.uid)}" data-card="${esc(h.id)}" aria-label="${esc(def(cat, h.id).name)}">${cardFace(def(cat, h.id), ui, { w: 480 })}</button>`).join("")}</div>
      <div class="row">${done ? btn({ ...done, label: mull ? (n ? `Replace ${n}` : "Keep all") : n ? "Done" : "Choose none" }, "act") : ""}${rest.map((a) => btn(a)).join("")}
      ${mull ? (n ? `<button type="button" data-ui="undo">Start over</button>` : "") : `<button type="button" data-ui="peek">Look at the table</button>`}</div>`;
    o.hidden = false;
  } else if (view.winner != null && !o.dataset.closed) {
    o.className = "end";
    o.innerHTML = `<h2>${view.winner === seat ? "You won" : "You lost"}</h2><p>${view.players[seat].score} to ${view.players[1 - seat]!.score} points after ${view.turn} turns.</p>
      <div><button type="button" class="act" data-ui="menu">New game</button> <button type="button" data-ui="close-end">Look at the board</button></div>`;
    o.hidden = false;
  } else { o.hidden = true; o.innerHTML = ""; }
}

/* ---------- playing ---------- */
const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));
function step(key: number): GameEvent[] {
  const told = narrator.tell(game!.apply(key, seat), game!.view(seat));
  ui.log.push(...told);
  keep();
  return told;
}
/** The running game survives a reload: setup and answers are enough to rebuild it. */
declare const ENGINE_BUILD: string;
const SAVE = "riftbound.game";
function keep(): void {
  if (!setup || !game?.log) return;
  try { if (game.decision()) localStorage.setItem(SAVE, JSON.stringify({ build: ENGINE_BUILD, setup, log: game.log() })); else localStorage.removeItem(SAVE); } catch { /* private mode */ }
}
/** Undo goes back to the player's last own choice by replaying the game up to it. */
const history = {
  marks: [] as { at: number; log: GameEvent[] }[],
  rebuild: null as null | ((log: number[]) => EGame),
  can(): boolean { return this.rebuild != null && this.marks.length > 0; },
  mark(): void { if (game?.log) this.marks.push({ at: game.log().length, log: [...ui.log] }); },
  back(): void {
    const m = this.marks.pop();
    if (!m || !game?.log || !this.rebuild) return;
    const ids = game.log().slice(0, m.at);
    game.free?.();
    game = this.rebuild(ids);
    ui.log = m.log;
    since = m.log.length;
    keep();
  },
};
async function act(a: Action): Promise<void> {
  if (!game || ui.thinking) return;
  hideTip();
  const d = view.decision;
  if (!d || ["main", "priority", "focus"].includes(d.kind) || (d.kind === "mulligan" && !d.picked.length)) { history.mark(); since = ui.log.length; }
  ui.selected = [];
  peek = false;
  try { step(a.key); } catch (e) { return fail(e); }
  refresh();
  await bots();
}
let thinker: Thinker | undefined;
async function bots(): Promise<void> {
  const mine = ++run;
  for (;;) {
    const d = game?.decision();
    if (!d || d.seat === seat) return;
    await sleep(calm.matches ? 250 : 650);
    if (mine !== run || !game) return;
    // A hard decision can take seconds, so the bot thinks beside the page.
    const action = setup && game.log ? await thinker?.ask({ setup, log: game.log(), seat: d.seat }) : null;
    if (mine !== run || !game) return;
    let told: GameEvent[];
    try { told = step(action ?? game.botAction(d.seat)); } catch (e) { return fail(e); }
    refresh();
    await showPlayed(told, mine);
  }
}
/** Hold up each card the bot plays, because a spell can be gone again before you find it. */
async function showPlayed(told: GameEvent[], mine: number): Promise<void> {
  for (const e of told) {
    if (e.kind !== "play" || e.seat === seat || !e.card) continue;
    const s = $("shown");
    s.innerHTML = `<span class="card ${domClass(def(cat, e.card))}">${cardFace(def(cat, e.card), ui, { w: 480 })}</span><b>${esc(e.text)}</b>`;
    s.hidden = false;
    await sleep(1500);
    if (mine !== run) break;
  }
  $("shown").hidden = true;
}
function fail(e: unknown): void {
  console.error(e);
  $("error").textContent = `The game engine stopped: ${e instanceof Error ? e.message : String(e)}. Go back to the start screen to begin a new game.`;
  $("error").hidden = false;
}

function choose(uid: string): void {
  const pick = ui.actions.find((a) => a.kind === "pick" && a.target === uid);
  if (pick) return void act(pick);
  const sel = ui.selected[0];
  const onto = sel && ui.actions.find((a) => a.source === sel && a.target === uid);
  if (onto) return void act(onto);
  const own = ui.actions.filter((a) => a.source === uid);
  if (!own.length) { if (sel) { ui.selected = []; refresh(); } return; }
  // A second click on a card with just one thing to do does it.
  if (sel === uid && own.length === 1 && !own[0]!.target) return void act(own[0]!);
  ui.selected = sel === uid ? [] : [uid];
  refresh();
}
function onPlace(place: string): boolean {
  const sel = ui.selected[0];
  const a = ui.actions.find((x) => x.target === place && (x.kind === "pick" || x.source === sel));
  if (a) void act(a);
  return Boolean(a);
}

/* ---------- input ---------- */
let drag: { uid: string; x: number; y: number; el: HTMLElement; ghost: HTMLElement | null } | null = null;
let dragged = false;
document.addEventListener("pointerdown", (e) => {
  dragged = false;
  const el = (e.target as HTMLElement).closest<HTMLElement>("#table [data-uid]");
  if (e.button || !el || !ui.live.has(el.dataset.uid!) || (e.pointerType === "touch" && el.closest(".hand"))) return;
  drag = { uid: el.dataset.uid!, x: e.clientX, y: e.clientY, el, ghost: null };
});
document.addEventListener("pointermove", (e) => {
  if (!drag) return;
  if (!drag.ghost) {
    if (Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 10) return;
    hideTip();
    const r = drag.el.getBoundingClientRect();
    ui.selected = [drag.uid];
    refresh();
    const el = document.querySelector<HTMLElement>(`#table [data-uid="${CSS.escape(drag.uid)}"]`)!;
    drag.ghost = el.cloneNode(true) as HTMLElement;
    drag.ghost.classList.add("ghost");
    drag.ghost.removeAttribute("data-uid");
    Object.assign(drag.ghost.style, { width: `${r.width}px`, height: `${r.height}px` });
    document.body.append(drag.ghost);
    el.classList.add("lifted");
  }
  drag.ghost.style.translate = `${e.clientX}px ${e.clientY}px`;
});
function endDrag(e: PointerEvent): void {
  const d = drag;
  drag = null;
  if (!d?.ghost) return;
  d.ghost.remove();
  dragged = true;
  const at = document.elementFromPoint(e.clientX, e.clientY);
  const uid = at?.closest<HTMLElement>("[data-uid]")?.dataset.uid;
  const place = at?.closest<HTMLElement>("[data-place]")?.dataset.place;
  const own = ui.actions.filter((a) => a.source === d.uid);
  const hit = own.find((a) => a.target && (a.target === uid || a.target === place)) ??
    (at?.closest("#table") && !at.closest(".hand, .home.you .stores") ? own.find((a) => !a.target && a.kind === "play") : undefined);
  if (hit && e.type === "pointerup") return void act(hit);
  ui.selected = [];
  refresh();
}
document.addEventListener("pointerup", endDrag);
document.addEventListener("pointercancel", endDrag);

document.addEventListener("click", (e) => {
  if (dragged) { dragged = false; return; }
  const t = e.target as HTMLElement;
  const cmd = t.closest<HTMLElement>("[data-ui]");
  if (cmd) return command(cmd);
  const key = t.closest<HTMLElement>("[data-key]")?.dataset.key;
  if (key != null) { const a = ui.actions.find((x) => x.key === Number(key)); if (a) void act(a); return; }
  if (!game || !t.closest("#table, #overlay, #chain")) return;
  const uid = t.closest<HTMLElement>("[data-uid]")?.dataset.uid;
  const place = t.closest<HTMLElement>("[data-place]")?.dataset.place;
  const direct = uid && ui.actions.some((a) => a.target === uid);
  if (!direct && place && onPlace(place)) return;
  if (uid) choose(uid);
  else if (ui.selected.length) { ui.selected = []; refresh(); }
});
function command(el: HTMLElement): void {
  const d = $<HTMLDialogElement>("dialog");
  switch (el.dataset.ui) {
    case "menu": return menu();
    case "deselect": ui.selected = []; return refresh();
    case "close-end": $("overlay").dataset.closed = "1"; $("overlay").hidden = true; return;
    case "undo": history.back(); run++; $("error").hidden = true; ui.selected = []; refresh(); void bots(); return;
    case "close": return d.close();
    case "peek": peek = !peek; return refresh();
    case "copy":
      void navigator.clipboard.writeText(JSON.stringify({ build: ENGINE_BUILD, setup, log: game?.log?.() })).then(() => { el.textContent = "Copied"; }, () => { el.textContent = "Couldn't copy"; });
      return;
    case "log": $("drawer").hidden = !$("drawer").hidden; $("log").scrollTop = 1e6; return;
    case "trash": {
      const p = view.players[Number(el.dataset.seat)]!;
      d.innerHTML = `<header><h2>${p === view.players[seat] ? "Your" : "Opponent's"} trash</h2><button type="button" data-ui="close">Close</button></header>
        <div class="pile">${p.trash.map((c) => `<span class="card" tabindex="0" data-card="${esc(c.id)}">${cardFace(def(cat, c.id), ui)}</span>`).join("") || "<p>Empty.</p>"}</div>`;
      return d.showModal();
    }
    case "help":
      d.innerHTML = `<header><h2>Riftbound for a Runeterra player</h2><button type="button" data-ui="close">Close</button></header><div class="help">
        <p>Move units to the two battlefields in the middle. Taking one scores a point at once, and holding it scores another at the start of each of your turns. First to 8 wins.</p>
        <div class="table-wrap"><table><thead><tr><th>In Runeterra</th><th>In Riftbound</th><th>What changes</th></tr></thead><tbody>${LOR_TABLE.map((r) => `<tr>${r.map((c) => `<td>${esc(c)}</td>`).join("")}</tr>`).join("")}</tbody></table></div>
        <h3>The last point</h3><p>You can't win by taking just one battlefield. The 8th point has to come from holding one at the start of your turn, from a card, or from scoring both battlefields in the same turn. Otherwise you draw a card instead.</p>
        <h3>Keywords</h3><dl>${KEYWORDS.map((k) => `<dt>${esc(k.name)}</dt><dd>${esc(k.text)}${k.lor ? ` <em>${esc(k.lor)}</em>` : ""}</dd>`).join("")}</dl></div>`;
      return d.showModal();
  }
}
document.addEventListener("keydown", (e) => {
  if (!game || $<HTMLDialogElement>("dialog").open || e.ctrlKey || e.metaKey || e.altKey) return;
  const on = (e.target as HTMLElement).closest("button, input, select");
  if (e.key === "Escape") {
    const c = ui.actions.find((a) => a.kind === "cancel");
    if (ui.selected.length && view.decision && !view.decision.picked.length) { ui.selected = []; refresh(); } else if (c) void act(c);
  } else if (e.key === " " && !on) {
    e.preventDefault();
    document.querySelector<HTMLButtonElement>("#primary [data-key]")?.click();
  }
});

/* ---------- card preview ---------- */
function permOf(uid?: string): Permanent | undefined {
  if (!uid || !game) return undefined;
  return [...view.players.flatMap((p) => p.base), ...view.battlefields.flatMap((b) => [...b.units[0], ...b.units[1], ...b.gear])].find((x) => x.uid === uid);
}
let tipTimer = 0;
function showTip(el: HTMLElement): void {
  const tip = $("tip");
  const host = $<HTMLDialogElement>("dialog");
  (host.open ? host : document.body).append(tip);
  tip.innerHTML = tipHtml(cat, el.dataset.card!, ui, permOf(el.dataset.uid));
  tip.hidden = false;
  const r = el.getBoundingClientRect();
  const w = tip.offsetWidth;
  const h = tip.offsetHeight;
  const x = r.right + 10 + w < innerWidth ? r.right + 10 : r.left - 10 - w > 0 ? r.left - 10 - w : Math.max(8, Math.min(innerWidth - w - 8, r.left));
  tip.style.left = `${x}px`;
  tip.style.top = `${Math.max(8, Math.min(innerHeight - h - 8, r.top + r.height / 2 - h / 2))}px`;
}
function hideTip(): void { clearTimeout(tipTimer); $("tip").hidden = true; }
document.addEventListener("pointerover", (e) => {
  if (e.pointerType === "touch" || drag?.ghost) return;
  const el = (e.target as HTMLElement).closest<HTMLElement>("[data-card]");
  clearTimeout(tipTimer);
  if (!el) return hideTip();
  tipTimer = window.setTimeout(() => showTip(el), 180);
});
document.addEventListener("focusin", (e) => {
  const el = (e.target as HTMLElement).closest<HTMLElement>("[data-card]");
  if (el && el.matches(":focus-visible")) showTip(el); else hideTip();
});
let press = 0;
document.addEventListener("touchstart", (e) => {
  hideTip();
  const el = (e.target as HTMLElement).closest<HTMLElement>("[data-card]");
  if (el) press = window.setTimeout(() => { showTip(el); dragged = true; drag = null; }, 420);
}, { passive: true });
for (const t of ["touchend", "touchmove", "touchcancel"]) document.addEventListener(t, () => clearTimeout(press), { passive: true });
document.addEventListener("contextmenu", (e) => { if ((e.target as HTMLElement).closest("[data-card]")) e.preventDefault(); });

/** A picture that can't be loaded is taken out; the drawn card under it is complete on its own. */
document.addEventListener("error", (e) => {
  const img = e.target as Element;
  if ((img instanceof HTMLImageElement || img instanceof SVGImageElement) && img.dataset.art) { markArtFailed(img.dataset.art); img.closest(".art")?.remove(); }
}, true);

/* ---------- screens ---------- */
function begin(g: EGame, s: Seat, rules: Setup | null): void {
  run++;
  game = g; seat = s; setup = rules; since = 0; peek = false;
  names = s === 0 ? ["You", "Bot"] : ["Bot", "You"];
  narrator = new Narrator(cat, s);
  history.marks = [];
  history.rebuild = rules ? (log) => rb.replay({ ...rules, log }) as unknown as EGame : null;
  Object.assign(ui, { selected: [], log: [] });
  narrator.learn(g.view(s));
  delete $("overlay").dataset.closed;
  $("shown").hidden = true;
  $("error").hidden = true;
  $("start").hidden = true;
  $("game").hidden = false;
  $("table").innerHTML = "";
  refresh();
  void bots();
}
function saved(): { setup: Setup; log: number[] } | null {
  // Rules can differ between engine builds, so an old game would replay into a different one.
  try { const s = JSON.parse(localStorage.getItem(SAVE) ?? "null"); return s?.build === ENGINE_BUILD ? s : null; } catch { return null; }
}
function choice(c: StartChoice): void {
  if (c === "resume") {
    const s = saved();
    // A newer engine may not accept an old game's answers.
    try { if (s) begin(rb.replay({ ...s.setup, log: s.log }) as unknown as EGame, 0, s.setup); }
    catch { localStorage.removeItem(SAVE); menu(); }
    return;
  }
  if ("scene" in c) return begin(mockGame(cat, c.scene), 0, null);
  const rules: Setup = { seed: crypto.getRandomValues(new Uint32Array(1))[0]!, decks: c.decks, first: null };
  begin(rb.newGame(rules) as unknown as EGame, 0, rules);
}
function menu(): void {
  run++;
  game?.free?.();
  game = null;
  hideTip();
  $("game").hidden = true;
  $("overlay").hidden = true;
  $("shown").hidden = true;
  $("start").hidden = false;
  startScreen($("start"), cat, rb.decks(), ui, saved() != null, choice);
}
const params = new URLSearchParams(location.search);
const scene = params.get("scene");
if (scene && (SCENES as readonly string[]).includes(scene)) begin(mockGame(cat, scene as Scene), 0, null);
else {
  const bytes = Uint8Array.from(atob(WASM), (c) => c.charCodeAt(0));
  load(bytes).then((e) => {
    rb = e;
    thinker = new Thinker(bytes);
    // Tokens are known only to the engine, so they have no picture.
    for (const c of rb.cards()) {
      const id = c.id.toUpperCase();
      if (!cat.has(id)) cat.set(id, { id, name: c.name, type: c.type as CardDef["type"], supertype: c.token ? "token" : null, domains: c.domains as CardDef["domains"], energy: null, power: [], might: c.might, text: c.text, image: null, tags: c.tags });
    }
    const seed = Number(params.get("seed"));
    const [a, b] = (params.get("decks") ?? "").split(",");
    if (seed && a && b) { const rules: Setup = { seed, decks: [a, b], first: null }; begin(rb.newGame(rules) as unknown as EGame, 0, rules); } else menu();
  }).catch(fail);
}
