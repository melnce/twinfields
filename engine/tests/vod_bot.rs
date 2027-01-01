//! Turns won on video, given to the bot. Ignored by default: they measure the bot, they don't check rules.
use riftbound_engine::{bot::*, g::*, lab::*};
fn play(t: &mut Lab, kind: &str, seed: u64) -> (Option<P>, Vec<String>) {
    let p = t.who().unwrap(); let turn = t.g().turn; let mut a = Bot::new(kind, seed); let mut b = Bot::new("greedy", seed + 9); let mut log = vec![];
    for _ in 0..200 { if t.g().winner.is_some() || t.g().turn != turn { break } let w = t.who().unwrap(); let id = if w == p { a.pick(t.game()) } else { b.pick(t.game()) };
        let s = t.options().iter().find(|o| o.0 == id).map(|o| o.1.clone()).unwrap_or_default(); if s != "Pass" { log.push(format!("P{w} {s}")); } t.game().apply(id).unwrap(); }
    (t.g().winner, log)
}
/// Game 2 of the Las Vegas final, 4:05:05: 7-6 up, holding Minefield, Baron Nashor in the Pit, Tideturner hidden at Monastery of Hirana.
fn final_g2() -> Lab {
    let mut t = Lab::new(); t.bf(0, "Minefield"); t.bf(1, "Monastery of Hirana");
    t.legend(0, "Sett, The Boss"); t.legend(1, "Kennen, Heart of the Tempest"); t.runes(0, "Body", 3); t.runes(0, "Order", 4);
    t.g.active = 1; t.runes(1, "Chaos", 6); t.hand(1, "The Harrowing"); t.trash(1, "Baron Nashor"); t.act("Play The Harrowing").settle();
    t.g = t.gm.take().unwrap().g; t.g.active = 0; t.g.chain.clear(); t.g.dec = None; t.g.dirty = true;
    for o in ["Sett, Kingpin", "Pit Rookie"] { let x = t.put(0, o, B0); t.g.buff(x); }
    for o in ["Pit Rookie", "Fiora, Victorious", "Fiora, Victorious"] { t.base(0, o); }
    t.put(0, "Pillaged Armory", B0); t.put(0, "Pillaged Armory", B1);
    for o in ["First Mate", "Pit Rookie", "Trifarian Captain"] { t.hand(0, o); } t.put(1, "Tentacle", B1); t.hidden(1, "Tideturner", 1); t.hand(1, "Switcheroo");
    t.g.bfs[0].ctrl = 0; t.g.pl[0].score = 7; t.g.pl[1].score = 6; t.g.bfs[0].scored[0] = true; t
}
#[test] #[ignore] fn final_g2_winning_turn() {
    for kind in std::env::var("BOTS").unwrap_or("greedy".into()).split(" ").map(String::from).collect::<Vec<_>>() { let mut w = 0; let mut last = vec![]; for s in 0..10 { let mut t = final_g2(); let (x, l) = play(&mut t, &kind, s); if x == Some(0) { w += 1 } last = l; } println!("{kind}: {w}/10 {last:?}"); }
}

/// The winning line from the video, move by move: it must win, or the test above asks for the impossible.
#[test] fn final_g2_player_line_wins() {
    let mut t = final_g2(); let g = &t.g; let at = |n: &str, l: Loc| -> Vec<O> { g.board.iter().copied().filter(|&o| name(g, o) == n && g.loc(o) == l).collect() };
    let (sett, held) = (at("Sett, Kingpin", B0)[0], at("Pit Rookie", B0)[0]); let (rookie, f) = (at("Pit Rookie", BASE0)[0], at("Fiora, Victorious", BASE0)); let baron = at("Baron Nashor", Loc::Bf(2))[0];
    let tent = at("Tentacle", B1)[0];
    let go = |t: &mut Lab, save: O| { let mut saved = false; for _ in 0..60 { match t.kind() { Some(Dk::Main) | None => break, _ => {} }
        if t.can("Play Tideturner from hidden") { t.act("Play Tideturner from hidden").act("Yes"); if t.options().iter().any(|x| x.2 == Opt::Pick(baron)) { t.pick(baron); } }
        else if t.can("Yes") { t.act(if saved { "No" } else { "Yes" }); saved = true; } // save Sett, then keep the last buff instead of drawing at Monastery
         else if t.can("Pass") { t.act("Pass"); } else if t.can("Done") { t.act("Done"); } else { let v = t.options(); let id = v.iter().find(|x| x.2 == Opt::Pick(tent)).or(v.iter().find(|x| x.2 == Opt::Pick(save))).unwrap_or(&v[0]).0; t.game().apply(id).unwrap(); } } };
    t.mv(f[0], B1); if t.can("Done") { t.act("Done"); } go(&mut t, sett);
    assert_eq!((t.at(f[0]), t.at(baron)), (None, Some(B1))); assert_eq!(t.g().my_at(1, B1).count(), 1); // Fiora took the Tentacle with her
    t.mv(sett, BASE0); if t.can("Done") { t.act("Done"); } go(&mut t, sett);
    t.act("Play First Mate").act("Base"); go(&mut t, sett); assert!(!t.g().o(sett).exhausted);
    t.mv(sett, B1).pick(f[1]).pick(rookie); if t.can("Done") { t.act("Done"); } go(&mut t, sett);
    assert_eq!(t.at(baron), None); assert_eq!(t.score(0), 7); assert!(t.g().winner.is_none());
    t.mv(held, Loc::Bf(2)); if t.can("Done") { t.act("Done"); } go(&mut t, sett); assert_eq!(t.g().winner, Some(0));
}
/// Semifinal Rek'Sai v Kennen, game 3, 1:54:55: 6-6, holding Forbidding Waste, one Recruit at Minefield, The Harrowing in hand and Baron Nashor in the trash.
fn semi_g3() -> Lab {
    let mut t = Lab::new(); t.bf(0, "Forbidding Waste"); t.bf(1, "Minefield"); t.legend(0, "Kennen, Heart of the Tempest"); t.legend(1, "Rek'Sai, Void Burrower"); t.runes(0, "Chaos", 9);
    t.put(0, "Illaoi, Prophet of the Great Kraken", B0); t.put(0, "Tentacle", B0); t.base(0, "Soulgorger"); t.base(0, "Tentacle"); t.base(0, "Tentacle"); t.trash(0, "Baron Nashor");
    for c in ["The Harrowing", "Rebuke", "Abandon"] { t.hand(0, c); }
    t.put(1, "Recruit", B1); for c in ["Bird", "Bird", "Mech", "Mech"] { t.base(1, c); } t.hand(1, "Imperial Decree"); t.hand(1, "Imperial Decree"); t.runes(1, "Fury", 1);
    t.g.bfs[0].scored[0] = true; t.g.pl[0].score = 6; t.g.pl[1].score = 6; t
}
#[test] #[ignore] fn semi_g3_winning_turn() {
    for kind in std::env::var("BOTS").unwrap_or("greedy".into()).split(" ") { let mut w = 0; let mut last = vec![]; for s in 0..10 { let mut t = semi_g3(); let (x, l) = play(&mut t, kind, s); if x == Some(0) { w += 1 } last = l; } println!("semi {kind}: {w}/10 {last:?}"); }
}
/// Las Vegas quarterfinal Nasus v Sett, game 3, 11:20:20 (https://www.twitch.tv/videos/2956820035): 7-2 up, holding Frozen Fortress. The player's line is v12 in vods.rs. Rune split and the opponent's ready runes are read off the picture.
fn quarter_g3() -> Lab {
    let mut t = Lab::new(); t.bf(0, "Frozen Fortress"); t.bf(1, "Valley of Idols"); t.legend(0, "Sett, The Boss"); t.legend(1, "Nasus, Curator of the Sands"); t.runes(0, "Body", 3); t.runes(0, "Order", 6); t.runes(1, "Calm", 2); t.runes(1, "Mind", 2);
    let p = t.put(0, "Pit Rookie", B0); t.g.buff(p); t.put(0, "Pillaged Armory", B1); for o in ["First Mate", "Sett, Kingpin"] { let x = t.base(0, o); t.g.buff(x); }
    for o in ["Ravenbloom Student", "The Empyrean", "The Empyrean"] { t.put(1, o, B1); } for c in ["Vi, Peacekeeper", "Punch First", "Kayle, Justified", "Showstopper"] { t.hand(0, c); }
    for c in ["Discipline", "Bellows Breath", "Bellows Breath", "Thousand-Tailed Watcher"] { t.hand(1, c); }
    t.g.bfs[0].scored[0] = true; t.g.pl[0].score = 7; t.g.pl[1].score = 2; t
}
#[test] #[ignore] fn quarter_g3_winning_turn() {
    for kind in std::env::var("BOTS").unwrap_or("greedy".into()).split(" ") { let mut w = 0; let mut last = vec![]; for s in 0..10 { let mut t = quarter_g3(); let (x, l) = play(&mut t, kind, s); if x == Some(0) { w += 1 } last = l; } println!("quarter {kind}: {w}/10 {last:?}"); }
}
/// Las Vegas day 1, Rek'Sai v Draven, game 3, 3:54:25 (https://www.twitch.tv/videos/2955798637): 7-7, Forbidding Waste already taken this turn, Draven, Showboat just killed by Hidden Blade. Everything at home has +2 from a second Undertitan. Hands, and Switcheroo as the hidden card, are guesses.
fn reksai_g3() -> Lab {
    let mut t = Lab::new(); t.g.turn = 9; t.bf(0, "Forbidding Waste"); t.bf(1, "Startipped Peak"); let l = t.legend(0, "Rek'Sai, Void Burrower"); t.g.om(l).exhausted = true; t.legend(1, "Draven, Glorious Executioner");
    let u = t.put(0, "Undertitan", B0); t.g.om(u).exhausted = true; let w = t.put(0, "Hunting Dog", B0); t.g.om(w).exhausted = true;
    for c in ["Undertitan", "Shimmering Swimmer", "Rek'Sai, Breacher", "Mordekaiser, Dominating"] { let x = t.base(0, c); t.g.give(x, 2); }
    t.put(1, "Evelynn, Entrancing", B1); t.put(1, "Ferrous Forerunner", B1); t.hidden(1, "Switcheroo", 1); for c in ["Gust", "Evelynn, Entrancing"] { t.hand(1, c); }
    for c in ["Salvage", "Imperial Decree"] { t.hand(0, c); } t.g.bfs[0].scored[0] = true; t.g.pl[0].score = 7; t.g.pl[1].score = 7; t
}
#[test] #[ignore] fn reksai_g3_winning_turn() {
    for kind in std::env::var("BOTS").unwrap_or("greedy".into()).split(" ") { let mut w = 0; let mut last = vec![]; for s in 0..10 { let mut t = reksai_g3(); let (x, l) = play(&mut t, kind, s); if x == Some(0) { w += 1 } last = l; } println!("reksai {kind}: {w}/10 {last:?}"); }
}
