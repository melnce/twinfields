/** Example positions in the engine's shape, for working on the screen without the engine.
 *  Moves change the picture only. No rules are checked here. */
import type { EAction, ECard, EDecision, EEvent, EGame, EView } from "./engine.ts";
import type { Catalog, Seat } from "./types.ts";

export const SCENES = ["main", "combat", "target", "mulligan", "crowded", "over"] as const;
export type Scene = (typeof SCENES)[number];

export function mockGame(cat: Catalog, scene: Scene): EGame {
  const byName = new Map([...cat.values()].map((c) => [c.name.toLowerCase(), c]));
  let n = 1;
  const card = (name: string, owner: Seat, x: Partial<ECard> = {}): ECard => {
    const c = byName.get(name.toLowerCase());
    if (!c) throw new Error(`mock card missing: ${name}`);
    return { uid: n++, card: c.id, name: c.name, type: c.type, owner, controller: owner, might: c.might ?? undefined, printedMight: c.might ?? undefined, damage: 0, exhausted: false, keywords: [], ...x };
  };
  const runes = (spec: string): { uid: number; domain: string; exhausted: boolean }[] =>
    [...spec].map((l) => ({ uid: n++, domain: l.toLowerCase() === "b" ? "body" : l.toLowerCase() === "o" ? "order" : "fury", exhausted: l === l.toLowerCase() }));
  const big = scene === "crowded";
  const v: EView = {
    seat: 0, turn: 7, active: 0, first: 0, phase: "main", toAct: 0, victoryScore: 8, winner: null,
    players: [
      { score: 4, xp: 0, legend: card("Sett, The Boss", 0), champion: card("Sett, Kingpin", 0),
        hand: ["Punch First", "Showstopper", "First Mate", "Call to Glory", "Pit Rookie", ...(big ? ["Trifarian Captain", "Pillaged Armory", "Fiora, Victorious", "First Mate"] : [])].map((x) => card(x, 0)),
        handCount: 5, deckCount: 24, runeDeckCount: 5, trash: [card("Irresistible Faefolk", 0), card("Punch First", 0)], banished: [],
        runes: runes("BBBOOob"), pool: { energy: 0, power: [] }, base: [card("Pit Rookie", 0), card("Trifarian Captain", 0, { exhausted: true })], scoredThisTurn: [] },
      { score: 5, xp: 0, legend: card("Rek'Sai, Void Burrower", 1, { exhausted: true }), champion: null, hand: null, handCount: 4, deckCount: 22, runeDeckCount: 6, trash: [card("First Mate", 1)], banished: [],
        runes: runes("FFFfoO"), pool: { energy: 0, power: [] }, base: [card("First Mate", 1)], scoredThisTurn: [] },
    ],
    battlefields: [
      { card: card("Trifarian War Camp", 0), owner: 0, controller: 0, contestedBy: null, units: [card("Fiora, Victorious", 0, { might: 6, buffs: 1, keywords: [{ name: "Deflect" }, { name: "Ganking" }, { name: "Shield" }] })], gear: [], facedown: [] },
      { card: card("Monastery of Hirana", 1), owner: 1, controller: 1, contestedBy: null, units: [card("Pit Rookie", 1, { might: 3, buffs: 1 }), card("Trifarian Captain", 1, { exhausted: true })], gear: [], facedown: [{ uid: n++, controller: 1, card: null }] },
    ],
    chain: [], showdown: null,
  };
  if (big) {
    for (let i = 0; i < 4; i++) { v.battlefields[1]!.units.push(card("First Mate", 1), card("Pit Rookie", 0)); v.players[0].base.push(card("Pit Rookie", 0)); }
    v.players[0].runes = runes("BBBBBBOOOOob"); v.players[0].handCount = 9;
  }
  if (scene === "combat" || scene === "target") {
    v.battlefields[1]!.units.push(card("Sett, Kingpin", 0, { exhausted: true, might: 6, role: "attacker", keywords: [{ name: "Tank" }] }));
    v.battlefields[1]!.contestedBy = 0; v.players[0].champion = null;
    v.showdown = { bf: 1, combat: true, focus: 0, attacker: 0, step: "showdown" };
  }
  if (scene === "combat") v.chain = [{ chainId: n++, uid: n++, card: "OGN-207", name: "Call to Glory", controller: 1, kind: "spell", pending: false, targets: [v.battlefields[1]!.units[0]!.uid], text: "Pit Rookie gets +3 Might this turn" }];
  if (scene === "over") { v.phase = "over"; v.winner = 0; v.players[0].score = 8; v.toAct = null; }
  if (scene === "mulligan") {
    v.turn = 1; v.phase = "mulligan"; v.players[0].hand!.pop(); v.players[0].handCount = 4;
    for (const p of v.players) { p.score = 0; p.base = []; p.runes = []; p.trash = []; p.runeDeckCount = 12; p.legend.exhausted = false; }
    for (const b of v.battlefields) { b.units = []; b.controller = null; b.facedown = []; }
  }
  const picked: number[] = [];
  let pending = scene === "target";

  function decision(): EDecision | null {
    if (v.winner != null) return null;
    let id = 0;
    const me = v.players[0];
    const d = (kind: string, prompt: string, actions: Omit<EAction, "id">[], x: Partial<EDecision> = {}): EDecision => ({ seat: 0, kind, prompt, source: null, picked: [...picked], min: 0, max: 1, cards: [], sourceName: "", ...x, actions: actions.map((a) => ({ id: id++, ...a })) });
    if (v.phase === "mulligan") return d("mulligan", "Choose up to 2 cards to replace", [...(picked.length < 2 ? me.hand!.filter((c) => !picked.includes(Number(c.uid))).map((c) => ({ kind: "pick", label: c.name, uid: c.uid })) : []), { kind: "done", label: picked.length ? `Replace ${picked.length}` : "Keep all" }], { max: 2, cards: me.hand! });
    if (pending) return d("target", "Choose a unit for Punch First: it gets +5 Might this turn", [...v.battlefields.flatMap((b) => b.units), ...me.base].map((u) => ({ kind: "pick", label: u.name, uid: u.uid })).concat([{ kind: "cancel", label: "Take it back" } as never]));
    const ready = me.runes.filter((r) => !r.exhausted).length;
    const acts: Omit<EAction, "id">[] = [];
    const react = v.showdown || v.chain.length;
    for (const c of [...me.hand!, ...(me.champion ? [me.champion] : [])]) {
      const def = cat.get(c.card)!;
      const ok = !react || (v.chain.length ? /\[Reaction\]/ : /\[(Re)?[Aa]ction\]/).test(def.text);
      if (ok && (def.energy ?? 0) <= ready) acts.push({ kind: "play", label: `Play ${c.name}`, uid: c.uid, cost: { energy: def.energy ?? 0, power: def.power } });
    }
    if (react) return d(v.chain.length ? "priority" : "focus", "Act or pass", [...acts, { kind: "pass", label: "Pass" }]);
    for (const u of me.base) if (u.type === "unit" && !u.exhausted) for (const dest of ["bf0", "bf1"]) acts.push({ kind: "move", label: `Move ${u.name}`, uid: u.uid, dest });
    for (const b of v.battlefields) for (const u of b.units) if (u.controller === 0 && !u.exhausted) acts.push({ kind: "move", label: `Move ${u.name} to base`, uid: u.uid, dest: "base0" });
    return d("main", "Your turn", [...acts, { kind: "endTurn", label: "End turn" }]);
  }
  function apply(id: number): EEvent[] {
    const a = decision()!.actions.find((x) => x.id === id)!;
    const me = v.players[0];
    if (v.phase === "mulligan") { if (a.kind === "pick") picked.push(Number(a.uid)); else { v.phase = "main"; picked.length = 0; me.runes = runes("BO"); } return []; }
    if (pending) { pending = false; const u = [...v.battlefields.flatMap((b) => b.units), ...me.base].find((x) => x.uid === a.uid); if (u) u.might = (u.might ?? 0) + 5; return u ? [{ type: "might", uid: u.uid, amount: 5 }] : []; }
    if (a.kind === "play") {
      const c = [...me.hand!, me.champion].find((x) => x?.uid === a.uid)!;
      me.hand = me.hand!.filter((x) => x !== c); me.handCount = me.hand.length; if (me.champion === c) me.champion = null;
      let pay = a.cost!.energy; for (const r of me.runes) if (!r.exhausted && pay-- > 0) r.exhausted = true;
      if (c.type === "spell") me.trash.push(c); else me.base.push({ ...c, exhausted: c.type === "unit" });
      return [{ type: "play", player: 0, uid: c.uid, card: c.card }];
    }
    if (a.kind === "move") {
      const all = [me.base, ...v.battlefields.map((b) => b.units)];
      let u: ECard | undefined;
      for (const l of all) { const i = l.findIndex((x) => x.uid === a.uid); if (i >= 0) u = l.splice(i, 1)[0]; }
      u!.exhausted = true;
      (a.dest === "base0" ? me.base : v.battlefields[Number(a.dest!.slice(2))]!.units).push(u!);
      return [{ type: "move", uid: u!.uid, to: a.dest, how: "move" }];
    }
    if (v.chain.length) { v.chain = []; return [{ type: "pass", player: 0 }]; }
    if (v.showdown) { v.showdown = null; return [{ type: "pass", player: 0 }]; }
    v.turn += 2; [...me.base, ...me.runes, ...v.battlefields.flatMap((b) => b.units)].forEach((x) => { x.exhausted = false; });
    return [{ type: "turn", player: 0, turn: v.turn }];
  }
  return { view: () => structuredClone(v), decision, apply, botAction: () => 0 };
}
