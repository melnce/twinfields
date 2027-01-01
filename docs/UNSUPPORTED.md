# Cards and known simplifications

Every card of the six sets has a script (1,107 of 1,107), and all 15 tournament decks play in full. `sim cards list` prints any card without one.

Small differences from the paper game, all on purpose:

- Players are not asked for the order of their own simultaneous triggers; they go on the chain in board order.
- When damage on a unit is both prevented and doubled, prevention always applies first, which is never worse for its controller.
- Svellsongur copies triggers, keywords and static text, but not activated abilities.
- Only one payment is asked for Gravity Field when one effect moves several units there.
- Fallen Feline offers spells of the opponent's legend domains. The List offers tags on the enemy board first.
- Bottled Constellation kills its three permanents one at a time.
- Riven, Shattered deals twice its amount as one hit.
- Neeko, Blending In needs `extra` in the deck list (up to 3 legends). Without it Neeko is a plain unit.
- Patched Porobot is the only card known to be both a unit and a gear. The card data doesn't record it, so it is set in `db.rs`.

The checks behind this: `engine/tests/checks.rs` (situations from real games) and `engine/tests/rulings.rs` (answers from the official rulings FAQ, with the ruling number in each test name). Not every ruling has a test.
