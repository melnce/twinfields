/** Translates the engine's own shapes (riftbound/engine/INTERFACE.md) into what the screen draws. */
import { cap } from "./text.ts";
import type { Action, ActionKind, BattlefieldView, CardRef, Catalog, ChainItem, Domain, GameEvent, GameView, Permanent, Phase, PlayerView, Seat } from "./types.ts";

export type Uid = number | string;
export interface ECard {
  uid: Uid; card: string; name: string; type: string; owner: Seat; controller: Seat; token?: boolean;
  might?: number; printedMight?: number; damage?: number; exhausted?: boolean; stunned?: boolean; buffs?: number; empowered?: boolean;
  role?: "attacker" | "defender" | null; keywords?: { name: string; value?: number }[]; attachments?: ECard[]; supported?: boolean;
}
export interface EPlayer {
  score: number; xp: number; legend: ECard; extraLegends?: ECard[]; champion: ECard | null; hand: ECard[] | null; handCount: number;
  deckCount: number; runeDeckCount: number; trash: ECard[]; banished: ECard[];
  runes: { uid: Uid; domain: string; exhausted: boolean }[]; pool: { energy: number; power: string[] }; base: ECard[]; scoredThisTurn: number[];
}
export interface EHidden { uid: Uid; controller: Seat; card: ECard | null }
export interface EBattlefield {
  card: ECard; owner: Seat; controller: Seat | null; contestedBy: Seat | null; units: ECard[]; gear: ECard[];
  facedown: EHidden[];
}
export interface EView {
  seat: Seat | null; turn: number; active: Seat; first: Seat; phase: string; toAct: Seat | null; victoryScore: number; winner: Seat | null;
  players: [EPlayer, EPlayer]; battlefields: EBattlefield[];
  chain: { chainId: number; uid: Uid | null; card: string; name: string; controller: Seat; kind: string; pending: boolean; targets: Uid[]; text: string }[];
  showdown: null | { bf: number; combat: boolean; focus: Seat; attacker: Seat | null; step: string };
}
export interface EAction {
  id: number; kind: string; label: string; uid?: Uid; ability?: number; dest?: string; cost?: { energy: number; power: string[] };
  value?: number; player?: Seat; manual?: boolean; card?: string; chainId?: number; unit?: Uid;
}
export interface EDecision { seat: Seat; kind: string; prompt: string; source: Uid | null; picked: Uid[]; min: number; max: number; cards: ECard[]; sourceName: string; actions: EAction[] }
export interface EEvent { type: string; [k: string]: unknown }
export interface EGame {
  view(seat: Seat | null): EView;
  decision(): EDecision | null;
  apply(id: number, seat?: Seat): EEvent[];
  botAction(seat: Seat, opts?: { level?: string; iterations?: number }): number;
  log?(): number[];
  free?(): void;
}

const cid = (c: string): string => c.toUpperCase();
const ref = (c: ECard): CardRef => ({ uid: String(c.uid), id: cid(c.card) });
function perm(c: ECard): Permanent {
  const kws = (c.keywords ?? []).map((k) => (k.value != null && k.value > 1 ? `${cap(k.name)} ${k.value}` : cap(k.name)));
  if (c.empowered) kws.unshift("Empowered");
  return {
    ...ref(c), owner: c.controller, exhausted: Boolean(c.exhausted), might: c.type === "unit" ? c.might : undefined, baseMight: c.printedMight,
    damage: c.damage ?? 0, stunned: c.stunned, buffed: (c.buffs ?? 0) > 0, keywords: kws, attached: (c.attachments ?? []).map(ref),
  };
}
const PHASE: Record<string, Phase> = {
  mulligan: "Mulligan", awaken: "Awaken", beginning: "Beginning", channel: "Channel", draw: "Draw", main: "Main", ending: "Ending", over: "Over",
};

export function toView(v: EView, d: EDecision | null, seat: Seat, names: [string, string]): GameView {
  const player = (p: EPlayer, i: number): PlayerView => ({
    name: names[i]!, score: p.score, xp: p.xp, legend: perm(p.legend), extraLegends: (p.extraLegends ?? []).map(perm), champion: p.champion ? ref(p.champion) : null, base: p.base.map(perm),
    runes: p.runes.map((r) => ({ uid: String(r.uid), domain: r.domain as Domain, exhausted: r.exhausted })),
    pool: p.pool, runeDeck: p.runeDeckCount, deck: p.deckCount, trash: p.trash.map(ref), banished: p.banished.map(ref),
    hand: (p.hand ?? []).map(ref), handCount: p.handCount,
  });
  const battlefields = v.battlefields.map((b, i): BattlefieldView => ({
    place: `bf${i}`, ...ref(b.card), controller: b.controller, contestedBy: b.contestedBy,
    units: [0, 1].map((s) => b.units.filter((u) => u.controller === s).map(perm)) as [Permanent[], Permanent[]],
    gear: b.gear.map(perm),
    facedown: b.facedown.map((f) => ({ owner: f.controller, uid: String(f.uid), id: f.card ? cid(f.card.card) : undefined })),
    scoredThisTurn: [v.players[0].scoredThisTurn.includes(i), v.players[1].scoredThisTurn.includes(i)],
  }));
  return {
    seat, turn: v.turn, active: v.active, phase: PHASE[v.phase] ?? "Main", acting: d?.seat ?? v.toAct, target: v.victoryScore,
    players: [player(v.players[0], 0), player(v.players[1], 1)], battlefields,
    chain: v.chain.map((c): ChainItem => ({ uid: `chain${c.chainId}`, id: cid(c.card), owner: c.controller, label: c.text || c.kind, targets: c.targets.map(String) })),
    showdown: v.showdown ? { battlefield: battlefields[v.showdown.bf]!.uid, attacker: v.showdown.attacker ?? v.showdown.focus, combat: v.showdown.combat, focus: v.showdown.focus } : null,
    decision: d && d.seat === seat ? { kind: d.kind, prompt: d.prompt, picked: d.picked.map(String), min: d.min, max: d.max, source: d.sourceName, cards: d.cards.map(ref) } : null,
    winner: v.winner,
  };
}

const KIND: Record<string, ActionKind> = {
  play: "play", playHidden: "play", move: "move", activate: "ability", hide: "hide", rune: "rune", pass: "pass", endTurn: "endTurn",
  pick: "pick", place: "pick", card: "pick", done: "done", cancel: "cancel",
};
export function toActions(d: EDecision | null, seat: Seat): Action[] {
  if (!d || d.seat !== seat) return [];
  return d.actions.map((a) => {
    const uid = a.chainId != null ? `chain${a.chainId}` : a.unit != null ? String(a.unit) : a.uid != null ? String(a.uid) : null;
    const where = uid ?? a.dest ?? null;
    const base = KIND[a.kind] ?? "option";
    // A pick without a place on screen, such as naming a card, becomes a button.
    const kind = base === "pick" && !where ? "option" : base;
    return { key: a.id, kind, label: a.label, source: base === "pick" ? null : uid, target: base === "pick" ? where : (a.dest ?? null), cost: a.cost, card: a.card && uid == null ? cid(a.card) : undefined };
  });
}

/** Events as sentences. Names come from every card seen so far, because a killed card has already left the view. */
export class Narrator {
  private names = new Map<string, string>();
  constructor(private cat: Catalog, private seat: Seat) {}
  learn(v: EView): void {
    const add = (c: ECard | null): void => { if (c) { this.names.set(String(c.uid), this.cat.get(cid(c.card))?.name ?? c.name); c.attachments?.forEach(add); } };
    for (const p of v.players) { add(p.legend); p.extraLegends?.forEach(add); add(p.champion); p.hand?.forEach(add); p.base.forEach(add); p.trash.forEach(add); p.banished.forEach(add); }
    for (const b of v.battlefields) { add(b.card); b.units.forEach(add); b.gear.forEach(add); b.facedown.forEach((f) => add(f.card)); }
    for (const c of v.chain) if (c.uid != null) this.names.set(String(c.uid), c.name);
  }
  tell(events: EEvent[], v: EView): GameEvent[] {
    this.learn(v);
    for (const e of events) if (e.uid != null && typeof e.card === "string") { const n = this.cat.get(cid(e.card))?.name; if (n) this.names.set(String(e.uid), n); }
    const n = (u: unknown): string => this.names.get(String(u)) ?? "a card";
    const you = (p: unknown): boolean => p === this.seat;
    const s = (p: unknown, mine: string, theirs: string): string => (you(p) ? `You ${mine}` : `Opponent ${theirs}`);
    const rune = (d: unknown): string => `${d === "order" ? "an" : "a"} ${cap(String(d))} rune`;
    const bf = (i: unknown): string => n(v.battlefields[Number(i)]?.card.uid);
    const place = (l: unknown): string => String(l).startsWith("bf") ? bf(String(l).slice(2)) : `${Number(String(l).slice(4)) === this.seat ? "your" : "the opponent's"} base`;
    const out: GameEvent[] = [];
    for (const e of events) {
      const seat = (typeof e.player === "number" ? e.player : null) as Seat | null;
      let t = "";
      switch (e.type) {
        case "turn": t = `Turn ${e.turn}: ${you(e.player) ? "yours" : "opponent's"}`; break;
        case "draw": t = e.card ? s(e.player, `draw ${n(e.uid)}`, `draws ${n(e.uid)}`) : s(e.player, "draw a card", "draws a card"); break;
        case "channel": t = s(e.player, `channel ${rune(e.domain)}`, `channels ${rune(e.domain)}`); break;
        case "play": t = s(e.player, `play ${n(e.uid)}`, `plays ${n(e.uid)}`); break;
        case "hide": t = s(e.player, `hide a card at ${place(e.dest)}`, `hides a card at ${place(e.dest)}`); break;
        case "ability": t = `${n(e.uid)}: ${e.triggered ? "its ability triggers" : "its ability is used"}`; break;
        case "legend": t = `${n(e.uid)} joins as a legend`; break;
        case "legendGone": t = `${n(e.uid)} is no longer a legend here`; break;
        case "counter": t = `${n(e.uid)} is countered`; break;
        case "move": t = e.how === "recall" ? `${n(e.uid)} is recalled to base` : `${n(e.uid)} moves to ${place(e.to)}`; break;
        case "showdown": t = e.combat ? "" : `Showdown at ${bf(e.bf)}`; break;
        case "combat": t = `Combat at ${bf(e.bf)}`; break;
        case "damage": t = `${n(e.uid)} takes ${e.amount} damage`; break;
        case "kill": t = `${n(e.uid)} is killed`; break;
        case "token": t = `${n(e.uid)} appears`; break;
        case "buff": t = `${n(e.uid)} is buffed (+1 Might)`; break;
        case "stun": t = `${n(e.uid)} is stunned`; break;
        case "attach": t = `${n(e.uid)} is attached to ${n(e.to)}`; break;
        case "might": t = `${n(e.uid)} gets ${Number(e.amount) > 0 ? "+" : ""}${e.amount} Might`; break;
        case "conquer": t = s(e.player, `conquer ${bf(e.bf)}`, `conquers ${bf(e.bf)}`); break;
        case "hold": t = s(e.player, `hold ${bf(e.bf)}`, `holds ${bf(e.bf)}`); break;
        case "score": t = s(e.player, `score ${e.amount}. You have ${e.total}`, `scores ${e.amount} and has ${e.total}`); break;
        case "xp": t = s(e.player, `gain ${e.amount} XP`, `gains ${e.amount} XP`); break;
        case "burnout": t = s(e.player, "ran out of cards", "ran out of cards"); break;
        case "gameOver": t = you(e.winner) ? "You win" : "Opponent wins"; break;
      }
      if (t) out.push({ text: t, seat, kind: e.type, card: typeof e.card === "string" ? cid(e.card) : undefined, uids: e.uid == null ? [] : [String(e.uid)] });
    }
    return out;
  }
}
