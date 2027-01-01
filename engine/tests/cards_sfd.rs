//! Spiritforged cards, each checked against its printed text.
use riftbound_engine::{db::*, g::*, lab::*};
mod common;
use common::*;
const R: &str = "Battering Ram"; // 5 Might, no abilities

/// Play a card, declining Repeat / Accelerate / extra payment, then take picks.
fn play_once(t: &mut Lab, n: &str, picks: &[O], yes: bool) {
    t.act(&format!("Play {n}"));
    for _ in 0..12 {
        if t.kind() == Some(Dk::PayOptional) { t.act("No"); } else { break }
    }
    run(t, picks, yes);
}

#[test] fn bushwhack() {
    let mut t = lab(); t.hand(0, "Bushwhack"); t.hand(0, R); play_once(&mut t, "Bushwhack", &[], false);
    assert_eq!(count(&t, 0, "Gold"), 1); let g = find_on(&t, "Gold"); assert!(t.g().o(g).exhausted);
    play_once(&mut t, R, &[], false); assert!(!t.g().o(find_on(&t, R)).exhausted);
    let mut t = lab(); t.hand(0, R); play_once(&mut t, R, &[], false); assert!(t.g().o(find_on(&t, R)).exhausted);
}

#[test] fn detonate() {
    let mut t = lab(); let g = t.base(1, "Pack of Wonders"); t.hand(0, "Detonate"); cast(&mut t, "Detonate", &[g]);
    assert!(dead(&t, g)); assert_eq!(t.hand_n(1), 2);
    let mut t = lab(); let g = t.base(0, "Pack of Wonders"); t.hand(0, "Detonate"); cast(&mut t, "Detonate", &[g]);
    assert!(dead(&t, g)); assert_eq!(t.hand_n(0), 2);
}

#[test] fn eager_drakehound() {
    let mut t = lab(); t.hand(0, "Eager Drakehound"); play_once(&mut t, "Eager Drakehound", &[], false);
    let u = find_on(&t, "Eager Drakehound"); assert!(!t.g().o(u).exhausted); assert_eq!(t.m(u), 3);
}

#[test] fn gem_jammer() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Gem Jammer"); play_once(&mut t, "Gem Jammer", &[u], true);
    assert_eq!(kw(t.g(), u, Kw::Ganking), 1); t.mv(u, B1); run(&mut t, &[], true); assert_eq!(t.at(u), Some(B1));
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), u, Kw::Ganking), 0);
}

#[test] fn void_drone() {
    let mut t = lab(); t.hand(0, "Void Drone"); let n = free(&t, 0); play_once(&mut t, "Void Drone", &[], false);
    assert_eq!(n - free(&t, 0), 3);
    // From the deck it is not in hand, so it costs 2 less (3-2=1) on top of Void Rush's own 2 less.
    let mut t = lab(); t.deck(0, "Stupefy"); let d = t.deck(0, "Void Drone"); t.hand(0, "Void Rush");
    let n = free(&t, 0); play_once(&mut t, "Void Rush", &[d], true);
    assert_eq!(count(&t, 0, "Void Drone"), 1); assert_eq!(n - free(&t, 0), 2); // Rush 2 energy; Drone 0
}

#[test] fn angle_shot() {
    let mut t = lab(); let u = t.base(0, R); let e = t.base(0, "Edge of Night"); t.hand(0, "Angle Shot");
    cast(&mut t, "Angle Shot", &[u, e]); assert_eq!(t.g().o(e).host, u); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); let u = t.base(0, R); let e = t.base(0, "Edge of Night"); t.g.om(e).host = u; t.hand(0, "Angle Shot");
    cast(&mut t, "Angle Shot", &[u, e]); assert_eq!(t.g().o(e).host, NO);
    let mut t = lab(); let u = t.base(0, R); let mine = t.base(0, "Serrated Dirk"); let e = t.base(1, "Edge of Night"); t.base(1, R); t.hand(0, "Angle Shot");
    t.act("Play Angle Shot"); t.pick(u);
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(e)));
    if t.options().iter().any(|x| x.2 == Opt::Pick(mine)) { t.pick(mine); }
    run(&mut t, &[], true); assert_eq!((t.g().o(mine).host, t.g().o(e).host), (u, NO));
}

#[test] fn blast_corps_cadet() {
    let mut t = lab(); let d = t.put(1, "Pit Rookie", B0); let b = t.base(1, "Pit Rookie"); t.hand(0, "Blast Corps Cadet");
    t.act("Play Blast Corps Cadet"); run(&mut t, &[d], true); assert!(dead(&t, d) && !dead(&t, b));
    let mut t = lab(); let d = t.put(1, "Pit Rookie", B0); t.hand(0, "Blast Corps Cadet");
    play_once(&mut t, "Blast Corps Cadet", &[], false); assert!(!dead(&t, d));
}

#[test] fn minotaur_reckoner() {
    let mut t = lab(); t.base(0, "Minotaur Reckoner"); let u = t.put(0, R, B0); let e = t.put(1, R, B1);
    assert!(!t.options().iter().any(|x| x.2 == Opt::Move(u, BASE0)));
    assert!(!t.options().iter().any(|x| x.2 == Opt::Move(e, BASE1)));
}

#[test] fn sudden_storm() {
    let mut t = lab(); let u = t.put(1, R, B0); t.hand(0, "Sudden Storm");
    play_once(&mut t, "Sudden Storm", &[u], false); assert_eq!(t.g().o(u).damage, 2);
    let mut t = lab(); let a = t.base(0, R); t.put(1, "Recruit", B0); t.hand(0, "Sudden Storm");
    t.mv(a, B0); when(&mut t, "Play Sudden Storm");
    for _ in 0..12 { if t.kind() == Some(Dk::PayOptional) { t.act("No"); } else { break } }
    until(&mut t, &[a], true); assert!(dead(&t, a) || t.g().o(a).damage == 4);
}

#[test] fn void_hatchling() {
    let mut t = lab(); t.base(0, "Void Hatchling"); let s = t.base(0, "Apprentice Smith"); let g = t.deck(0, "Pack of Wonders");
    t.mv(s, B0); run(&mut t, &[], false); assert_eq!(zone(&t, g), Zone::Hand);
    let mut t = lab(); t.base(0, "Void Hatchling"); let s = t.base(0, "Apprentice Smith"); let g = t.deck(0, "Pack of Wonders");
    t.mv(s, B0); run(&mut t, &[g], true); assert_ne!(zone(&t, g), Zone::Hand);
}

#[test] fn assembly_rig() {
    let mut t = lab(); t.base(0, "Assembly Rig"); let u = t.trash(0, R);
    act(&mut t, "Assembly Rig"); run(&mut t, &[u], true);
    let m = find_on(&t, "Mech"); assert_eq!((t.m(m), t.at(m), t.g().o(m).exhausted), (3, Some(BASE0), true));
    assert_eq!(zone(&t, u), Zone::Deck);
}

#[test] fn piercing_light() {
    let mut t = lab(); let a = t.put(1, "Pit Rookie", B0); let b = t.put(1, "Pit Rookie", B1); t.hand(0, "Piercing Light");
    play_once(&mut t, "Piercing Light", &[a, b], false); assert!(dead(&t, a) && dead(&t, b));
    let mut t = lab(); let a = t.put(1, "Pit Rookie", B0); let b = t.base(1, "Pit Rookie"); t.hand(0, "Piercing Light");
    play_once(&mut t, "Piercing Light", &[a], false); assert!(dead(&t, a) && !dead(&t, b));
}

#[test] fn rell_magnetic() {
    let mut t = lab(); let r = t.base(0, "Rell, Magnetic"); assert_eq!(kw(t.g(), r, Kw::Tank), 1);
    let d = t.hand(0, "Serrated Dirk"); let e = t.put(1, "Recruit", B0);
    t.mv(r, B0); run(&mut t, &[d], true); assert_eq!(t.g().o(d).host, r); let _ = e;
}

#[test] fn rengar_pouncing() {
    let mut t = lab(); t.hand(0, "Rengar, Pouncing"); play_once(&mut t, "Rengar, Pouncing", &[], false);
    assert_eq!(t.at(find_on(&t, "Rengar, Pouncing")), Some(BASE0));
    let mut t = lab(); let a = t.base(0, R); t.put(1, "Recruit", B0); t.hand(0, "Rengar, Pouncing");
    t.mv(a, B0); when(&mut t, "Play Rengar, Pouncing");
    let v = t.options(); assert!(v.iter().any(|x| x.2 == Opt::At(B0))); t.opt(Opt::At(B0)); run(&mut t, &[], false);
    assert_eq!(t.at(find_on(&t, "Rengar, Pouncing")), Some(B0));
    assert_eq!(kw(t.g(), find_on(&t, "Rengar, Pouncing"), Kw::Assault), 2);
}

#[test] fn dunebreaker() {
    let mut t = lab(); t.hand(0, "Dunebreaker"); play_once(&mut t, "Dunebreaker", &[], false);
    assert!(!t.g().o(find_on(&t, "Dunebreaker")).exhausted);
    let mut t = lab(); t.hand(0, "Dunebreaker"); t.hand(0, R); t.hand(0, R); t.hand(0, R);
    play_once(&mut t, "Dunebreaker", &[], false); assert!(t.g().o(find_on(&t, "Dunebreaker")).exhausted);
    let mut t = lab(); t.put(1, "Dunebreaker", B0); pass_turn(&mut t, &[], true); assert_eq!(t.hand_n(1), 3);
}

#[test] fn lucian_gunslinger() {
    let mut t = lab(); let l = t.base(0, "Lucian, Gunslinger"); let e = t.put(1, "Recruit", B0);
    assert_eq!(t.m(l), 2); t.mv(l, B0); run(&mut t, &[e], true); assert!(dead(&t, e)); // Assault 1
}

#[test] fn deserts_call() {
    let mut t = lab(); t.hand(0, "Desert's Call"); play_once(&mut t, "Desert's Call", &[], false);
    assert_eq!(count(&t, 0, "Sand Soldier"), 1); let s = find_on(&t, "Sand Soldier");
    assert_eq!((t.m(s), t.g().o(s).exhausted), (2, true));
}

#[test] fn feral_strength() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Feral Strength"); play_once(&mut t, "Feral Strength", &[u], false);
    assert_eq!(t.m(u), 7); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn guardian_of_the_passage() {
    let mut t = lab(); t.put(1, "Guardian of the Passage", B0); let u = t.trash(1, R);
    pass_turn(&mut t, &[u], true); assert_eq!(zone(&t, u), Zone::Hand);
    let mut t = lab(); t.put(1, "Guardian of the Passage", B0); let u = t.trash(1, R);
    pass_turn(&mut t, &[], false); assert_eq!(zone(&t, u), Zone::Trash);
}

#[test] fn ribbon_dancer() {
    let mut t = lab(); let r = t.base(0, "Ribbon Dancer"); let u = t.base(0, R); let e = t.base(1, R);
    t.mv(r, B0); t.pick(u); run(&mut t, &[], true); assert_eq!((t.m(u), t.m(e)), (6, 5));
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn royal_entourage() {
    let mut t = lab(); let l = t.legend(0, "Sett, The Boss"); t.hand(0, "Royal Entourage");
    t.act("Play Royal Entourage"); t.act("Exhaust it"); run(&mut t, &[], true); assert!(t.g().o(l).exhausted);
    let mut t = lab(); let l = t.legend(0, "Sett, The Boss"); t.g.om(l).exhausted = true; t.hand(0, "Royal Entourage");
    t.act("Play Royal Entourage"); t.act("Ready it"); run(&mut t, &[], true); assert!(!t.g().o(l).exhausted);
}

#[test] fn thwonk() {
    let mut t = lab(); t.hand(0, "Thwonk!"); t.base(0, R); assert!(!t.can("Play Thwonk!"));
    let mut t = lab(); let a = t.base(0, R); t.put(1, "Recruit", B0); t.hand(0, "Thwonk!");
    t.mv(a, B0); when(&mut t, "Play Thwonk!");
    for _ in 0..12 { if t.kind() == Some(Dk::PayOptional) { t.act("No"); } else { break } }
    run(&mut t, &[a], false); assert!(t.g().o(a).stunned);
}

#[test] fn apprentice_smith() {
    let mut t = lab(); let s = t.base(0, "Apprentice Smith"); let g = t.deck(0, "Pack of Wonders");
    t.mv(s, B0); run(&mut t, &[], true); assert_eq!(zone(&t, g), Zone::Hand);
    let mut t = lab(); let s = t.base(0, "Apprentice Smith"); let u = t.deck(0, "Stupefy");
    t.mv(s, B0); run(&mut t, &[], true); assert_eq!(zone(&t, u), Zone::Deck); assert!(!t.g().pl[0].hand.contains(&u));
}

#[test] fn emperors_divide() {
    let mut t = lab(); let a = t.put(0, R, B0); let b = t.put(0, "Recruit", B0); let e = t.put(1, R, B0);
    t.hand(0, "Emperor's Divide"); play_once(&mut t, "Emperor's Divide", &[a, b], false);
    assert_eq!((t.at(a), t.at(b), t.at(e)), (Some(BASE0), Some(BASE0), Some(B0)));
}

#[test] fn legion_quartermaster() {
    let mut t = lab(); t.hand(0, "Legion Quartermaster"); assert!(!t.can("Play Legion Quartermaster"));
    let mut t = lab(); let g = t.base(0, "Pack of Wonders"); t.hand(0, "Legion Quartermaster");
    play_once(&mut t, "Legion Quartermaster", &[g], true); assert_eq!(zone(&t, g), Zone::Hand); assert_eq!(count(&t, 0, "Legion Quartermaster"), 1);
}

#[test] fn simian_ancestor() {
    let mut t = lab(); t.hand(0, "Rally the Troops"); t.hand(0, "Simian Ancestor");
    play_once(&mut t, "Rally the Troops", &[], false); play_once(&mut t, "Simian Ancestor", &[], false);
    let u = find_on(&t, "Simian Ancestor"); assert_eq!(t.g().o(u).buffs, 1); assert!(!t.g().o(u).exhausted);
}

#[test] fn stellacorn_herder() {
    let mut t = lab(); let s = t.base(0, "Stellacorn Herder"); t.mv(s, B0); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 1);
}

#[test] fn azir_ascendant() {
    let mut t = lab(); let a = t.base(0, "Azir, Ascendant"); let u = t.put(0, R, B0);
    act(&mut t, "Azir, Ascendant"); run(&mut t, &[u], false);
    assert_eq!((t.at(a), t.at(u)), (Some(B0), Some(BASE0)));
    assert!(!t.options().iter().any(|x| x.1.starts_with("Azir")));
}

#[test] fn heart_of_dark_ice() {
    let mut t = lab(); t.base(0, "Heart of Dark Ice"); let u = t.base(0, R);
    act(&mut t, "Heart of Dark Ice"); run(&mut t, &[u], true); assert_eq!(t.m(u), 8);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn jax_unmatched() {
    let mut t = lab(); t.base(0, "Jax, Unmatched"); assert_eq!(kw(t.g(), find_on(&t, "Jax, Unmatched"), Kw::Deflect), 1);
    let u = t.base(0, R); t.hand(0, "Serrated Dirk");
    play_once(&mut t, "Serrated Dirk", &[u], true); assert_eq!(t.g().o(find_on(&t, "Serrated Dirk")).host, u);
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Serrated Dirk");
    play_once(&mut t, "Serrated Dirk", &[], false); assert_eq!(t.g().o(find_on(&t, "Serrated Dirk")).host, NO); let _ = u;
}

#[test] fn needlessly_large_yordle() {
    let mut t = lab(); t.hand(0, "Needlessly Large Yordle"); let n = free(&t, 0); let r = t.g().pl[0].runes.len();
    play_once(&mut t, "Needlessly Large Yordle", &[], false);
    assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (10, 3));
    let y = find_on(&t, "Needlessly Large Yordle"); assert_eq!((kw(t.g(), y, Kw::Shield), kw(t.g(), y, Kw::Tank)), (5, 1));
    let mut t = lab(); t.hand(0, "Needlessly Large Yordle"); t.put(0, R, B0);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false);
    let n = free(&t, 0); let r = t.g().pl[0].runes.len();
    play_once(&mut t, "Needlessly Large Yordle", &[], false);
    assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (8, 2));
}

#[test] fn bubble_bot() {
    let mut t = lab(); let m = t.base(0, "Mech"); t.g.om(m).exhausted = true; t.hand(0, "Bubble Bot");
    play_once(&mut t, "Bubble Bot", &[m], true); assert!(!t.g().o(m).exhausted);
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).exhausted = true; t.hand(0, "Bubble Bot");
    t.act("Play Bubble Bot");
    for _ in 0..8 { if t.kind() == Some(Dk::PayOptional) { t.act("No"); } else { break } }
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(u))); run(&mut t, &[], false);
}

#[test] fn chemtech_cask() {
    let mut t = lab(); let c = t.base(1, "Chemtech Cask"); t.hand(1, "Stupefy"); t.hand(0, "Hextech Ray");
    let u = t.put(1, "Pit Rookie", B0); t.act("Play Hextech Ray"); until(&mut t, &[u], true);
    when(&mut t, "Play Stupefy"); run(&mut t, &[u], true);
    assert_eq!(count(&t, 1, "Gold"), 1); assert!(t.g().o(c).exhausted); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
    let mut t = lab(); t.base(1, "Chemtech Cask"); t.hand(1, "Stupefy"); t.hand(0, "Hextech Ray");
    let u = t.put(1, "Pit Rookie", B0); t.act("Play Hextech Ray"); until(&mut t, &[u], true);
    when(&mut t, "Play Stupefy"); run(&mut t, &[u], false); assert_eq!(count(&t, 1, "Gold"), 0);
}

#[test] fn forecaster() {
    let mut t = lab(); t.base(0, "Forecaster"); let m = t.base(0, "Mech"); let u = t.base(0, R);
    assert!(kw(t.g(), m, Kw::Vision) > 0); assert_eq!(kw(t.g(), u, Kw::Vision), 0);
}

#[test] fn frigid_touch() {
    let mut t = lab(); let u = t.base(1, R); t.hand(0, "Frigid Touch"); play_once(&mut t, "Frigid Touch", &[u], false);
    assert_eq!(t.m(u), 3); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn frostcoat_cub() {
    let mut t = lab(); let u = t.base(1, R); t.hand(0, "Frostcoat Cub"); t.act("Play Frostcoat Cub"); run(&mut t, &[u], true);
    assert_eq!(t.m(u), 3);
    let mut t = lab(); let u = t.base(1, R); t.hand(0, "Frostcoat Cub"); play_once(&mut t, "Frostcoat Cub", &[], false);
    assert_eq!(t.m(u), 5);
}

#[test] fn gearhead() {
    let mut t = lab(); let g = t.base(0, "Gearhead"); let e = t.base(0, "Edge of Night"); t.g.om(e).host = g;
    assert_eq!(t.m(g), 7);
    let mut t = lab(); t.hand(0, "Gearhead"); play_once(&mut t, "Gearhead", &[], false);
    assert!(t.g().o(find_on(&t, "Gearhead")).exhausted);
    let mut t = lab(); t.hand(0, "Gearhead"); t.act("Play Gearhead"); run(&mut t, &[], true);
    assert!(!t.g().o(find_on(&t, "Gearhead")).exhausted);
}

#[test] fn plundering_poro() {
    let mut t = lab(); let p = t.base(0, "Plundering Poro"); t.mv(p, B0); run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Gold"), 1); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
    let mut t = lab(); t.put(0, R, B0); let p = t.base(0, "Plundering Poro"); t.mv(p, B0); run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Gold"), 0);
}

#[test] fn wages_of_pain() {
    let mut t = lab(); let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Wages of Pain");
    play_once(&mut t, "Wages of Pain", &[u], false);
    assert!(dead(&t, u)); assert_eq!(count(&t, 0, "Gold"), 1); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
}

#[test] fn breakneck_mech() {
    let mut t = lab(); t.hand(0, "Breakneck Mech"); play_once(&mut t, "Breakneck Mech", &[], false);
    let b = find_on(&t, "Breakneck Mech"); assert!(t.g().o(b).exhausted);
    assert!(kw(t.g(), b, Kw::Deflect) > 0 && kw(t.g(), b, Kw::Ganking) > 0);
    let mut t = lab(); t.base(0, "Mech"); t.hand(0, "Breakneck Mech"); play_once(&mut t, "Breakneck Mech", &[], false);
    assert!(!t.g().o(find_on(&t, "Breakneck Mech")).exhausted);
    let m = find_on(&t, "Mech"); assert!(kw(t.g(), m, Kw::Deflect) > 0 && kw(t.g(), m, Kw::Ganking) > 0);
}
