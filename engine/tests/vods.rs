//! Positions watched on video: Las Vegas final, 2026-12-13, https://www.twitch.tv/videos/2957833158 (time in each comment).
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
