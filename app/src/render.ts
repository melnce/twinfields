import { FOCUS } from "./focus.ts";
import { domainIcon } from "./icons.ts";
import { termsIn } from "./glossary.ts";
import { cap, cardText, costHtml, costWords, esc, powerIcon, type CostNow } from "./text.ts";
import type { Action, BattlefieldView, CardDef, Catalog, GameEvent, GameView, Permanent, PlayerView, Seat } from "./types.ts";

export interface UiState {
  selected: string[];
  /** uids and places the player can click next. */
  live: Set<string>;
  targets: Set<string>;
  actions: Action[];
  log: GameEvent[];
  thinking: boolean;
  showArt: boolean;
}
const failedArt = new Set<string>();
export const markArtFailed = (id: string): void => void failedArt.add(id);

const unknown = (id: string): CardDef => ({
  id, name: id, type: "unit", domains: [], energy: null, power: [], might: null, text: "", image: null, tags: [],
});
export const def = (cat: Catalog, id: string): CardDef => cat.get(id) ?? unknown(id);

/** Small square pictures load fast; the full card is fetched only for the preview. */
function sized(url: string, w: number): string {
  return url.includes("cmsassets.rgpub.io") ? `${url.split("?")[0]}?auto=format&fit=max&q=80&w=${w}` : url;
}
const CARD = [744, 1039] as const;
const WIDE = [1039, 744] as const;
/** The part of an upright card to show, as an SVG viewBox. Frame, cost, Might, type tag and rules text stay outside. */
const FIELD = "47 153 945 338";
const LEGEND = "149 21 491 624";
const VEX = "149 130 491 535"; // UNL-193: a large hat, with the face far down.
const between = (lo: number, v: number, hi: number): number => Math.max(lo, Math.min(hi, v));
/** A portrait window around the card's focus point, moved as little as needed to stay inside the painting. */
function portrait(c: CardDef): string {
  const [w, h] = [417, 340];
  const [fx, fy] = FOCUS[c.id] ?? (c.type === "gear" ? [354, 300] : [350, 222]);
  const x = between(45, fx - w / 2, 700 - w);
  // Cost and Might sit in the upper corners, so a window that reaches under them has to start lower.
  const top = x < 138 || x + w > 560 ? 130 : 52;
  return `${x} ${between(top, fy - h / 2, 535 - h)} ${w} ${h}`;
}
/** Some battlefield files are stored as an upright sheet, with the card lying on its left side. */
const sideways = (c: CardDef): boolean => c.type === "battlefield" && /-744x1039\.\w+(\?|$)/.test(c.image ?? "");

function picture(c: CardDef, mode: "crop" | "full", w: number, viewBox: string, fit: string): string {
  const [iw, ih] = c.type === "battlefield" && !sideways(c) ? WIDE : CARD;
  return `<svg class="art art-${mode}" viewBox="${viewBox}" preserveAspectRatio="${fit}" aria-hidden="true"><image href="${esc(sized(c.image!, w))}" width="${iw}" height="${ih}" preserveAspectRatio="xMidYMid slice"${sideways(c) ? ` transform="translate(${WIDE[0]} 0) rotate(90)"` : ""} data-art="${esc(c.id)}"/></svg>`;
}

/** "crop" fills its box with the painting alone. "full" is the whole card, always upright. */
export function art(c: CardDef, ui: { showArt: boolean }, mode: "crop" | "full", w = 360): string {
  if (!c.image || !ui.showArt || failedArt.has(c.id)) return "";
  if (mode === "crop") {
    if (c.type === "battlefield") return picture(c, mode, w, FIELD, "xMidYMid slice");
    if (c.type === "legend") return picture(c, mode, w, c.id === "UNL-193" ? VEX : LEGEND, "xMidYMin slice");
    return picture(c, mode, w, portrait(c), "xMidYMid slice");
  }
  if (sideways(c)) return picture(c, mode, w, `0 0 ${WIDE.join(" ")}`, "xMidYMid meet");
  return `<img class="art art-${mode}" src="${esc(sized(c.image, w))}" alt="" decoding="async" draggable="false" data-art="${esc(c.id)}">`;
}
/** The picture slot of a portrait: a domain sign, and the painting over it once it has loaded. */
const pic = (c: CardDef, ui: { showArt: boolean }): string =>
  `<span class="pic"><span class="sigil">${c.domains.length ? domainIcon(c.domains[0]!) : `<b>${esc(c.name.charAt(0))}</b>`}</span>${art(c, ui, "crop")}</span>`;
export const domClass = (c: CardDef): string => (c.domains.length ? `d-${c.domains[0]}` : "d-none");
const who = (view: GameView, s: Seat): "you" | "opp" => (s === view.seat ? "you" : "opp");
const stateClass = (uid: string, ui: UiState): string =>
  [ui.selected.includes(uid) ? "selected" : "", ui.targets.has(uid) ? "target" : "", ui.live.has(uid) ? "live" : ""].join(" ");

/** A full card, for the hand, preview, mulligan and trash. Falls back to a drawn card without a picture. */
export function cardFace(c: CardDef, ui: { showArt: boolean }, opts: { cost?: CostNow | null; w?: number } = {}): string {
  const img = art(c, ui, "full", opts.w ?? 360);
  const drawn = `<span class="drawn">
      <span class="drawn-top">${costHtml(c, opts.cost)}${c.might != null ? `<span class="mt">${c.might}</span>` : ""}</span>
      <span class="drawn-name">${esc(c.name)}</span>
      <span class="drawn-type">${c.domains.map(domainIcon).join("")}${esc(cap([c.supertype, c.type].filter(Boolean).join(" ")))}</span>
      <span class="drawn-text">${cardText(c.text)}</span>
    </span>`;
  const changed = opts.cost != null && c.energy != null && opts.cost.energy !== c.energy;
  return `${drawn}${img}${img && changed ? `<span class="cost-now">${costHtml(c, opts.cost)}</span>` : ""}`;
}

export function permanentHtml(view: GameView, cat: Catalog, ui: UiState, p: Permanent, extra = ""): string {
  const c = def(cat, p.id);
  const might = p.might ?? c.might;
  const base = p.baseMight ?? c.might;
  const cls = might != null && base != null ? (might > base ? "up" : might < base ? "down" : "") : "";
  const dmg = p.damage ?? 0;
  const side = who(view, p.owner);
  const label = [
    side === "you" ? "Your" : "Opponent's", c.name, might != null ? `${might} Might` : cap(c.type), dmg ? `${dmg} damage` : "",
    p.exhausted ? "exhausted" : "ready", p.stunned ? "stunned" : "", ...(p.keywords ?? []),
  ].filter(Boolean).join(", ");
  const words = [p.stunned ? "Stunned" : "", ...(p.keywords ?? [])].filter(Boolean).slice(0, 3);
  return `<button type="button" class="perm ${c.type} ${side} ${domClass(c)} ${p.exhausted ? "exhausted" : ""} ${stateClass(p.uid, ui)} ${extra}"
      data-uid="${esc(p.uid)}" data-card="${esc(p.id)}" aria-label="${esc(label)}">
      ${pic(c, ui)}
      ${words.length ? `<span class="words">${words.map((w) => `<i${w === "Stunned" ? ` class="stun"` : ""}>${esc(w)}</i>`).join("")}</span>` : ""}
      ${dmg ? `<span class="wound" title="Damage">−${dmg}</span>` : ""}
      ${p.buffed ? `<span class="buffed" title="Buffed: +1 Might">+1</span>` : ""}
      ${p.attached?.length ? `<span class="worn">${p.attached.map((a) => `<i data-card="${esc(a.id)}" title="${esc(def(cat, a.id).name)}">${art(def(cat, a.id), ui, "crop", 120)}</i>`).join("")}</span>` : ""}
      <span class="plate">${might != null ? `<b class="mt ${cls}">${might}</b>` : ""}<span class="pname">${esc(c.name.split(",")[0]!)}</span></span>
    </button>`;
}

const sum = (ps: Permanent[]): number => ps.reduce((n, p) => n + (p.stunned ? 0 : (p.might ?? 0)), 0);

function bfStatus(view: GameView, b: BattlefieldView): string {
  const me = view.seat;
  const sd = view.showdown?.battlefield === b.uid ? view.showdown : null;
  if (sd) return sd.combat ? (sd.attacker === me ? "Combat: you attack" : "Combat: you defend") : sd.attacker === me ? "You are taking this" : "Opponent is taking this";
  if (b.controller === me) return "Yours: +1 point at the start of your turn";
  if (b.controller != null) return "Theirs: +1 point at the start of their turn";
  return "Free to take";
}

function battlefieldHtml(view: GameView, cat: Catalog, ui: UiState, b: BattlefieldView): string {
  const c = def(cat, b.id);
  const me = view.seat;
  const opp = (1 - me) as Seat;
  const ctl = b.controller == null ? "free" : who(view, b.controller);
  const sd = view.showdown?.battlefield === b.uid;
  const line = (s: Seat): string => {
    const hidden = b.facedown.filter((f) => f.owner === s);
    return `<div class="line ${who(view, s)}" style="--n:${b.units[s].length + hidden.length}">${b.units[s].map((u) => permanentHtml(view, cat, ui, u)).join("")}${hidden.map((f) =>
      `<button type="button" class="perm facedown ${who(view, s)} ${stateClass(f.uid, ui)}" data-uid="${esc(f.uid)}"${f.id ? ` data-card="${esc(f.id)}"` : ""} aria-label="${s === me ? "Your" : "Opponent's"} hidden card"><span class="pic"></span><span class="plate"><span class="pname">Hidden</span></span></button>`).join("")}</div>`;
  };
  return `<section class="field ${b.place} ${ctl} ${sd ? "fighting" : ""} ${stateClass(b.place, ui)}" data-place="${b.place}" aria-label="Battlefield ${esc(c.name)}. ${bfStatus(view, b)}">
      <div class="scene">${art(c, ui, "crop", 1039)}</div>
      ${line(opp)}
      <div class="ribbon" data-card="${esc(b.id)}" data-uid="${esc(b.uid)}">
        <b class="sum opp" title="Opponent's Might here">${sum(b.units[opp])}</b>
        <span class="ribbon-copy"><span class="ribbon-name">${esc(c.name)}</span><span class="ribbon-text">${cardText(c.text)}</span><span class="ribbon-state">${bfStatus(view, b)}</span></span>
        <b class="sum you" title="Your Might here">${sum(b.units[me])}</b>
      </div>
      ${line(me)}
      ${b.gear.length ? `<div class="field-gear">${b.gear.map((g) => permanentHtml(view, cat, ui, g, "small")).join("")}</div>` : ""}
    </section>`;
}

function runesHtml(p: PlayerView, ui: UiState): string {
  const ready = p.runes.filter((r) => !r.exhausted).length;
  const pool = `${p.pool.energy ? `<span class="en">${p.pool.energy}</span>` : ""}${p.pool.power.map(powerIcon).join("")}`;
  return `<div class="runes" aria-label="${ready} of ${p.runes.length} runes ready">
      <span class="rune-count"><b>${ready}</b> of ${p.runes.length} runes ready${pool ? `<span class="pool" title="Paid but not spent yet">${pool}</span>` : ""}</span>
      <span class="rune-row">${[...p.runes].sort((a, b) => a.domain.localeCompare(b.domain)).map((r) =>
        `<button type="button" class="rune ${r.exhausted ? "spent" : ""} ${stateClass(r.uid, ui)}" data-uid="${esc(r.uid)}" aria-label="${cap(r.domain)} rune, ${r.exhausted ? "exhausted" : "ready"}">${domainIcon(r.domain)}</button>`).join("")}</span>
    </div>`;
}

/** One player's home ground: legend, chosen champion, base, and runes, in one row. */
function homeHtml(view: GameView, cat: Catalog, ui: UiState, s: Seat): string {
  const p = view.players[s];
  const side = who(view, s);
  const place = `base${s}`;
  const own = side === "you" ? "Your" : "Opponent's";
  const champ = p.champion ? def(cat, p.champion.id) : null;
  return `<section class="home ${side}">
      ${[p.legend, ...p.extraLegends].map((l) => {
        const c = def(cat, l.id);
        return `<button type="button" class="leader legend ${side} ${domClass(c)} ${l.exhausted ? "exhausted" : ""} ${stateClass(l.uid, ui)}" data-uid="${esc(l.uid)}" data-card="${esc(l.id)}" aria-label="${own} legend: ${esc(c.name)}${l.exhausted ? ", exhausted" : ""}">
        ${pic(c, ui)}<span class="plate"><span class="pname">${esc(c.name.split(",")[0]!)}</span><small>Legend</small></span></button>`;
      }).join("")}
      ${champ && p.champion ? `<button type="button" class="leader champ ${side} ${domClass(champ)} ${stateClass(p.champion.uid, ui)}" data-uid="${esc(p.champion.uid)}" data-card="${esc(p.champion.id)}" aria-label="${own} chosen champion, not played yet: ${esc(champ.name)}, ${costWords(champ)}">
        ${pic(champ, ui)}${costHtml(champ)}<span class="plate"><span class="pname">${esc(champ.name.split(",")[0]!)}</span><small>Champion</small></span></button>` : ""}
      <div class="base ${side} ${stateClass(place, ui)}" data-place="${place}" aria-label="${own} base">
        <span class="base-name">${side === "you" ? "Your base" : "Their base"}</span>
        <div class="line ${side}" style="--n:${p.base.length}">${p.base.map((u) => permanentHtml(view, cat, ui, u)).join("") || (side === "you" ? `<span class="note">Units you play arrive here, exhausted</span>` : "")}</div>
      </div>
      <div class="stores">${runesHtml(p, ui)}
        <span class="counts"><span title="Cards in hand">Hand <b>${p.handCount}</b></span><span title="Cards left in the main deck">Deck <b>${p.deck}</b></span>
          <button type="button" data-ui="trash" data-seat="${s}" title="Look through the trash">Trash <b>${p.trash.length}</b></button>${p.xp ? `<span title="Experience">XP <b>${p.xp}</b></span>` : ""}</span>
      </div>
    </section>`;
}

function handHtml(view: GameView, cat: Catalog, ui: UiState): string {
  const p = view.players[view.seat];
  const mid = (p.hand.length - 1) / 2;
  return `<div class="hand" style="--n:${p.hand.length}" aria-label="Your hand">${p.hand.map((h, i) => {
    const c = def(cat, h.id);
    const cost = ui.actions.find((a) => a.kind === "play" && a.source === h.uid)?.cost;
    return `<button type="button" class="card ${domClass(c)} ${stateClass(h.uid, ui)}" style="--o:${i - mid}" data-uid="${esc(h.uid)}" data-card="${esc(h.id)}" aria-label="${esc(c.name)}, ${costWords(c, cost)}${ui.live.has(h.uid) ? ", playable" : ""}">${cardFace(c, ui, { cost })}</button>`;
  }).join("")}</div>`;
}

export function scoreHtml(view: GameView, s: Seat): string {
  const p = view.players[s];
  const stones = Array.from({ length: view.target }, (_, i) => `<i class="${i < p.score ? "on" : ""} ${i === view.target - 1 ? "last" : ""}"></i>`).join("");
  return `<div class="score ${who(view, s)}" aria-label="${esc(p.name)}: ${p.score} of ${view.target} points" title="First to ${view.target} points wins. The last one can't come from taking a single battlefield.">
    <b>${p.score}</b><span><small>${esc(p.name)}</small><span class="stones">${stones}</span></span></div>`;
}

export function tableHtml(view: GameView, cat: Catalog, ui: UiState): string {
  return `${homeHtml(view, cat, ui, (1 - view.seat) as Seat)}${view.battlefields.map((b) => battlefieldHtml(view, cat, ui, b)).join("")}${homeHtml(view, cat, ui, view.seat)}${handHtml(view, cat, ui)}`;
}

export function phaseHtml(view: GameView): string {
  const mine = view.active === view.seat;
  return `<b class="${mine ? "you" : "opp"}">Turn ${view.turn}, ${mine ? "yours" : "opponent's"}</b>${view.phase === "Over" ? "" : `<span>${view.phase} phase</span>`}`;
}

/** One or two sentences on what the player can do right now. */
export function guide(view: GameView, cat: Catalog, ui: UiState): { title: string; text: string } {
  const me = view.seat;
  if (view.winner != null) return { title: view.winner === me ? "You won" : "You lost", text: `${view.players[me].score} to ${view.players[1 - me]!.score} points.` };
  if (view.phase === "Mulligan" && view.acting === me) return { title: "Your opening hand", text: "Click up to 2 cards you want to replace. Cheap units you can play early are good to keep." };
  if (ui.thinking || (view.acting != null && view.acting !== me)) return { title: "Opponent is acting", text: matchMedia("(hover: none)").matches ? "Hold a card to read it." : "Point at any card to read it." };
  if (view.decision && !["main", "priority", "focus"].includes(view.decision.kind)) {
    const d = view.decision;
    return { title: d.prompt, text: d.max > 1 ? `${d.picked.length} of up to ${d.max} chosen.` : ui.targets.size ? "Click something outlined in green." : "" };
  }
  if (ui.selected.length) {
    const n = ui.selected.length;
    return { title: n > 1 ? `${n} units selected` : def(cat, findCard(view, ui.selected[0]!) ?? "").name, text: ui.targets.size ? "Click a green place or card." : "Choose what to do with it." };
  }
  if (view.chain.length) return { title: "Answer or let it happen", text: "Only Reactions can be played now. Passing lets the top card resolve." };
  if (view.showdown) {
    const b = view.battlefields.find((x) => x.uid === view.showdown!.battlefield);
    const mine = b ? sum(b.units[me]) : 0;
    const theirs = b ? sum(b.units[(1 - me) as Seat]) : 0;
    return view.showdown.combat
      ? { title: `Combat: your ${mine} Might against ${theirs}`, text: "Play an Action or Reaction, or pass. When both players pass, all units there deal damage at the same time." }
      : { title: "Showdown", text: "Play an Action or Reaction, or pass. When both players pass, the units there take the battlefield." };
  }
  const plays = new Set(ui.actions.filter((a) => a.kind === "play").map((a) => a.source)).size;
  const moves = new Set(ui.actions.filter((a) => a.kind === "move").map((a) => a.source)).size;
  const bits = [plays ? `${plays} ${plays === 1 ? "card" : "cards"} you can pay for` : "", moves ? `${moves} ${moves === 1 ? "unit" : "units"} ready to move` : ""].filter(Boolean);
  return { title: "Your main phase", text: bits.length ? `You have ${bits.join(" and ")}. They are outlined in green.` : "Nothing left to do. End your turn." };
}

export function findCard(view: GameView, uid: string): string | undefined {
  for (const p of view.players) {
    for (const x of [p.legend, ...p.extraLegends, p.champion, ...p.base, ...p.hand, ...p.trash, ...p.banished]) if (x?.uid === uid) return x.id;
  }
  for (const b of view.battlefields) {
    if (b.uid === uid) return b.id;
    for (const x of [...b.units[0], ...b.units[1], ...b.gear, ...b.facedown]) if (x.uid === uid) return x.id;
  }
  return view.chain.find((c) => c.uid === uid)?.id;
}

export function chainHtml(view: GameView, cat: Catalog, ui: UiState): string {
  if (!view.chain.length) return "";
  return `<h3>Chain <small>top resolves first</small></h3><ol class="chain">${[...view.chain].reverse().map((i) => {
    const c = def(cat, i.id);
    return `<li class="${who(view, i.owner)} ${stateClass(i.uid, ui)}" data-uid="${esc(i.uid)}" data-card="${esc(i.id)}"><span class="pic">${art(c, ui, "crop", 160)}</span><span><b>${esc(c.name)}</b>${cardText(i.label)}</span></li>`;
  }).join("")}</ol>`;
}

export function logHtml(view: GameView, log: GameEvent[]): string {
  return log.slice(-60).map((e) => `<li class="${e.seat == null ? "" : who(view, e.seat)} ev-${esc(e.kind)}">${esc(e.text)}</li>`).join("");
}

export function tipHtml(cat: Catalog, id: string, ui: { showArt: boolean }, perm?: Permanent): string {
  const c = def(cat, id);
  const img = art(c, ui, "full", 744);
  const terms = termsIn(`${c.text} ${(perm?.keywords ?? []).map((k) => `[${k}]`).join(" ")}`);
  const facts = [costWords(c), c.might != null ? `${perm?.might ?? c.might} Might${perm?.might != null && perm.might !== c.might ? ` (printed ${c.might})` : ""}` : "", perm?.damage ? `${perm.damage} damage` : ""].filter(Boolean).join(" · ");
  return `${img ? `<div class="tip-card ${c.type === "battlefield" ? "wide" : ""}">${img}</div>` : ""}
    <div class="tip-copy"><h4>${esc(c.name)}</h4><p class="tip-type">${c.domains.map(domainIcon).join("")} ${esc(cap([c.supertype, c.type].filter(Boolean).join(" ")))}${facts ? ` · ${facts}` : ""}</p>
    ${c.text ? `<p class="tip-text">${cardText(c.text)}</p>` : ""}
    ${terms.length ? `<dl>${terms.map((t) => `<dt>${esc(t.name)}</dt><dd>${esc(t.text)}${t.lor ? ` <em>${esc(t.lor)}</em>` : ""}</dd>`).join("")}</dl>` : ""}</div>`;
}
