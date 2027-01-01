/** What the play screen needs to draw. Engine output is translated into this in driver files,
 *  so the engine can change its own shapes without touching the rendering. */
export type Seat = 0 | 1;
export const DOMAINS = ["fury", "calm", "mind", "body", "chaos", "order"] as const;
export type Domain = (typeof DOMAINS)[number];

export interface CardDef {
  id: string;
  name: string;
  type: "unit" | "spell" | "gear" | "battlefield" | "legend" | "rune" | "token";
  supertype?: string | null;
  domains: Domain[];
  energy: number | null;
  /** One entry per Power: a domain, "any", or "a/b" for either. */
  power: string[];
  might: number | null;
  text: string;
  image: string | null;
  tags: string[];
}
export type Catalog = Map<string, CardDef>;

export interface CardRef { uid: string; id: string }
export interface HandCard extends CardRef { energy?: number | null }
export interface Permanent extends CardRef {
  owner: Seat;
  exhausted: boolean;
  might?: number;
  baseMight?: number;
  damage?: number;
  stunned?: boolean;
  buffed?: boolean;
  keywords?: string[];
  attached?: CardRef[];
}
export interface RuneView { uid: string; domain: Domain; exhausted: boolean }
export interface BattlefieldView {
  place: string;
  uid: string;
  id: string;
  controller: Seat | null;
  contestedBy: Seat | null;
  units: [Permanent[], Permanent[]];
  gear: Permanent[];
  /** A hidden card; id is set only when the viewer may look at it. */
  facedown: { owner: Seat; uid: string; id?: string }[];
  scoredThisTurn: [boolean, boolean];
}
export interface PlayerView {
  name: string;
  score: number;
  xp: number;
  legend: Permanent;
  /** Legends added by cards such as Neeko. */
  extraLegends: Permanent[];
  champion: CardRef | null;
  base: Permanent[];
  runes: RuneView[];
  pool: { energy: number; power: string[] };
  runeDeck: number;
  deck: number;
  trash: CardRef[];
  banished: CardRef[];
  hand: HandCard[];
  handCount: number;
}
export type Phase = "Mulligan" | "Awaken" | "Beginning" | "Channel" | "Draw" | "Main" | "Ending" | "Over";
export interface ChainItem { uid: string; id: string; owner: Seat; label: string; targets: string[] }
export interface GameView {
  seat: Seat;
  turn: number;
  active: Seat;
  phase: Phase;
  /** Who has to act now; null while nothing is pending. */
  acting: Seat | null;
  target: number;
  players: [PlayerView, PlayerView];
  battlefields: BattlefieldView[];
  chain: ChainItem[];
  showdown: { battlefield: string; attacker: Seat; combat: boolean; focus: Seat | null } | null;
  /** A question the engine is asking, such as choosing targets. */
  decision: { kind: string; prompt: string; picked: string[]; min: number; max: number; source: string; cards: CardRef[] } | null;
  winner: Seat | null;
}

export type ActionKind =
  | "play" | "move" | "ability" | "hide" | "pass" | "endTurn" | "pick" | "done" | "cancel" | "rune" | "option";
export interface Action {
  /** Passed back to the driver untouched. */
  key: number;
  kind: ActionKind;
  label: string;
  /** The card this action starts from. */
  source: string | null;
  /** A card uid, or a place: "bf0" to "bf2", "base0", "base1". */
  target: string | null;
  cost?: { energy: number; power: string[] };
  /** Set when the choice is a card that is nowhere in the game yet. */
  card?: string;
}
export interface GameEvent { text: string; seat: Seat | null; kind: string; uids?: string[]; card?: string }
