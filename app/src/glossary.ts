/** Plain-words help. "lor" compares with Legends of Runeterra where a fair comparison exists. */
export interface Term { name: string; text: string; lor?: string }
export const KEYWORDS: Term[] = [
  { name: "Accelerate", text: "Pay 1 extra Energy and 1 Power to have this unit enter ready, so it can move right away." },
  { name: "Action", text: "Can also be played during a showdown, on either player's turn.", lor: "Like a spell you may cast in combat, but only while no other spell is waiting." },
  { name: "Reaction", text: "Can be played at any time you get to act, even in answer to another spell.", lor: "Closest to Fast." },
  { name: "Ambush", text: "Can be played straight to a battlefield where you have units, even as a Reaction." },
  { name: "Assault", text: "Gets this much extra Might while attacking." },
  { name: "Shield", text: "Gets this much extra Might while defending." },
  { name: "Tank", text: "Damage must be assigned to this unit before your other units." },
  { name: "Backline", text: "Damage is assigned to this unit only after your other units." },
  { name: "Deathknell", text: "Does this when it is killed.", lor: "The same idea as Last Breath." },
  { name: "Deflect", text: "Opponents pay this much extra Power to target it.", lor: "A tax, not a full SpellShield." },
  { name: "Deploy", text: "Gear that is played to a battlefield and works there. It is killed if an opponent holds that battlefield." },
  { name: "Disarm", text: "When it attacks, an enemy unit there gets this much less Might this turn." },
  { name: "Empower", text: "Pay once to give it the Empowered status for good." },
  { name: "Empowered", text: "The text after this works only while it has the Empowered status." },
  { name: "Equip", text: "Pay this cost to attach the equipment to one of your units.", lor: "Like Equip in LoR, but you pay to attach." },
  { name: "Flow", text: "Can be played from your trash for this cost. Then it is banished." },
  { name: "Ganking", text: "Can move from one battlefield straight to another." },
  { name: "Hidden", text: "Pay 1 Power to place it facedown at a battlefield you control. From the next turn it can be played from there as a Reaction." },
  { name: "Hunt", text: "You gain this much XP when it conquers or holds." },
  { name: "Legion", text: "Works if you already played another card this turn." },
  { name: "Level", text: "Works while you have at least this much XP." },
  { name: "Quick-Draw", text: "Can be played as a Reaction, and attaches to one of your units when played." },
  { name: "Repeat", text: "Pay this extra cost to do the effect one more time." },
  { name: "Show Off", text: "When played, reveal a matching card or point to one on the board for an extra effect." },
  { name: "Temporary", text: "Dies at the start of your next turn, before points are scored.", lor: "Close to Ephemeral." },
  { name: "Unique", text: "You can have only one copy in your deck." },
  { name: "Vision", text: "When played, look at your top card. You may put it on the bottom.", lor: "Close to Predict." },
  { name: "Weaponmaster", text: "When played, you may attach an equipment to it at a reduced cost." },
  { name: "Stun", text: "A stunned unit deals no damage in combat this turn. It can still be hit.", lor: "In LoR it would also be removed from combat; here it stays." },
  { name: "Buff", text: "A +1 Might counter. A unit can have only one." },
  { name: "Mighty", text: "A unit with 5 Might or more." },
  { name: "Predict", text: "Look at that many cards from the top of your deck and put any of them on the bottom." },
  { name: "Recall", text: "Put the unit back in its base. This is not a move." },
  { name: "Recycle", text: "Put the card on the bottom of its deck. Recycling a rune gives 1 Power of its domain." },
  { name: "Channel", text: "Put runes from your rune deck into play." },
];
const byName = new Map(KEYWORDS.map((k) => [k.name.toLowerCase(), k]));
const pattern = new RegExp(`\\b(${KEYWORDS.map((k) => k.name).sort((a, b) => b.length - a.length).join("|")})(?:s|ned|ed)?\\b`, "gi");
/** Terms used in a rules text, each once. Bracketed keywords are found like plain words. */
export function termsIn(text: string): Term[] {
  const out = new Map<string, Term>();
  for (const m of text.matchAll(pattern)) {
    const t = byName.get(m[1]!.toLowerCase());
    // Words such as "action" or "shield" only count when the card prints them as a keyword.
    const bracketed = text[m.index - 1] === "[";
    if (t && (bracketed || ["Stun", "Buff", "Recycle", "Recall", "Channel", "Mighty", "Predict"].includes(t.name))) out.set(t.name, t);
  }
  return [...out.values()];
}
export const LOR_TABLE: [string, string, string][] = [
  ["Nexus, 20 health", "Race to 8 points", "You never attack the opponent. You win by holding places on the map."],
  ["Attack token", "Moving to a battlefield", "On your turn, any ready unit can move in. A fight starts if enemies are there."],
  ["Attack and health", "Might", "One number is both. 4 Might deals 4 damage and dies to 4 damage. Damage heals at the end of combat and of the turn."],
  ["Mana gems", "Runes", "You get 2 runes every turn. Exhaust a rune for 1 Energy. It is ready again next turn."],
  ["Regions", "Domains", "Your legend sets your two domains. Coloured costs need Power: a rune goes back to the rune deck to pay it, so you lose it for now."],
  ["Champion", "Chosen champion", "Starts face up next to your legend. You can play it any time you can pay."],
  ["Your region's passive", "Legend", "Your legend never leaves play and gives an ability all game."],
  ["Blocking", "Defending", "There are no single blocks. All units at the battlefield fight together, and each side splits its damage."],
  ["Spell stack", "Chain", "The last card played resolves first, as in LoR."],
  ["Taking turns in a round", "Whole turns", "You do everything in your turn. The opponent answers only in showdowns and with Reactions."],
];
