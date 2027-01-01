import { domainIcon } from "./icons.ts";
import { SCENES, type Scene } from "./mock.ts";
import { art } from "./render.ts";
import { cap, costHtml, esc } from "./text.ts";
import type { CardDef, Catalog, Domain } from "./types.ts";
import type { DeckList } from "./wasm/riftbound.inline.js";

export type Deck = DeckList & { id: string };
export type StartChoice = { decks: [string, string] } | { scene: Scene } | "resume";
const KEY = "riftbound.start";
const pick = { a: "", b: "", art: true };
try { Object.assign(pick, JSON.parse(localStorage.getItem(KEY) ?? "{}")); } catch { /* private mode */ }
const save = (): void => { try { localStorage.setItem(KEY, JSON.stringify(pick)); } catch { /* private mode */ } };
const doms = (d: Deck): Domain[] => d.runes.map(([n]) => n.split(" ")[0]!.toLowerCase() as Domain);
const short = (d: Deck): string => d.legend.split(",")[0]!;

/** A wall of legends. Pick who each side plays, read the list, start. */
export function startScreen(el: HTMLElement, cat: Catalog, decks: Deck[], ui: { showArt: boolean }, canResume: boolean, go: (c: StartChoice) => void): void {
  const byName = new Map([...cat.values()].map((c) => [c.name.toLowerCase(), c]));
  const card = (n: string): CardDef | undefined => byName.get(n.toLowerCase());
  const face = (d: Deck): CardDef | undefined => card(d.legend) ?? card(d.champion);
  const get = (id: string, other: number): Deck => decks.find((d) => d.id === id) ?? decks[other]!;
  pick.a = get(pick.a, 0).id;
  pick.b = get(pick.b, 1).id;
  let turn: "a" | "b" = "a";
  ui.showArt = pick.art;

  const draw = (): void => {
    const d = get(pick[turn], 0);
    const list = d.main.map(([name, count]) => ({ name, count, c: card(name) })).sort((x, y) => (x.c?.energy ?? 0) - (y.c?.energy ?? 0) || x.name.localeCompare(y.name));
    el.innerHTML = `<header class="start-head"><h1>Pick a legend</h1><p>Real tournament decks. Point at a card to read it.</p>
        <div class="who" role="group" aria-label="Who are you choosing for?"><button type="button" data-turn="a" aria-pressed="${turn === "a"}">For you</button><button type="button" data-turn="b" aria-pressed="${turn === "b"}">For the bot</button></div></header>
      <div class="wall">${decks.map((x) => {
        const f = face(x);
        return `<button type="button" class="portrait" data-deck="${esc(x.id)}" aria-pressed="${pick[turn] === x.id}"><span class="arch d-${doms(x)[0]}"><span class="sigil">${domainIcon(doms(x)[0]!)}</span>${f ? art(f, ui, "crop", 480) : ""}<span class="doms">${doms(x).map(domainIcon).join("")}</span></span>
          <span class="portrait-name">${esc(short(x))}</span><small>${esc([x.event?.split(", ").pop()?.replace(/ Showdown$/, ""), x.placement && `place ${x.placement}`].filter(Boolean).join(", "))}</small>
          ${pick.a === x.id ? `<i class="tab you">You</i>` : ""}${pick.b === x.id ? `<i class="tab opp">Bot</i>` : ""}</button>`; }).join("")}</div>
      <section class="list" aria-label="Deck list"><h2>${esc(d.legend)}</h2><p>${d.event ? `${esc(d.event)}. ` : ""}Battlefields: ${d.battlefields.map((b) => `<span data-card="${esc(card(b)?.id ?? "")}" tabindex="0">${esc(b)}</span>`).join(", ")}.</p>
        <ul>${list.map((x) => `<li${x.c ? ` data-card="${esc(x.c.id)}" tabindex="0"` : ""}><b>${x.count}</b>${esc(x.name)}${x.c ? costHtml(x.c) : ""}</li>`).join("")}</ul></section>
      <footer class="dock"><label><input type="checkbox" id="artOn" ${pick.art ? "checked" : ""}> Card art</label>
        <button type="button" data-ui="help">Rules for LoR players</button>
        <details><summary>Example boards</summary><div>${SCENES.map((s) => `<button type="button" data-scene="${s}">${cap(s)}</button>`).join("")}</div></details>
        ${canResume ? `<button type="button" id="resume">Continue last game</button>` : ""}
        <button type="button" class="act" id="go">${esc(short(get(pick.a, 0)))} against ${esc(short(get(pick.b, 1)))}: play</button></footer>
      <p class="legal">Twinfields was created under Riot Games' "Legal Jibber Jabber" policy using assets owned by Riot Games. Riot Games does not endorse or sponsor this project.</p>`;
  };
  draw();
  el.onchange = (e) => {
    const t = e.target as HTMLInputElement;
    if (t.id === "artOn") { pick.art = t.checked; ui.showArt = t.checked; draw(); save(); }
  };
  el.onclick = (e) => {
    const t = e.target as HTMLElement;
    const w = t.closest<HTMLElement>("[data-turn]")?.dataset.turn as "a" | "b" | undefined;
    if (w) { turn = w; return draw(); }
    const deck = t.closest<HTMLElement>("[data-deck]")?.dataset.deck;
    if (deck) { pick[turn] = deck; save(); return draw(); }
    const scene = t.closest<HTMLElement>("[data-scene]")?.dataset.scene as Scene | undefined;
    if (scene) return go({ scene });
    if (t.id === "resume") return go("resume");
    if (t.id === "go") { save(); go({ decks: [pick.a, pick.b] }); }
  };
}
