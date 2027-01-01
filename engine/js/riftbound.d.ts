// Types for the Riftbound engine. Explanations are in docs/INTERFACE.md.
export type Seat = 0 | 1;
export type Uid = number;
export type Loc = "base0" | "base1" | "bf0" | "bf1" | "bf2";
export type Cost = { energy: number; power: string[] };
export type DeckList = { id?: string; name?: string; legend: string; champion: string; battlefields: string[]; runes: [string, number][]; main: [string, number][]; side?: [string, number][]; /** Up to 3 more legends for Neeko, Blending In. */ extra?: string[]; source?: string; event?: string; placement?: string };
export type CardInfo = { id: string; name: string; type: string; champion: boolean; signature: boolean; token: boolean; domains: string[]; cost: Cost; might: number | null; mightBonus: number; tags: string[]; text: string; effectText: string; banned: boolean; supported: boolean };
export type Card = {
  uid: Uid; card: string; name: string; type: "unit" | "gear" | "spell" | "legend" | "battlefield" | "rune"; owner: Seat; controller: number; token: boolean; supported: boolean;
  might?: number; printedMight?: number; damage?: number; exhausted?: boolean; stunned?: boolean; buffs?: number; empowered?: boolean; empowerCount?: number; role?: "attacker" | "defender" | null;
  keywords?: { name: string; value?: number }[]; attachments?: Card[];
};
export type Action = {
  id: number; kind: "play" | "hide" | "playHidden" | "move" | "activate" | "rune" | "pass" | "endTurn" | "pick" | "place" | "mode" | "yes" | "no" | "number" | "done" | "cancel" | "card" | "player";
  label: string; uid?: Uid; chainId?: number; unit?: Uid; ability?: number; dest?: Loc; cost?: Cost; value?: number; player?: Seat; card?: string; manual?: true; how?: "exhaust" | "recycle";
};
export type Decision = {
  seat: Seat; kind: "main" | "priority" | "focus" | "mulligan" | "moveMore" | "target" | "location" | "mode" | "payOptional" | "yesNo" | "assignDamage" | "order" | "number" | "chooseCard" | "chooseBattlefield" | "choosePlayer" | "name";
  prompt: string; source: Uid | null; sourceName: string; picked: Uid[]; min: number; max: number; cards: Card[]; actions: Action[];
};
export type PlayerView = {
  score: number; xp: number; legend: Card | null; /** Added by Neeko while it is on the board. */ extraLegends: Card[]; champion: Card | null; hand: Card[] | null; handCount: number; deckCount: number; runeDeckCount: number; trash: Card[]; banished: Card[];
  runes: { uid: Uid; domain: string; exhausted: boolean }[]; pool: { energy: number; power: string[] }; base: Card[]; scoredThisTurn: number[];
};
export type BattlefieldView = { card: Card; owner: Seat; controller: Seat | null; contestedBy: Seat | null; units: Card[]; gear: Card[]; facedown: { uid: Uid; controller: Seat; card: Card | null }[] };
export type ChainItem = { chainId: number; uid: Uid; card: string; name: string; controller: Seat; kind: "spell" | "unit" | "gear" | "activated" | "triggered"; pending: boolean; targets: Uid[]; text: string };
export type View = {
  seat: Seat | null; turn: number; active: Seat; first: Seat; phase: "mulligan" | "awaken" | "beginning" | "channel" | "draw" | "main" | "ending" | "over"; toAct: Seat | null; victoryScore: number; winner: Seat | null; winReason: string;
  players: [PlayerView, PlayerView]; battlefields: BattlefieldView[]; chain: ChainItem[]; showdown: null | { bf: number; combat: boolean; focus: Seat; attacker: Seat | null; step: "showdown" | "damage" | "resolution" };
};
export type GameEvent = { type: string; [field: string]: unknown };
export interface Game {
  start(seat?: Seat | null): GameEvent[]; view(seat?: Seat | null): View; decision(): Decision | null; legalActions(seat: Seat): Action[]; apply(id: number, seat?: Seat | null): GameEvent[];
  botAction(seat?: Seat, options?: { level?: "random" | "greedy" | "search" | "plan"; iterations?: number }): number; log(): number[]; clone(): Game; free(): void;
}
export type Setup = { seed?: number; decks: [string | DeckList, string | DeckList]; first?: Seat | null };
export interface Engine { cards(): CardInfo[]; decks(): (DeckList & { id: string })[]; newGame(setup: Setup): Game; replay(setup: Setup & { log: number[] }): Game }
export function load(src?: string | URL | ArrayBuffer | ArrayBufferView): Promise<Engine>;
