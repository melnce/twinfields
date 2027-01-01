# Riftbound engine: interface for the play screen

Version 1, 2027-01-01. Status: built. Source of the module is `engine/js/`, build with `tools/build_engine.sh`. Changes are listed at the bottom.

The engine is Rust compiled to WebAssembly, with a small hand-written ES module around it. No server, no Node APIs, no dependencies. All values that cross the border are plain JSON objects.

Files (in `engine/dist/` once built):

| File | What |
|---|---|
| `riftbound.js` | ES module, the API below |
| `riftbound_engine.wasm` | the engine |
| `riftbound.inline.js` | same API with the wasm embedded as base64, for single-file pages and blob workers |
| `riftbound.d.ts` | types |

## API

```ts
import { load } from "./riftbound.js";
const rb = await load(urlOrBytes?);        // once per page or worker

rb.cards(): CardInfo[];                    // every card the engine knows, with `supported: boolean`
rb.decks(): DeckList[];                    // built-in real decklists that are fully playable
const g = rb.newGame({
  seed: 12345,                             // same seed + same answers = same game
  decks: [deckA, deckB],                   // id of a built-in deck, or a DeckList
  first: 0 | 1 | null,                     // null = random from seed
});

g.start(seat?): Event[];                   // events before the first decision (battlefields, opening hands)
g.view(seat: 0|1|null): View;              // hidden information removed; null = see everything (replays, debug)
g.decision(): Decision | null;             // who must act now and on what; null when the game is over
g.legalActions(seat): Action[];            // = decision().actions if it is that seat's decision, else []
g.apply(actionId: number): Event[];        // ordered events; throws if the id isn't legal
g.botAction(seat, {level?: "plan"|"greedy"|"random", iterations?: number}): number;  // an action id for the current decision
g.log(): number[];                         // all ids applied so far (with seed + decks this is the replay)
g.clone(): Game;  g.free(): void;
```

There is always **at most one open decision**, belonging to one seat. The loop is: `while (d = g.decision()) g.apply(d.seat === me ? await click(d) : g.botAction(d.seat))`.

Forced steps (only one legal option) are taken automatically, including passing when a player has nothing to play. So `apply` may return many events.

## Decision and Action

```ts
type Decision = {
  seat: 0|1;
  kind: "main"|"priority"|"focus"      // open action choice: play, move, activate, pass...
      | "mulligan"|"moveMore"|"target"|"location"|"mode"|"payOptional"|"yesNo"
      | "assignDamage"|"order"|"number"|"chooseCard"|"chooseBattlefield"|"choosePlayer"|"name";
  prompt: string;                      // "Choose a unit at a battlefield for Hextech Ray"
  source: Uid | null;                  // card that asks
  picked: Uid[];                       // already chosen in this multi-pick
  min: number; max: number;            // for multi-picks
  cards: Card[];                       // pickable cards that aren't on the board (hand, deck, trash)
  sourceName: string;
  actions: Action[];
};

type Action = {
  id: number;                          // pass this to apply(); only valid for this decision
  kind: "play"|"hide"|"playHidden"|"move"|"activate"|"rune"|"pass"|"endTurn"
      | "pick"|"place"|"mode"|"yes"|"no"|"number"|"done"|"cancel"|"card"|"player";
  label: string;                       // plain English
  uid?: Uid;                           // the card acted with or picked
  ability?: number;                    // for activate
  dest?: Loc;                          // for move, hide, place
  cost?: Cost;                         // printed for play/activate after discounts
  value?: number;
  player?: 0|1;
  chainId?: number;                    // when a chain item is picked; uid is then its source
  unit?: Uid;                          // activate: the unit using it (differs from uid for attached gear)
  manual?: true; how?: "exhaust"|"recycle";  // rune actions
};
type Loc  = "base0"|"base1"|"bf0"|"bf1"|"bf2";    // bf2 only after Baron Pit enters
type Cost = { energy: number; power: string[] };  // power: "fury","calm","mind","body","chaos","order","any", or "a/b" for either
```

**Everything with several parts is a chain of single picks.** You highlight `actions[].uid` / `actions[].dest` at every step:

- Play: `play(uid)`, then as needed `mode`, `payOptional` (Accelerate and so on), `location`, `target` picks. Costs are paid automatically at the end. Until then a `cancel` action takes the whole play back.
- Group move: `move(uid, dest)` for the first unit. If other units could go along, a `moveMore` decision follows: one `pick` per extra unit, plus `done`.
- Mulligan: up to two `pick`s, then `done`.
- "Up to N targets": `pick`s plus `done`.
- Damage assignment: in each `pick` you name the unit that gets its lethal damage next. Only asked when there is a real choice.
- Runes: paid automatically, recycling exhausted runes first. `rune` actions let a player exhaust or recycle by hand before playing; the auto-payer uses what is floating in the pool first. These are flagged `manual: true`; you can tuck them away.

## View

```ts
type View = {
  seat: 0|1|null;
  turn: number; active: 0|1; first: 0|1;
  phase: "mulligan"|"awaken"|"beginning"|"channel"|"draw"|"main"|"ending"|"over";
  toAct: 0|1|null;
  victoryScore: number; winner: 0|1|null;
  players: [PlayerView, PlayerView];
  battlefields: BattlefieldView[];     // 2, or 3 with Baron Pit
  chain: ChainItem[];                  // last item resolves first
  showdown: null | { bf: 0|1|2; combat: boolean; focus: 0|1; attacker: 0|1|null; step: "showdown"|"damage"|"resolution" };
};
type PlayerView = {
  score: number; xp: number;
  legend: Card; extraLegends: Card[];         // extra ones come from Neeko, usually empty
  champion: Card | null;       // champion zone
  hand: Card[] | null; handCount: number;    // null for the opponent
  deckCount: number; runeDeckCount: number;
  trash: Card[]; banished: Card[];
  runes: { uid: Uid; domain: string; exhausted: boolean }[];
  pool: { energy: number; power: string[] }; // floating
  base: Card[];                              // units and gear
  scoredThisTurn: (0|1|2)[];
};
type BattlefieldView = {
  card: Card; owner: 0|1; controller: 0|1|null; contestedBy: 0|1|null;
  units: Card[];                             // both sides, see card.controller
  gear: Card[];                              // unattached gear staying here ([Deploy])
  facedown: { uid: Uid; controller: 0|1; card: Card | null }[]; // card only for its controller
};
type Card = {
  uid: Uid;                                  // stable for the physical card across zones
  card: string;                              // card id as in riftbound/cards, e.g. "ogn-009"
  name: string; type: "unit"|"gear"|"spell"|"legend"|"battlefield"|"rune";
  owner: 0|1; controller: 0|1;
  token: boolean;
  // on the board:
  might?: number; printedMight?: number; damage?: number;
  exhausted?: boolean; stunned?: boolean; buffs?: number; empowered?: boolean;
  role?: "attacker"|"defender"|null;
  keywords?: { name: string; value?: number }[];   // current, including granted ones
  attachments?: Card[];                      // gear under this unit
  supported: boolean;                        // false: rules text not implemented, card acts as vanilla
};
type ChainItem = {
  chainId: number;                           // tells apart several items from one card
  uid: Uid|null; card: string; name: string; controller: 0|1;
  kind: "spell"|"unit"|"gear"|"activated"|"triggered";
  pending: boolean; targets: Uid[]; text: string;
};
```

Card images, full rules text and printed costs are not repeated in the view. Look them up by `card` in the card data, or in `rb.cards()`.

## Events

`apply` returns them in order. Each has `type`, and the fields listed. Hidden information: events are already filtered for the `seat` you pass as the optional second argument, `apply(id, seat)`; default is unfiltered.

| type | fields |
|---|---|
| `turn` | player, turn |
| `phase` | phase |
| `draw` | player, uid, card (null if hidden) |
| `channel` | player, uid, domain, exhausted |
| `rune` | player, uid, how: "exhaust"/"recycle" |
| `play` | player, uid, card, dest, from: "hand"/"champion"/"hidden"/"trash"/"deck" |
| `hide` | player, uid, dest |
| `target` | uid (source), targets |
| `ability` | player, uid, card, text, triggered |
| `resolve` | uid, card |
| `counter` | uid |
| `move` | uid, from, to, how: "move"/"recall" |
| `showdown` | bf, combat, player (who gets focus) |
| `combat` | bf, attacker, defender |
| `damage` | uid, amount, source, combat |
| `heal` | uid |
| `kill` | uid |
| `token` | uid, card, dest, player |
| `legend`, `legendGone` | uid, card, player: a legend added by Neeko, and it leaving again |
| `buff`, `stun`, `ready`, `exhaust`, `empower` | uid |
| `might` | uid, amount |
| `attach`, `detach` | uid, to |
| `control` | bf, player (or null) |
| `conquer`, `hold` | bf, player |
| `score` | player, amount, total, reason |
| `zone` | uid, from, to (return to hand, recycle, banish, discard, burn) |
| `xp` | player, amount, total |
| `reveal` | player, cards |
| `pass` | player |
| `burnout` | player |
| `gameOver` | winner, reason |

## Web worker

The module has no global state besides the wasm instance. In a worker, `load()` again and recreate the game with `rb.replay({seed, decks, first, log})`, or call `botAction` on the main thread. `level: "plan"` (the default) plans whole turns and wins about 7 of 10 games against `"greedy"`, which looks one action ahead and answers in a few milliseconds. `plan` needs about 40 ms on average, but single decisions, mostly when a win is in reach, can take a few seconds, so a screen should run it in a worker or show that the bot is thinking.

## Changes

- Draft 1: first version.
- Version 1: third battlefield (`bf2`), `facedown` is an array, `gear` on battlefields, `chainId`, `cards` and `sourceName` on decisions, `start()`, events `undo` (the player cancelled, redraw from `view`), `battlefield` (one was added), `add` (resources added). `askTriggerOrder` is not there yet: simultaneous triggers go in a fixed order.
- A deck list is `{legend, champion, battlefields: [name x3], runes: [[name, count]], main: [[name, count]]}`; `main` has 40 cards including the champion. `extra: [legend names]` (up to 3) is optional and only used by Neeko, Blending In.
- Events of a play are sent when it is complete (all choices made and costs paid). `cancel` before that sends `undo`.
