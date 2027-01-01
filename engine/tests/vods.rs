//! Positions watched on video. v01 to v09: Las Vegas final day, 2026-12-13, https://www.twitch.tv/videos/2957833158 (time in each comment). Later ones name their video above them.
use riftbound_engine::{g::*, lab::*};

// 3:42:00 to 3:43:40, game 1: 13 v 14, Switcheroo makes it 19 v 8, Vi stuns Illaoi and makes it 8 v 13.
#[test] fn v01_switcheroo_then_vi() {
    let mut t = Lab::new(); t.rich(0); t.rich(1); t.legend(0, "Sett, The Boss");
    let (s, r) = (t.base(0, "Sett, Kingpin"), t.base(0, "Ruin Runner")); t.g.buff(s); t.g.buff(r);
    let (i, m) = (t.put(1, "Illaoi, Prophet of the Great Kraken", B0), t.put(1, "Traveling Merchant", B0)); for _ in 0..7 { t.base(1, "Tentacle"); }
    t.hand(1, "Switcheroo"); let v = t.hand(0, "Vi, Peacekeeper");
    t.mv(s, B0).pick(r);
    assert_eq!((t.m(s) + t.m(r), t.m(i) + t.m(m)), (14, 13));
    for _ in 0..20 { if t.can("Play Switcheroo") { break } t.act("Pass"); }
    t.act("Play Switcheroo").pick(m).pick(s);
    for _ in 0..20 { if t.m(m) == 8 { break } t.act("Pass"); }
    assert_eq!((t.m(s) + t.m(r), t.m(i) + t.m(m)), (8, 19));
    for _ in 0..20 { if t.can("Play Vi, Peacekeeper") { break } t.act("Pass"); }
    t.act("Play Vi, Peacekeeper"); let mut asked = false; // the first save offered is for Sett, the player kept Ruin Runner instead
    for _ in 0..60 { let o = t.options(); match t.kind() { Some(Dk::Main) | None => break, _ => {} }
        if t.can("Yes") { let a = if asked { "Yes" } else { "No" }; asked = true; t.act(a); } else if t.can("Pass") { t.act("Pass"); } else { let id = o.iter().find(|x| x.2 == Opt::Pick(i)).unwrap_or(&o[0]).0; t.game().apply(id).unwrap(); } }
    assert_eq!((t.at(s), t.at(i), t.at(m)), (None, None, Some(B0)));
    assert_eq!((t.at(r), t.at(v)), (Some(BASE0), Some(BASE0))); assert_eq!(t.g().o(r).buffs, 0); assert_eq!(t.score(0), 0);
}
// 4:03:40 to 4:04:20, game 2, and 4:16:20 to 4:16:40, game 3: Baron arriving in the new Pit scores a point at once.
#[test] fn v02_baron_scores_the_pit() {
    let mut t = Lab::new(); t.runes(0, "Chaos", 6); t.hand(0, "The Harrowing"); let b = t.trash(0, "Baron Nashor");
    t.act("Play The Harrowing").settle(); assert_eq!(t.at(b), Some(Loc::Bf(2))); assert_eq!(t.score(0), 1);
}
// 4:04:50 to 4:05:55, game 2: at 7 points with the Pit in play, holding one and conquering a second does not win. Conquering the Pit too does.
#[test] fn v03_last_point_needs_the_pit() {
    let mut t = Lab::new(); t.bf(1, "Trifarian War Camp"); t.runes(1, "Chaos", 6); t.hand(1, "The Harrowing"); let b = t.trash(1, "Baron Nashor"); t.g.active = 1;
    let h = t.put(0, "Pit Rookie", B0); t.g.buff(h); t.put(1, "Tentacle", B1); let k = t.base(0, "Ruin Runner"); let k2 = t.base(0, "Ruin Runner"); t.g.pl[0].score = 6;
    t.act("Play The Harrowing").settle();
    let g = t.gm.take().unwrap().g; t.g = g; t.g.kill(b, 1); t.g.dirty = true;
    t.start(); t.end(); assert_eq!(t.score(0), 7); assert!(t.g().winner.is_none());
    let n = t.hand_n(0); t.mv(k, B1); if t.can("Done") { t.act("Done"); } t.settle(); assert_eq!((t.score(0), t.g().winner), (7, None)); assert_eq!(t.hand_n(0), n + 1);
    let _ = k2; t.mv(h, Loc::Bf(2)); if t.can("Done") { t.act("Done"); } t.settle(); assert_eq!(t.g().winner, Some(0));
}
// 4:17:40, game 3: 24 v 19 at Valley of Idols with Baron in the Pit.
#[test] fn v04_might_totals() {
    let mut t = Lab::new(); t.put(0, "Baron Nashor", B1);
    let (s, r, k) = (t.put(1, "Sett, Kingpin", B0), t.put(1, "Ruin Runner", B0), t.put(1, "Kayle, Justified", B0)); t.g.buff(s); t.g.buff(k); t.g.om(k).emp = 1;
    assert_eq!([t.m(s), t.m(r), t.m(k)], [8, 5, 6]);
    let n = t.base(0, "Kennen, Keeper of Balance"); t.g.buff(n); let m = t.base(0, "Traveling Merchant"); let w: i16 = (0..5).map(|_| { let x = t.base(0, "Tentacle"); t.m(x) }).sum();
    assert_eq!(t.m(n) + t.m(m) + w, 24);
}
// 1:49:50 to 1:50:20, Rek'Sai v Kennen game 3: Ferrous Forerunner defends Forbidding Waste alone, 4 v 6. It dies and leaves two Mechs; Illaoi conquers and adds a Tentacle.
#[test] fn v05_forbidding_waste_forerunner() {
    let mut t = Lab::new(); t.bf(0, "Forbidding Waste"); t.bf(1, "Minefield"); let f = t.put(1, "Ferrous Forerunner", B0);
    let i = t.base(0, "Illaoi, Prophet of the Great Kraken"); t.base(0, "Tentacle"); t.base(0, "Tentacle"); assert_eq!(t.m(i), 6); t.hand(1, "Discipline"); t.runes(1, "Calm", 2); let n = t.g().board.len(); // a card to respond with, so that the showdown stays open
    t.mv(i, B0); if t.can("Done") { t.act("Done"); } assert_eq!((t.m(f), t.m(i)), (4, 6)); t.pass().settle();
    assert_eq!((t.at(f), t.at(i), t.score(0)), (None, Some(B0), 1)); assert_eq!(t.g().board.len(), n - 1 + 2 + 1, "two Mechs and a Tentacle, no Forerunner"); assert_eq!(t.m(i), 7);
}
// 1:45:20 to 1:45:40, same game: Soulgorger plays Illaoi from the trash, and she brings her Tentacle.
#[test] fn v06_soulgorger_illaoi() {
    let mut t = Lab::new(); t.runes(0, "Chaos", 8); t.hand(0, "Soulgorger"); let i = t.trash(0, "Illaoi, Prophet of the Great Kraken");
    t.act("Play Soulgorger"); for _ in 0..30 { if t.kind() == Some(Dk::Main) { break } if t.can("Base") { t.act("Base"); } else if t.can("Yes") { t.act("Yes"); } else { let o = t.options()[0].0; t.game().apply(o).unwrap(); } }
    assert_eq!(t.at(i), Some(BASE0)); assert_eq!(t.m(i), 5); assert_eq!(t.g().pl[0].runes.len(), 6);
}
// 1:54:55 to 1:55:08, same game: a hold, Baron arriving in the Pit and one conquest are three scored battlefields, 6 to 8 in one turn.
#[test] fn v07_hold_pit_and_conquest_win() {
    let mut t = Lab::new(); t.runes(0, "Chaos", 6); t.hand(0, "The Harrowing"); t.trash(0, "Baron Nashor"); t.put(0, "Illaoi, Prophet of the Great Kraken", B0); t.put(1, "Recruit", B1); let s = t.base(0, "Soulgorger");
    t.g.bfs[0].scored[0] = true; t.g.pl[0].score = 6;
    t.act("Play The Harrowing").settle(); assert_eq!((t.score(0), t.g().winner), (7, None));
    t.mv(s, B1); if t.can("Done") { t.act("Done"); } t.settle(); assert_eq!(t.g().winner, Some(0));
}
// 2:34:40 to 2:36:05, Azir v Sett game 3: 22 v 22 with Kayle stunned. She deals nothing but still soaks up damage, so the defenders all die, attackers are left and Sett conquers.
#[test] fn v08_stunned_attacker_still_absorbs() {
    let mut t = Lab::new(); let (k, r) = (t.base(0, "Kayle, Justified"), t.base(0, "Ruin Runner")); let d = t.put(1, "Sett, Kingpin", B0); t.g.om(k).stunned = true;
    t.mv(k, B0).pick(r); if t.can("Done") { t.act("Done"); } t.settle();
    assert_eq!(t.at(d), None); assert!(t.at(k).is_some() || t.at(r).is_some()); assert_eq!(t.g().bfs[0].ctrl, 0); assert_eq!(t.score(0), 1);
}
// 1:11:08 to 1:11:20, Rek'Sai v Kennen game 1, and 1:32:00, game 2: Imperial Decree chooses nothing, so Baron is not safe from it. 1 damage kills him.
#[test] fn v09_decree_kills_baron() {
    let mut t = Lab::new(); t.rich(0); let b = t.put(1, "Baron Nashor", B0); let w = t.base(0, "Recruit"); t.hand(0, "Imperial Decree");
    t.act("Play Imperial Decree").settle(); t.mv(w, B0); if t.can("Done") { t.act("Done"); } t.settle(); assert_eq!((t.at(b), t.at(w)), (None, None));
}

// ---- Las Vegas quarterfinal, Nasus v Sett, 2026-12-12, https://www.twitch.tv/videos/2956820035 ----
// 10:33:24 to 10:33:48, game 1: hidden Temporal Breach on the player's own Thousand-Tailed Watcher. It comes back to the same battlefield (exhausted here, Accelerate is offered too), still defends, and its -3 lands: 15 v 7. Ruin Runner gets it too, nothing chose him.
#[test] fn v10_breach_replays_watcher() {
    let mut t = Lab::new(); t.bf(0, "Amateur Recital"); t.rich(1); let (w, e) = (t.put(1, "Thousand-Tailed Watcher", B0), t.put(1, "The Empyrean", B0)); t.hidden(1, "Temporal Breach", 0); t.g.turn = 9;
    let (f, r, h, n) = (t.base(0, "First Mate"), t.base(0, "Ruin Runner"), t.base(0, "Rengar, Trophy Hunter"), t.base(0, "Nidalee, Cat Form"));
    t.mv(f, B0).pick(r).pick(h).pick(n); if t.can("Done") { t.act("Done"); }
    for _ in 0..20 { if t.options().iter().any(|o| o.1.contains("Temporal Breach")) { break } t.act("Pass"); }
    let l = t.options().into_iter().find(|o| o.1.contains("Temporal Breach")).unwrap().1; t.act(&l); if t.options().iter().any(|o| o.2 == Opt::Pick(w)) { t.pick(w); }
    for _ in 0..20 { if t.m(f) == 1 { break } let o = t.options(); if t.can("Pass") { t.act("Pass"); } else if t.can("No") { t.act("No"); } else { let id = o[0].0; t.game().apply(id).unwrap(); } }
    assert_eq!([t.m(f), t.m(r), t.m(h), t.m(n)], [1, 2, 3, 1]);
    let w2 = t.g().board.iter().copied().find(|&o| t.g().o(o).owner == 1 && t.m(o) == 7).unwrap(); assert_eq!(t.at(w2), Some(B0)); assert!(t.g().o(w2).exhausted);
    t.settle(); assert_eq!([t.at(f), t.at(r), t.at(h), t.at(n)], [None; 4]); assert!(t.at(w2).is_some() || t.at(e).is_some());
}
// 11:12:00 to 11:12:24, game 3: Kingpin with one buff, -3 from Watcher, then Punch First. 7 v 4, then 7 v 9 (the broadcast subtracts Frozen Fortress damage and shows 3 and 8).
#[test] fn v11_kingpin_math() {
    let mut t = Lab::new(); t.rich(0); let s = t.put(0, "Sett, Kingpin", B0); t.g.buff(s); assert_eq!(t.m(s), 7);
    t.g.active = 1; t.rich(1); t.hand(1, "Thousand-Tailed Watcher"); t.act("Play Thousand-Tailed Watcher").settle(); assert_eq!(t.m(s), 4);
}
// 11:20:20 to 11:24:00, game 3, the winning turn: 7 points, Frozen Fortress held. First Mate, Kingpin and Vi (Valley of Idols buffs her for 1) attack 18, Vi stuns an Empyrean, 19 v 18; +3 on the student and +5 on Vi make it 24 v 21 and Sett conquers for the win.
#[test] fn v12_valley_final_turn() {
    let mut t = Lab::new(); t.bf(0, "Frozen Fortress"); t.bf(1, "Valley of Idols"); t.rich(0); t.g.pl[0].score = 7; t.g.bfs[0].scored[0] = true; let p = t.put(0, "Pit Rookie", B0); t.g.buff(p);
    let (s, e1, e2) = (t.put(1, "Ravenbloom Student", B1), t.put(1, "The Empyrean", B1), t.put(1, "The Empyrean", B1));
    let (f, k) = (t.base(0, "First Mate"), t.base(0, "Sett, Kingpin")); t.g.buff(f); t.g.buff(k); let v = t.hand(0, "Vi, Peacekeeper"); t.hand(0, "Punch First");
    t.mv(f, B1).pick(k); if t.can("Done") { t.act("Done"); }
    for _ in 0..20 { if t.can("Play Vi, Peacekeeper") { break } t.act("Pass"); } t.act("Play Vi, Peacekeeper");
    for _ in 0..30 { if t.can("Play Punch First") && t.at(v) == Some(B1) && t.g().o(v).buffs == 1 && t.g().o(e2).stunned { break } let o = t.options(); if o.iter().any(|x| x.2 == Opt::At(B1)) { t.opt(Opt::At(B1)); } else if o.iter().any(|x| x.2 == Opt::Pick(e2)) { t.pick(e2); } else if t.can("Yes") { t.act("Yes"); } else if t.can("Pass") { t.act("Pass"); } else { let id = o[0].0; t.game().apply(id).unwrap(); } }
    assert_eq!((t.m(f) + t.m(k) + t.m(v), t.m(s) + t.m(e1) + t.m(e2)), (19, 18));
    t.act("Play Punch First").pick(v); for _ in 0..10 { if t.m(v) == 11 { break } t.act("Pass"); } assert_eq!(t.m(f) + t.m(k) + t.m(v), 24);
    t.settle(); assert_eq!(t.g().winner, Some(0));
}

// ---- Qingdao final, Kennen v Diana, 2026-12-06, https://www.twitch.tv/videos/2950647861 ----
// 9:42:20 to 9:42:43, game 1: a Tornado Warrior flipped up empowers Tail-Cloaked Matriarch, who plays a cheap unit from the trash to base.
#[test] fn v13_warrior_empowers_matriarch() {
    let mut t = Lab::new(); t.g.turn = 9; t.rich(0); let m = t.put(0, "Tail-Cloaked Matriarch", B0); t.hidden(0, "Tornado Warrior", 0); let f = t.trash(0, "Traveling Merchant");
    let l = t.options().into_iter().find(|o| o.1.contains("Tornado Warrior")).unwrap().1; t.act(&l);
    for _ in 0..30 { if t.kind() == Some(Dk::Main) { break } let o = t.options(); if o.iter().any(|x| x.2 == Opt::Pick(m)) { t.pick(m); } else if o.iter().any(|x| x.2 == Opt::Pick(f)) { t.pick(f); } else if t.can("Yes") { t.act("Yes"); } else { let id = o[0].0; t.game().apply(id).unwrap(); } }
    assert!(t.g().o(m).emp > 0); assert_eq!(t.at(f), Some(BASE0)); t.end(); assert_eq!(t.g().o(m).emp, 0);
}
// 10:17:28 to 10:18:10, game 2: Fizz plays Star-Crossed from the trash for its Power alone. Hwei and a friendly unit go back to hand, the spell goes to the bottom of the deck.
#[test] fn v14_fizz_star_crossed() {
    let mut t = Lab::new(); t.runes(0, "Chaos", 4); let c = t.put(0, "Trifarian Captain", B0); let h = t.base(1, "Hwei, Brooding Painter"); let s = t.trash(0, "Star-Crossed"); t.hand(0, "Fizz, Trickster");
    t.act("Play Fizz, Trickster"); for _ in 0..30 { if t.kind() == Some(Dk::Main) { break } let o = t.options(); if o.iter().any(|x| x.2 == Opt::Pick(c)) { t.pick(c); } else if t.can("Yes") { t.act("Yes"); } else { let id = o[0].0; t.game().apply(id).unwrap(); } }
    assert_eq!((t.at(c), t.at(h)), (None, None)); assert_eq!((t.hand_n(0), t.hand_n(1)), (1, 1)); assert_eq!(t.g().o(s).zone, Zone::Deck); assert_eq!(t.g().pl[0].runes.len(), 2);
}
// 9:42:00 to 9:43:10, game 1, and 10:25:40, game 2: Moonfall pulls an enemy from base into the fight, then everyone there gets -2 with no minimum, so 2 Might units die at once.
#[test] fn v15_moonfall_pulls_and_kills() {
    let mut t = Lab::new(); t.rich(0); t.put(0, "Fizz, Trickster", B0); let (a, b) = (t.base(1, "Traveling Merchant"), t.base(1, "Tail-Cloaked Matriarch")); t.hand(0, "Moonfall");
    t.act("Play Moonfall"); for _ in 0..20 { if t.kind() == Some(Dk::Main) { break } let o = t.options(); if o.iter().any(|x| x.2 == Opt::Pick(a)) { t.pick(a); } else { let id = o[0].0; t.game().apply(id).unwrap(); } }
    assert_eq!((t.at(a), t.at(b), t.m(b)), (None, Some(BASE1), 4));
}
// 9:50:40, game 1: Vex on a battlefield stuns whatever the opponent plays, anywhere, and it cannot move that turn.
#[test] fn v16_vex_locks_new_units() {
    let mut t = Lab::new(); t.rich(0); t.put(1, "Vex, Apathetic", B1); let f = t.hand(0, "Fizz, Trickster"); t.act("Play Fizz, Trickster").settle(); assert!(t.g().o(f).stunned);
    t.game().g.om(f).exhausted = false; let g = t.gm.take().unwrap().g; t.g = g; t.start(); assert!(!t.options().iter().any(|o| matches!(o.2, Opt::Move(x, _) if x == f)));
}
// Las Vegas quarterfinal, 10:49:50 to 10:51:20, game 2: Mordekaiser kills when played and again when Showstopper sends him in to attack. Deflect is paid for Steel Paws.
#[test] fn v17_mordekaiser_showstopper() {
    let mut t = Lab::new(); t.bf(1, "Valley of Idols"); // the game was at Monastery of Hirana, whose draw would blur the hand count
    t.rich(0); t.rich(0); let (s, r) = (t.put(1, "Steel Paws", B1), t.put(1, "Ravenbloom Student", B1)); let m = t.hand(0, "Mordekaiser, Dominating"); t.hand(0, "Showstopper"); let (d1, d2) = (t.hand(0, "Trifarian Captain"), t.hand(0, "First Mate"));
    let go = |t: &mut Lab, k: O, d: O| for _ in 0..40 { if t.at(k).is_none() { break } let o = t.options(); let id = o.iter().find(|x| x.2 == Opt::Pick(k)).or(o.iter().find(|x| x.2 == Opt::Pick(d))).or(o.iter().find(|x| x.2 == Opt::Pick(m))).or(o.iter().find(|x| x.2 == Opt::At(B1) || x.1 == "Yes")).unwrap_or(&o[0]).0; t.game().apply(id).unwrap(); };
    t.act("Play Mordekaiser, Dominating"); go(&mut t, s, d1); assert_eq!(t.at(s), None); t.settle(); assert_eq!(t.hand_n(0), 2);
    t.act("Play Showstopper"); go(&mut t, r, d2); t.settle(); assert_eq!((t.at(r), t.at(m), t.score(0)), (None, Some(B1), 1)); assert_eq!(t.hand_n(0), 0); assert_eq!(t.g().o(m).buffs, 1);
}
// ---- Qingdao semifinal, Diana v Azir, 2026-12-06, same video as the Qingdao final ----
// 8:00:05 to 8:00:40, game 2: on the opponent's turn Siren's Song moves a unit that moved this turn onto the battlefield where Hwei stands. That is a combat, and it dies.
#[test] fn v18_sirens_song_into_hwei() {
    let mut t = Lab::new(); t.g.active = 1; t.rich(0); let h = t.put(0, "Hwei, Brooding Painter", B0); t.put(0, "Trifarian Captain", B1); let (s, u) = (t.base(1, "Sand Soldier"), t.base(1, "Sand Soldier")); t.hand(0, "Siren's Song");
    t.mv(s, B1); if t.can("Done") { t.act("Done"); } for _ in 0..20 { if t.can("Play Siren's Song") { break } t.act("Pass"); } t.act("Play Siren's Song");
    assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(u)), "the other soldier has not moved");
    for _ in 0..30 { if t.kind() == Some(Dk::Main) || t.at(s).is_none() { break } let o = t.options(); let id = o.iter().find(|x| x.2 == Opt::At(B0) || x.2 == Opt::Pick(s)).unwrap_or(&o[0]).0; t.game().apply(id).unwrap(); }
    assert_eq!((t.at(s), t.at(h), t.at(u)), (None, Some(B0), Some(BASE1)));
}
