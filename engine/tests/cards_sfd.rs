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

#[test] fn dropboarder() {
    let mut t = lab(); t.hand(0, "Dropboarder"); play_once(&mut t, "Dropboarder", &[], false);
    assert!(t.g().o(find_on(&t, "Dropboarder")).exhausted);
    let mut t = lab(); t.base(0, "Pack of Wonders"); t.hand(0, "Dropboarder"); play_once(&mut t, "Dropboarder", &[], false);
    assert!(t.g().o(find_on(&t, "Dropboarder")).exhausted);
    let mut t = lab(); t.base(0, "Pack of Wonders"); t.base(0, "Gold"); t.hand(0, "Dropboarder"); play_once(&mut t, "Dropboarder", &[], false);
    assert!(!t.g().o(find_on(&t, "Dropboarder")).exhausted);
}

#[test] fn prize_of_progress() {
    let mut t = lab(); let p = t.base(0, "Prize of Progress"); t.base(0, "Heart of Dark Ice"); let u = t.base(0, R);
    act(&mut t, "Heart of Dark Ice"); run(&mut t, &[u], true); assert_eq!(t.m(p), 4);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(p), 3);
}

#[test] fn production_surge() {
    let mut t = lab(); t.hand(0, "Production Surge"); let n = free(&t, 0); let r = t.g().pl[0].runes.len();
    play_once(&mut t, "Production Surge", &[], false);
    assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len(), t.hand_n(0)), (4, 1, 1));
    let m = find_on(&t, "Mech"); assert_eq!((t.m(m), t.at(m), t.g().o(m).exhausted), (3, Some(BASE0), true));
    let mut t = lab(); t.base(0, "Mech"); t.hand(0, "Production Surge"); let n = free(&t, 0);
    play_once(&mut t, "Production Surge", &[], false); assert_eq!(n - free(&t, 0), 2);
}

#[test] fn rocket_barrage() {
    let mut t = lab(); let b = t.base(1, "Pit Rookie"); let f = t.put(1, "Pit Rookie", B0); t.hand(0, "Rocket Barrage");
    play_once(&mut t, "Rocket Barrage", &[b], false); assert!(dead(&t, b) && !dead(&t, f));
    let mut t = lab(); let g = t.base(1, "Pack of Wonders"); t.hand(0, "Rocket Barrage");
    play_once(&mut t, "Rocket Barrage", &[g], false); assert!(dead(&t, g));
}

#[test] fn bard_mercurial() {
    let mut t = lab(); t.legend(0, "Sett, The Boss"); t.base(0, R); t.hand(0, "Bard, Mercurial");
    play_once(&mut t, "Bard, Mercurial", &[], false); assert_eq!(t.at(find_on(&t, R)), Some(BASE0));
    let mut t = lab(); let l = t.legend(0, "Rumble, Mechanized Menace"); let u = t.base(0, R); t.hand(0, "Bard, Mercurial");
    t.act("Play Bard, Mercurial"); t.act("Yes"); run(&mut t, &[u], true);
    assert!(t.g().o(l).exhausted); assert_eq!(t.at(u), Some(B0));
}

#[test] fn card_sharp() {
    let mut t = lab(); t.hand(0, "Card Sharp"); t.act("Play Card Sharp"); run(&mut t, &[], true);
    assert_eq!((count(&t, 0, "Gold"), count(&t, 1, "Gold")), (2, 1));
    let mut t = lab(); t.hand(0, "Card Sharp"); t.act("Play Card Sharp");
    t.act("Yes"); t.act("No"); run(&mut t, &[], false); assert_eq!((count(&t, 0, "Gold"), count(&t, 1, "Gold")), (1, 0));
    let mut t = lab(); t.hand(0, "Card Sharp"); play_once(&mut t, "Card Sharp", &[], false);
    assert_eq!((count(&t, 0, "Gold"), count(&t, 1, "Gold")), (0, 0));
}

#[test] fn ezreal_dashing() {
    let mut t = lab(); let z = t.base(0, "Ezreal, Dashing"); let e = t.put(1, "Recruit", B0);
    t.mv(z, B0); run(&mut t, &[e], true); assert!(dead(&t, e) && !dead(&t, z));
    act(&mut t, "Ezreal, Dashing"); run(&mut t, &[], true); assert_eq!(t.at(z), Some(BASE0));
}

#[test] fn hextech_anomaly() {
    let mut t = lab(); t.base(0, "Hextech Anomaly"); t.hand(0, "Feral Strength"); let u = t.base(0, R);
    act(&mut t, "Hextech Anomaly"); t.act("2"); run(&mut t, &[], true);
    assert!(t.g().o(find_on(&t, "Hextech Anomaly")).exhausted);
    let n = free(&t, 0); play_once(&mut t, "Feral Strength", &[u], false); assert_eq!(n - free(&t, 0), 0); assert_eq!(t.m(u), 7);
}

#[test] fn jayce_man_of_progress() {
    let mut t = lab(); let g = t.base(0, "Pack of Wonders"); t.hand(0, "Jayce, Man of Progress"); t.hand(0, "Pack of Wonders");
    t.act("Play Jayce, Man of Progress"); run(&mut t, &[g], true); assert!(dead(&t, g));
    let n = free(&t, 0); play_once(&mut t, "Pack of Wonders", &[], false); assert_eq!(n - free(&t, 0), 0);
    let mut t = lab(); t.base(1, "Pack of Wonders"); t.hand(0, "Jayce, Man of Progress");
    t.act("Play Jayce, Man of Progress"); assert!(!t.options().iter().any(|x| x.1.contains("Pack"))); run(&mut t, &[], false);
}

#[test] fn ornn_forge_god() {
    let mut t = lab(); let o = t.base(0, "Ornn, Forge God"); assert_eq!((t.m(o), kw(t.g(), o, Kw::Deflect)), (4, 2));
    t.base(0, "Pack of Wonders"); t.base(0, "Gold"); assert_eq!(t.m(o), 6);
}

#[test] fn premonition() {
    let mut t = lab(); t.hand(0, "Premonition"); play_once(&mut t, "Premonition", &[], false); assert_eq!(t.hand_n(0), 3);
}

#[test] fn renata_glasc_mastermind() {
    let mut t = lab(); t.base(0, "Renata Glasc, Mastermind");
    assert!(!t.options().iter().any(|x| x.1.starts_with("Renata")));
    let mut t = lab(); t.put(0, "Renata Glasc, Mastermind", B0);
    act(&mut t, "Renata Glasc, Mastermind: Draw"); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); t.put(0, "Renata Glasc, Mastermind", B0);
    act(&mut t, "Renata Glasc, Mastermind: Score"); run(&mut t, &[], true);
    assert_eq!(t.score(0), 1); assert!(t.g().o(find_on(&t, "Renata Glasc, Mastermind")).exhausted);
}

#[test] fn rumble_scrapper() {
    let mut t = lab(); let r = t.base(0, "Rumble, Scrapper"); let m = t.base(0, "Mech"); let u = t.base(0, R);
    assert_eq!((t.m(r), t.m(m), t.m(u)), (5, 4, 5));
    let mut t = lab(); t.put(1, "Rumble, Scrapper", B0); pass_turn(&mut t, &[], true);
    let m = find_on(&t, "Mech"); assert_eq!((t.at(m), t.m(m), t.g().o(m).exhausted), (Some(BASE1), 4, true));
}

#[test] fn the_zero_drive() {
    let mut t = lab(); let u = t.put(0, "Recruit", B0); let d = t.base(0, "The Zero Drive"); t.g.om(d).host = u;
    t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[u]);
    assert!(zone(&t, u) == Zone::Banish || dead(&t, u));
}

#[test] fn buhru_captain() {
    let mut t = lab(); t.hand(0, "Buhru Captain"); play_once(&mut t, "Buhru Captain", &[], false);
    let c = find_on(&t, "Buhru Captain"); assert_eq!((t.g().o(c).buffs, t.hand_n(0)), (0, 0));
    let mut t = lab(); t.hand(0, "Buhru Captain"); t.act("Play Buhru Captain"); t.act("Yes"); t.act("Draw 1"); run(&mut t, &[], true);
    assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); t.hand(0, "Buhru Captain"); t.act("Play Buhru Captain"); t.act("Yes"); t.act("Buff this"); run(&mut t, &[], true);
    assert_eq!(t.g().o(find_on(&t, "Buhru Captain")).buffs, 1);
}

#[test] fn dauntless_vanguard() {
    let mut t = lab(); t.put(1, "Recruit", B0); t.hand(0, "Dauntless Vanguard");
    t.act("Play Dauntless Vanguard"); assert!(t.options().iter().any(|x| x.2 == Opt::At(B0))); t.opt(Opt::At(B0)); run(&mut t, &[], false);
    assert_eq!(t.at(find_on(&t, "Dauntless Vanguard")), Some(B0));
    let mut t = lab(); t.hand(0, "Dauntless Vanguard"); t.act("Play Dauntless Vanguard");
    assert!(!t.options().iter().any(|x| x.2 == Opt::At(B0)));
    if t.options().iter().any(|x| x.2 == Opt::At(BASE0)) { t.opt(Opt::At(BASE0)); }
    run(&mut t, &[], false); assert_eq!(t.at(find_on(&t, "Dauntless Vanguard")), Some(BASE0));
}

#[test] fn direwing() {
    let mut t = lab(); t.hand(0, "Direwing"); play_once(&mut t, "Direwing", &[], false);
    assert!(t.g().o(find_on(&t, "Direwing")).exhausted);
    let mut t = lab(); t.base(0, "Blazing Scorcher"); t.hand(0, "Direwing"); play_once(&mut t, "Direwing", &[], false);
    assert!(!t.g().o(find_on(&t, "Direwing")).exhausted);
}

#[test] fn sea_monkey() {
    let mut t = lab(); t.hand(0, "Sea Monkey"); play_once(&mut t, "Sea Monkey", &[], false);
    assert_eq!(t.g().o(find_on(&t, "Sea Monkey")).buffs, 0);
    let mut t = lab(); t.hand(0, "Sea Monkey"); t.act("Play Sea Monkey"); run(&mut t, &[], true);
    assert_eq!(t.g().o(find_on(&t, "Sea Monkey")).buffs, 1);
}

#[test] fn yordle_explorer() {
    let mut t = lab(); let y = t.base(0, "Yordle Explorer"); t.hand(0, "Stupefy"); t.hand(0, "Premonition");
    play_once(&mut t, "Stupefy", &[y], false); assert_eq!(t.hand_n(0), 2); // Premonition + Stupefy's draw
    play_once(&mut t, "Premonition", &[], false); assert_eq!(t.hand_n(0), 5); // -1 Premonition +3 + Yordle draw
}

#[test] fn fae_dragon() {
    let mut t = lab(); let a = t.base(0, R); let b = t.base(0, "Recruit"); t.hand(0, "Fae Dragon");
    t.act("Play Fae Dragon"); run(&mut t, &[a, b], true);
    assert_eq!((t.g().o(a).buffs, t.g().o(b).buffs), (1, 1));
    t.mv(a, B0); run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Gold"), 1); assert_eq!(t.g().o(a).buffs, 0);
}

#[test] fn jaull_fish() {
    let mut t = lab(); t.hand(0, "Jaull-Fish"); let n = free(&t, 0); let r = t.g().pl[0].runes.len();
    play_once(&mut t, "Jaull-Fish", &[], false); assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (7, 2));
    let mut t = lab(); t.base(0, R); t.hand(0, "Jaull-Fish"); let n = free(&t, 0);
    play_once(&mut t, "Jaull-Fish", &[], false); assert_eq!(n - free(&t, 0), 5);
}

#[test] fn petricite_monument() {
    let mut t = lab(); t.base(0, "Petricite Monument"); let u = t.base(0, R); let e = t.base(1, R);
    assert_eq!((kw(t.g(), u, Kw::Deflect), kw(t.g(), e, Kw::Deflect)), (1, 0));
    let p = find_on(&t, "Petricite Monument"); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert!(dead(&t, p));
}

#[test] fn show_of_strength() {
    let mut t = lab(); t.hand(0, "Show of Strength"); play_once(&mut t, "Show of Strength", &[], false); assert_eq!(t.hand_n(0), 0);
    let mut t = lab(); t.base(0, R); t.base(0, R); t.hand(0, "Show of Strength"); play_once(&mut t, "Show of Strength", &[], false); assert_eq!(t.hand_n(0), 2);
}

#[test] fn strike_down() {
    let mut t = lab(); let a = t.base(0, R); let e = t.base(0, "Edge of Night"); t.g.om(e).host = a; let d = t.base(1, R);
    t.hand(0, "Strike Down"); play_once(&mut t, "Strike Down", &[a, d], true);
    assert!(dead(&t, d)); assert_eq!(t.g().o(e).host, NO);
}

#[test] fn fiora_peerless() {
    let mut t = lab(); let f = t.base(0, "Fiora, Peerless"); t.put(1, R, B0);
    t.mv(f, B0); run(&mut t, &[], false); assert!(!dead(&t, f)); // 1v1 doubles 3 to 6 vs 5
    let mut t = lab(); let f = t.base(0, "Fiora, Peerless"); t.put(1, R, B0); t.put(1, "Recruit", B0);
    t.mv(f, B0); run(&mut t, &[], false); assert!(dead(&t, f)); // not 1v1, 3 vs 5+1
}

#[test] fn here_to_help() {
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Here to Help"); let ram = t.hand(0, R);
    let n = free(&t, 0); t.act("Play Here to Help"); t.pick(ram); run(&mut t, &[], true);
    assert_eq!(t.at(ram), Some(B0)); assert_eq!(n - free(&t, 0), 3); // Help 2, Ram 5-1(played)-3(help)=1
}

#[test] fn kato_the_arm() {
    let mut t = lab(); let k = t.base(0, "Kato the Arm"); let u = t.base(0, R); let e = t.base(1, R);
    assert_eq!(kw(t.g(), k, Kw::Deflect), 1); t.mv(k, B0); t.pick(u); run(&mut t, &[], true);
    assert_eq!((t.m(u), kw(t.g(), u, Kw::Deflect)), (8, 1)); assert_eq!(kw(t.g(), e, Kw::Deflect), 0);
    pass_turn(&mut t, &[], false); assert_eq!((t.m(u), kw(t.g(), u, Kw::Deflect)), (5, 0));
}

#[test] fn lucian_merciless() {
    let mut t = lab(); let l = t.base(0, "Lucian, Merciless"); t.g.om(l).exhausted = true; t.hand(0, "Relentless Pursuit");
    t.act("Play Relentless Pursuit"); t.opt(Opt::At(B0)); run(&mut t, &[], false);
    assert_eq!(t.at(l), Some(B0)); assert_eq!(t.score(0), 1); assert!(!t.g().o(l).exhausted);
}

#[test] fn marching_orders() {
    let mut t = lab(); let a = t.base(0, R); let b = t.put(1, "Pit Rookie", B0); let c = t.base(1, "Pit Rookie"); t.hand(0, "Marching Orders");
    play_once(&mut t, "Marching Orders", &[a, b], false);
    assert!(dead(&t, b) && !dead(&t, a) && !dead(&t, c)); assert_eq!(t.g().o(a).damage, 2);
}

#[test] fn ancient_henge() {
    let mut t = lab(); t.base(0, "Ancient Henge"); t.hand(0, "Premonition");
    act(&mut t, "Ancient Henge"); t.act("3"); run(&mut t, &[], true);
    assert!(t.g().o(find_on(&t, "Ancient Henge")).exhausted);
    let r = t.g().pl[0].runes.len(); play_once(&mut t, "Premonition", &[], false);
    assert_eq!(t.g().pl[0].runes.len(), r); assert_eq!(t.hand_n(0), 3);
}

#[test] fn jax_unrelenting() {
    let mut t = lab(); let j = t.base(0, "Jax, Unrelenting"); let e = t.base(0, "Serrated Dirk"); t.deck(0, "Stupefy");
    act(&mut t, "Serrated Dirk"); run(&mut t, &[j], true); assert_eq!(t.g().o(e).host, j); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); let j = t.base(0, "Jax, Unrelenting"); t.base(0, "Serrated Dirk"); t.deck(0, "Stupefy");
    act(&mut t, "Serrated Dirk"); run(&mut t, &[j], false); assert_eq!(t.hand_n(0), 0);
}

#[test] fn sivir_ambitious() {
    let mut t = lab(); let s = t.base(0, "Sivir, Ambitious"); assert_eq!(kw(t.g(), s, Kw::Deflect), 2);
    t.put(1, "Recruit", B0); let e = t.put(1, R, B1);
    t.mv(s, B0); run(&mut t, &[e], true); assert!(dead(&t, e));
    let mut t = lab(); let s = t.base(0, "Sivir, Ambitious"); t.put(1, R, B0); t.put(1, "Recruit", B1);
    t.mv(s, B0); run(&mut t, &[], false); assert_eq!(count(&t, 1, "Recruit"), 1);
    let ram_pw = {
        let mut t = lab(); let r = t.base(0, R); t.hand(1, "Stupefy");
        pass_turn(&mut t, &[], false); let n = t.g().pl[1].runes.len(); cast(&mut t, "Stupefy", &[r]); n - t.g().pl[1].runes.len()
    };
    let mut t = lab(); let s = t.base(0, "Sivir, Ambitious"); t.hand(1, "Stupefy");
    pass_turn(&mut t, &[], false); let n = t.g().pl[1].runes.len(); cast(&mut t, "Stupefy", &[s]);
    assert_eq!(n - t.g().pl[1].runes.len(), ram_pw + 2);
}

#[test] fn black_market_broker() {
    let mut t = lab(); t.put(0, "Recruit", B0); t.base(0, "Black Market Broker"); t.hidden(0, "Tideturner", 0);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false);
    t.act("Play Tideturner from hidden"); run(&mut t, &[], false);
    assert_eq!(count(&t, 0, "Gold"), 1); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
    let mut t = lab(); t.hand(0, "Black Market Broker"); play_once(&mut t, "Black Market Broker", &[], false);
    assert_eq!(count(&t, 0, "Gold"), 0);
}

#[test] fn called_shot() {
    let mut t = lab(); let a = t.deck(0, "Stupefy"); let b = t.deck(0, R); t.hand(0, "Called Shot");
    play_once(&mut t, "Called Shot", &[b], false);
    assert!(t.g().pl[0].hand.contains(&b)); assert_eq!(zone(&t, a), Zone::Deck); assert!(!t.g().pl[0].hand.contains(&a));
}

#[test] fn corrupt_enforcer() {
    let mut t = lab(); let c = t.base(0, "Corrupt Enforcer"); let d = t.hand(0, "Stupefy"); t.put(1, "Recruit", B0);
    t.mv(c, B0); run(&mut t, &[d], true); assert_eq!(zone(&t, d), Zone::Trash); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); let c = t.base(0, "Corrupt Enforcer"); t.hand(0, "Stupefy"); t.put(0, "Recruit", B0);
    t.mv(c, B0); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 0);
}

#[test] fn fae_porter() {
    let mut t = lab(); let f = t.base(0, "Fae Porter"); let u = t.base(0, R); t.put(0, "Recruit", B0);
    t.mv(f, B0); run(&mut t, &[u], true); assert_eq!(t.at(u), Some(B0));
    let mut t = lab(); let f = t.base(0, "Fae Porter"); let u = t.base(0, R); t.put(0, "Recruit", B0);
    t.mv(f, B0); run(&mut t, &[], false); assert_eq!(t.at(u), Some(BASE0));
}

#[test] fn loyal_pup() {
    let mut t = lab(); t.put(0, R, B0); let p = t.base(0, "Loyal Pup"); let a = t.base(1, R);
    pass_turn(&mut t, &[], false); t.mv(a, B0); run(&mut t, &[], true); assert_eq!(t.at(p), Some(B0));
    let mut t = lab(); t.put(0, R, B0); let p = t.base(0, "Loyal Pup"); let a = t.base(1, R);
    pass_turn(&mut t, &[], false); t.mv(a, B0); run(&mut t, &[], false); assert_eq!(t.at(p), Some(BASE0));
}

#[test] fn overzealous_fan() {
    let mut t = lab(); let f = t.put(0, "Overzealous Fan", B0); let a = t.base(1, R);
    pass_turn(&mut t, &[], false); t.mv(a, B0); run(&mut t, &[], true); assert!(dead(&t, f)); assert_eq!(t.at(a), Some(BASE1));
    let mut t = lab(); let f = t.put(0, "Overzealous Fan", B0); let a = t.base(1, "Recruit");
    pass_turn(&mut t, &[], false); t.mv(a, B0); run(&mut t, &[], false); assert!(!dead(&t, f));
}

#[test] fn temptation() {
    let mut t = lab(); let e = t.put(1, R, B0); let c = t.base(1, "Recruit"); t.hand(0, "Temptation");
    play_once(&mut t, "Temptation", &[e], false); assert_eq!(t.at(e), Some(BASE1)); let _ = c;
    let mut t = lab(); t.put(1, R, B0); t.hand(0, "Temptation");
    assert!(!t.can("Play Temptation"));
}

#[test] fn treasure_hunter() {
    let mut t = lab(); let u = t.base(0, "Treasure Hunter"); t.put(0, "Recruit", B0);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(count(&t, 0, "Gold"), 1); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
    let mut t = lab(); t.base(0, "Treasure Hunter"); assert_eq!(count(&t, 0, "Gold"), 0);
}
#[test] fn ancient_warmonger() {
    let mut t = lab(); let w = t.put(0, "Ancient Warmonger", B0); t.put(1, "Recruit", B0); t.put(1, "Recruit", B0);
    assert_eq!((kw(t.g(), w, Kw::Assault), t.m(w)), (2, 4));
    let mut t = lab(); let w = t.base(0, "Ancient Warmonger"); assert_eq!((kw(t.g(), w, Kw::Assault), t.m(w)), (0, 4));
    let mut t = lab(); t.hand(0, "Ancient Warmonger"); play_once(&mut t, "Ancient Warmonger", &[], false); assert!(t.g().o(find_on(&t, "Ancient Warmonger")).exhausted);
    let mut t = lab(); t.hand(0, "Ancient Warmonger"); t.act("Play Ancient Warmonger"); run(&mut t, &[], true); assert!(!t.g().o(find_on(&t, "Ancient Warmonger")).exhausted);
}
#[test] fn factory_recall() {
    let mut t = lab(); let g = t.base(1, "Pack of Wonders"); t.hand(0, "Factory Recall"); cast(&mut t, "Factory Recall", &[g]); assert_eq!(zone(&t, g), Zone::Hand); assert!(t.g().pl[1].hand.contains(&g));
    let mut t = lab(); let g = t.base(0, "Pack of Wonders"); t.hand(0, "Factory Recall"); cast(&mut t, "Factory Recall", &[g]); assert_eq!(zone(&t, g), Zone::Hand); assert!(t.g().pl[0].hand.contains(&g));
}
#[test] fn harpoon_squad() {
    let mut t = lab(); let u = t.put(0, "Harpoon Squad", B0); t.mv(u, BASE0); run(&mut t, &[], true); assert_eq!(t.m(u), 6); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 4);
    let mut t = lab(); let u = t.base(0, "Harpoon Squad"); t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.m(u), 4);
}
#[test] fn windsinger() {
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Windsinger"); assert!(t.options().iter().any(|x| x.1.starts_with("Hide Windsinger")));
    let mut t = lab(); let p = t.put(1, "Pit Rookie", B0); let r = t.put(1, R, B1); t.hand(0, "Windsinger");
    t.put(1, "Pit Rookie", B1);
    t.act("Play Windsinger"); for _ in 0..8 { if t.options().iter().any(|x| matches!(x.2, Opt::Pick(_))) { break } if t.kind() == Some(Dk::PayOptional) { t.act("No"); } else { let v = t.options(); t.opt(v.iter().find(|x| x.2 == Opt::At(BASE0)).map(|x| x.2).unwrap_or(v[0].2)); } }
    let w = find_on(&t, "Windsinger"); assert!(t.options().iter().any(|x| x.2 == Opt::Pick(p))); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(r) || x.2 == Opt::Pick(w)));
    t.pick(p); run(&mut t, &[], true); assert_eq!(zone(&t, p), Zone::Hand);
    let mut t = lab(); let p = t.put(1, "Pit Rookie", B0); t.hand(0, "Windsinger"); play_once(&mut t, "Windsinger", &[], false); assert_eq!(t.at(p), Some(B0));
}
#[test] fn irelia_graceful() {
    let mut t = lab(); let i = t.base(0, "Irelia, Graceful"); t.hand(0, "Discipline"); let n = free(&t, 0); cast(&mut t, "Discipline", &[i]); assert_eq!(n - free(&t, 0), 1);
    let mut t = lab(); t.base(0, "Irelia, Graceful"); let u = t.base(0, R); t.hand(0, "Discipline"); let n = free(&t, 0); cast(&mut t, "Discipline", &[u]); assert_eq!(n - free(&t, 0), 2);
    let mut t = lab(); t.base(0, "Irelia, Graceful"); t.hand(0, "Salvage"); let n = free(&t, 0); cast(&mut t, "Salvage", &[]); assert_eq!(n - free(&t, 0), 2);
    // no 0-energy spell that chooses a unit
}
#[test] fn jae_medarda() {
    let mut t = lab(); let j = t.base(0, "Jae Medarda"); t.hand(0, "Cleave"); cast(&mut t, "Cleave", &[j]); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); t.base(0, "Jae Medarda"); let u = t.base(0, R); t.hand(0, "Cleave"); cast(&mut t, "Cleave", &[u]); assert_eq!(t.hand_n(0), 0);
    let mut t = lab(); let j = t.base(0, "Jae Medarda"); t.hand(0, "Feral Strength"); play_once(&mut t, "Feral Strength", &[j], false); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); let j = t.base(0, "Jae Medarda"); t.hand(0, "Discipline"); cast(&mut t, "Discipline", &[j]); assert_eq!(t.hand_n(0), 2);
}
#[test] fn sivir_mercenary() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Punch First"); t.hand(0, "Sivir, Mercenary"); cast(&mut t, "Punch First", &[u]); play_once(&mut t, "Sivir, Mercenary", &[], false);
    let s = find_on(&t, "Sivir, Mercenary"); assert_eq!((t.m(s), kw(t.g(), s, Kw::Ganking)), (6, 1));
    let mut t = lab(); t.hand(0, "Sivir, Mercenary"); play_once(&mut t, "Sivir, Mercenary", &[], false);
    let s = find_on(&t, "Sivir, Mercenary"); assert_eq!((t.m(s), kw(t.g(), s, Kw::Ganking)), (4, 0));
}
#[test] fn spirit_wheel() {
    let mut t = lab(); let w = t.base(0, "Spirit Wheel"); let u = t.base(0, R); t.hand(0, "Feral Strength"); play_once(&mut t, "Feral Strength", &[u], true);
    assert_eq!(t.hand_n(0), 1); assert!(t.g().o(w).exhausted);
    let mut t = lab(); let w = t.base(0, "Spirit Wheel"); let u = t.base(0, R); t.hand(0, "Feral Strength"); play_once(&mut t, "Feral Strength", &[u], false);
    assert_eq!(t.hand_n(0), 0); assert!(!t.g().o(w).exhausted);
    let mut t = lab(); let w = t.base(0, "Spirit Wheel"); let e = t.base(1, R); t.hand(0, "Feral Strength"); play_once(&mut t, "Feral Strength", &[e], true);
    assert_eq!(t.hand_n(0), 0); assert!(!t.g().o(w).exhausted);
}
#[test] fn downwell() {
    let mut t = lab(); let a = t.put(0, R, B0); let g = t.base(1, "Pack of Wonders"); let k = t.put(0, "Recruit", B0); t.hand(0, "Downwell"); play_once(&mut t, "Downwell", &[], false);
    assert_eq!((zone(&t, a), zone(&t, g)), (Zone::Hand, Zone::Hand)); assert!(t.g().pl[0].hand.contains(&a) && t.g().pl[1].hand.contains(&g)); assert!(!t.g().on_board(k));
}
#[test] fn last_rites() {
    let mut t = lab(); let u = t.base(0, R); let e = t.base(0, "Last Rites"); let (a, b) = (t.trash(0, "Stupefy"), t.trash(0, "Cleave"));
    act(&mut t, "Last Rites"); run(&mut t, &[u, a, b], true); assert_eq!((t.g().o(e).host, t.m(u)), (u, 7)); assert_eq!((zone(&t, a), zone(&t, b)), (Zone::Deck, Zone::Deck));
}
#[test] fn bonds_of_strength() {
    let mut t = lab(); t.base(0, R); t.hand(0, "Bonds of Strength"); assert!(!t.can("Play Bonds of Strength"));
    let mut t = lab(); let (a, b) = (t.base(0, R), t.base(0, "Recruit")); let e = t.base(1, R); t.hand(0, "Bonds of Strength");
    play_once(&mut t, "Bonds of Strength", &[a, b], false);
    assert_eq!((t.m(a), t.m(b), t.m(e)), (6, 2, 5));
    pass_turn(&mut t, &[], false); assert_eq!((t.m(a), t.m(b)), (5, 1));
}
#[test] fn eminent_benefactor() {
    let mut t = lab(); t.put(1, "Eminent Benefactor", B0); pass_turn(&mut t, &[], true);
    assert_eq!(count(&t, 1, "Gold"), 2); assert!(t.g().gears().filter(|&o| t.g().c(o).name == "Gold").all(|o| t.g().o(o).exhausted));
}
#[test] fn honest_broker() {
    let mut t = lab(); let u = t.put(1, "Honest Broker", B0); t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[u]);
    assert!(dead(&t, u)); assert_eq!(count(&t, 1, "Gold"), 1); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
}
#[test] fn royal_guard() {
    let mut t = lab(); t.hand(0, "Royal Guard"); play_once(&mut t, "Royal Guard", &[], false);
    let s = find_on(&t, "Sand Soldier"); assert_eq!((t.at(s), t.m(s), t.g().o(s).exhausted), (Some(BASE0), 2, true));
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Royal Guard"); play_at(&mut t, "Royal Guard", B0, &[]);
    let s = find_on(&t, "Sand Soldier"); assert_eq!((t.at(s), t.m(s), t.g().o(s).exhausted), (Some(B0), 2, true));
}
#[test] fn sandshifter() {
    let mut t = lab(); let p = t.put(1, "Pit Rookie", B0); let r = t.put(1, R, B1); let f = t.base(0, "Pit Rookie"); t.hand(0, "Sandshifter");
    t.put(1, "Pit Rookie", B1);
    t.act("Play Sandshifter"); for _ in 0..8 { if t.options().iter().any(|x| matches!(x.2, Opt::Pick(_))) { break } if t.kind() == Some(Dk::PayOptional) { t.act("No"); } else { let v = t.options(); t.opt(v.iter().find(|x| x.2 == Opt::At(BASE0)).map(|x| x.2).unwrap_or(v[0].2)); } }
    assert!(t.options().iter().any(|x| x.2 == Opt::Pick(p))); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(r) || x.2 == Opt::Pick(f)));
    t.pick(p); run(&mut t, &[], true); assert!(dead(&t, p) && !dead(&t, r) && !dead(&t, f));
}
#[test] fn trusty_ramhound() {
    let mut t = lab(); let u = t.put(0, "Trusty Ramhound", B0); assert_eq!(t.m(u), 2); t.put(0, "Recruit", B1); assert_eq!(t.m(u), 2); t.put(0, "Recruit", B0); assert_eq!(t.m(u), 3);
}
#[test] fn zaun_punk() {
    let mut t = lab(); let mine = t.base(0, "Pack of Wonders"); let theirs = t.base(1, "Pack of Wonders"); t.hand(0, "Zaun Punk");
    t.act("Play Zaun Punk"); run(&mut t, &[mine, theirs], true); assert!(dead(&t, mine) && dead(&t, theirs));
    let mut t = lab(); let g = t.base(1, "Pack of Wonders"); t.hand(0, "Zaun Punk"); play_once(&mut t, "Zaun Punk", &[], false); assert!(!dead(&t, g));
}
#[test] fn blood_money() {
    let mut t = lab(); let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Blood Money"); play_once(&mut t, "Blood Money", &[u], false);
    assert!(dead(&t, u)); assert_eq!(count(&t, 0, "Gold"), 1); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
    let mut t = lab(); let u = t.put(0, "Pit Rookie", B0); t.hand(0, "Blood Money"); play_once(&mut t, "Blood Money", &[u], false);
    assert!(dead(&t, u)); assert_eq!(count(&t, 0, "Gold"), 2);
    let mut t = lab(); t.put(1, R, B0); t.base(1, "Pit Rookie"); t.hand(0, "Blood Money"); assert!(!t.can("Play Blood Money"));
}
#[test] fn drag_under() {
    let mut t = lab(); let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Drag Under"); let n = free(&t, 0); let r = t.g().pl[0].runes.len(); play_once(&mut t, "Drag Under", &[u], false);
    assert!(dead(&t, u)); assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (5, 1));
    let mut t = lab(); t.deck(0, "Stupefy"); let d = t.deck(0, "Drag Under"); let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Void Rush");
    let n = free(&t, 0); play_once(&mut t, "Void Rush", &[d, u], true);
    assert!(dead(&t, u)); assert_eq!(n - free(&t, 0), 3);
}
#[test] fn glasc_mixologist() {
    let mut t = lab(); let u = t.put(0, "Glasc Mixologist", B0); let p = t.trash(0, "Pit Rookie"); let r = t.trash(0, R); t.hand(0, "Drag Under");
    t.act("Play Drag Under"); run(&mut t, &[u, p], true); assert_eq!((t.at(p), zone(&t, r), t.g().o(p).exhausted), (Some(BASE0), Zone::Trash, true));
}
#[test] fn rally_the_troops() {
    let mut t = lab(); t.hand(0, "Rally the Troops"); t.hand(0, "Recruit"); t.hand(0, R); play_once(&mut t, "Rally the Troops", &[], false); assert_eq!(t.hand_n(0), 3);
    play_once(&mut t, "Recruit", &[], false); assert_eq!(t.g().o(find_on(&t, "Recruit")).buffs, 1);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); play_once(&mut t, R, &[], false); assert_eq!(t.g().o(find_on(&t, R)).buffs, 0);
}
#[test] fn unsung_hero() {
    let mut t = lab(); let u = t.put(0, "Unsung Hero", B0); t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[u]); assert!(dead(&t, u)); assert_eq!(t.hand_n(0), 0);
    let mut t = lab(); let u = t.put(0, "Unsung Hero", B0); t.hand(0, "Feral Strength"); t.hand(0, "Punch First"); t.hand(0, "Drag Under");
    play_once(&mut t, "Feral Strength", &[u], false); cast(&mut t, "Punch First", &[u]); cast(&mut t, "Drag Under", &[u]); assert!(dead(&t, u)); assert_eq!(t.hand_n(0), 2);
}
#[test] fn vanguard_armory() {
    let mut t = lab(); let g = t.base(0, "Vanguard Armory"); act(&mut t, "Vanguard Armory"); run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Recruit"), 3); assert!(t.g().o(g).exhausted); assert!(t.g().units().filter(|&o| t.g().c(o).name == "Recruit").all(|o| t.m(o) == 1));
}
#[test] fn altar_of_memories() {
    let mut t = lab(); let a = t.base(0, "Altar of Memories"); let u = t.put(0, "Pit Rookie", B0); t.hand(0, "Stupefy"); t.hand(0, "Hextech Ray");
    play_once(&mut t, "Hextech Ray", &[u], false); assert!(dead(&t, u)); assert!(!t.g().o(a).exhausted); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); let a = t.base(0, "Altar of Memories"); let u = t.put(0, "Pit Rookie", B0); let s = t.hand(0, "Stupefy"); t.hand(0, "Hextech Ray"); let d = t.deck(0, R);
    cast(&mut t, "Hextech Ray", &[u, s]); assert!(t.g().o(a).exhausted); assert_eq!(zone(&t, s), Zone::Deck); assert!(t.g().pl[0].hand.contains(&d));
}
#[test] fn reksai_swarm_queen() {
    let mut t = lab(); let k = t.base(0, "Rek'Sai, Swarm Queen"); t.put(1, "Recruit", B0); let a = t.deck(0, "Stupefy"); let b = t.deck(0, R);
    t.mv(k, B0); run(&mut t, &[], false); assert_eq!(t.g().pl[0].deck.last(), Some(&b)); let _ = a;
    let mut t = lab(); let k = t.base(0, "Rek'Sai, Swarm Queen"); t.put(1, "Recruit", B0); t.deck(0, "Stupefy"); let b = t.deck(0, R);
    t.mv(k, B0); run(&mut t, &[b], true); assert_eq!(t.at(b), Some(B0));
    let mut t = lab(); let k = t.base(0, "Rek'Sai, Swarm Queen"); let e = t.put(1, "Recruit", B0); t.deck(0, R); let sp = t.deck(0, "Stupefy");
    t.mv(k, B0); run(&mut t, &[sp], true); assert_ne!(zone(&t, sp), Zone::Deck); let _ = e;
}
#[test] fn renata_glasc_industrialist() {
    let mut t = lab(); t.base(0, "Renata Glasc, Industrialist"); t.hand(0, "Desert's Call"); play_once(&mut t, "Desert's Call", &[], false);
    let s = find_on(&t, "Sand Soldier"); assert!(!t.g().o(s).exhausted);
    let mut t = lab(); t.base(0, "Renata Glasc, Industrialist"); let p = t.base(0, "Plundering Poro"); t.mv(p, B0); run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Gold"), 1); assert!(!t.g().o(find_on(&t, "Gold")).exhausted);
    let mut t = lab(); let p = t.base(0, "Plundering Poro"); t.mv(p, B0); run(&mut t, &[], true); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
}
#[test] fn soraka_wanderer() {
    let mut t = lab(); let s = t.put(0, "Soraka, Wanderer", B0); assert_eq!(kw(t.g(), s, Kw::Backline), 1); let r = t.put(0, "Recruit", B0);
    t.hand(0, "Drag Under"); cast(&mut t, "Drag Under", &[r]); assert_eq!((t.at(r), t.g().o(r).exhausted, t.g().o(r).damage), (Some(BASE0), true, 0));
    let mut t = lab(); let s = t.put(0, "Soraka, Wanderer", B0); let u = t.put(0, R, B0); t.hand(0, "Drag Under"); cast(&mut t, "Drag Under", &[u]); assert!(dead(&t, u) && !dead(&t, s));
}
#[test] fn trove_golem() {
    let mut t = lab(); t.hand(0, "Trove Golem"); play_once(&mut t, "Trove Golem", &[], false);
    assert_eq!(count(&t, 0, "Gold"), 4); assert!(t.g().gears().filter(|&o| t.g().c(o).name == "Gold").all(|o| t.g().o(o).exhausted));
}
#[test] fn xin_zhao_vigilant() {
    let mut t = lab(); t.base(0, "Recruit"); t.hand(0, "Xin Zhao, Vigilant"); play_once(&mut t, "Xin Zhao, Vigilant", &[], false);
    let x = find_on(&t, "Xin Zhao, Vigilant"); assert!(t.g().o(x).exhausted); assert_eq!(kw(t.g(), x, Kw::Tank), 1);
    let mut t = lab(); t.base(0, "Recruit"); t.base(0, "Recruit"); t.hand(0, "Xin Zhao, Vigilant"); play_once(&mut t, "Xin Zhao, Vigilant", &[], false);
    assert!(!t.g().o(find_on(&t, "Xin Zhao, Vigilant")).exhausted);
    let mut t = lab(); t.base(0, "Recruit"); t.put(0, "Recruit", B0); t.hand(0, "Xin Zhao, Vigilant"); play_once(&mut t, "Xin Zhao, Vigilant", &[], false);
    assert!(t.g().o(find_on(&t, "Xin Zhao, Vigilant")).exhausted);
}
#[test] fn blade_of_the_ruined_king() {
    let mut t = lab(); let (a, b) = (t.base(0, R), t.base(0, "Recruit")); let e = t.base(0, "Blade of the Ruined King");
    act(&mut t, "Blade of the Ruined King"); run(&mut t, &[a, b], true); assert_eq!((t.g().o(e).host, t.m(a), dead(&t, b)), (a, 9, true));
}
#[test] fn corina_veraza() {
    let mut t = lab(); t.hand(0, "Corina Veraza"); play_once(&mut t, "Corina Veraza", &[], false); assert!(t.g().o(find_on(&t, "Corina Veraza")).exhausted);
    let mut t = lab(); t.hand(0, "Corina Veraza"); t.act("Play Corina Veraza"); run(&mut t, &[], true); assert!(!t.g().o(find_on(&t, "Corina Veraza")).exhausted);
    let mut t = lab(); let c = t.base(0, "Corina Veraza"); t.mv(c, B0); run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Recruit"), 3); assert!(t.g().units().filter(|&o| t.g().c(o).name == "Recruit").all(|o| t.at(o) == Some(B0) && t.g().o(o).exhausted && t.m(o) == 1));
}

#[test] fn fiora_worthy() {
    let mut t = lab(); t.base(0, "Fiora, Worthy"); let u = t.base(0, "Pit Rookie"); t.g.om(u).exhausted = true; t.hand(0, "Punch First");
    play_once(&mut t, "Punch First", &[u], true); assert_eq!(t.m(u), 7); assert!(!t.g().o(u).exhausted);
    // RULE QUESTION: "becomes Mighty" fires only on crossing 5, not on an already-Mighty unit
    let mut t = lab(); t.base(0, "Fiora, Worthy"); let u = t.base(0, R); t.g.om(u).exhausted = true; t.g.om(u).mighty = true; t.hand(0, "Feral Strength");
    play_once(&mut t, "Feral Strength", &[u], true); assert!(t.g().o(u).exhausted);
    let mut t = lab(); t.base(0, "Fiora, Worthy"); let e = t.base(1, "Pit Rookie"); t.g.om(e).exhausted = true; t.hand(0, "Punch First");
    play_once(&mut t, "Punch First", &[e], true); assert!(t.g().o(e).exhausted);
}

#[test] fn rumble_mechanized_menace() {
    let mut t = lab(); t.legend(0, "Rumble, Mechanized Menace"); let m = t.base(0, "Mech"); let u = t.base(0, R); let e = t.base(1, "Mech");
    assert_eq!((kw(t.g(), m, Kw::Shield), kw(t.g(), u, Kw::Shield), kw(t.g(), e, Kw::Shield)), (1, 0, 0));
}

#[test] fn danger_zone() {
    let mut t = lab(); let m = t.base(0, "Mech"); let u = t.base(0, R); let e = t.base(1, "Mech"); t.hand(0, "Danger Zone");
    play_once(&mut t, "Danger Zone", &[], false); assert_eq!((t.m(m), t.m(u), t.m(e)), (4, 5, 3));
    pass_turn(&mut t, &[], false); assert_eq!(t.m(m), 3);
}

#[test] fn lucian_purifier() {
    let mut t = lab(); t.legend(0, "Lucian, Purifier"); let u = t.base(0, R); let e = t.base(0, "Edge of Night"); t.g.om(e).host = u;
    assert_eq!(kw(t.g(), u, Kw::Assault), 1);
    let mut t = lab(); t.legend(0, "Lucian, Purifier"); let u = t.base(0, R); let a = t.base(0, "Edge of Night"); let b = t.base(0, "Edge of Night"); t.g.om(a).host = u; t.g.om(b).host = u;
    assert_eq!(kw(t.g(), u, Kw::Assault), 2);
    let mut t = lab(); t.legend(0, "Lucian, Purifier"); let u = t.base(0, R); t.base(0, "Edge of Night");
    assert_eq!(kw(t.g(), u, Kw::Assault), 0);
    let mut t = lab(); t.legend(0, "Lucian, Purifier"); let u = t.base(1, R); let e = t.base(1, "Edge of Night"); t.g.om(e).host = u;
    assert_eq!(kw(t.g(), u, Kw::Assault), 0);
}

#[test] fn relentless_pursuit() {
    let mut t = lab(); let u = t.base(0, R); let e = t.base(0, "Edge of Night"); t.hand(0, "Relentless Pursuit");
    t.act("Play Relentless Pursuit"); t.opt(Opt::At(B0)); run(&mut t, &[e], false);
    assert_eq!((t.at(u), t.g().o(e).host, t.score(0)), (Some(B0), u, 1));
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Relentless Pursuit");
    t.act("Play Relentless Pursuit"); t.opt(Opt::At(B0)); run(&mut t, &[], true);
    assert_eq!((t.at(u), t.score(0)), (Some(BASE0), 1));
    let mut t = lab(); let u = t.base(0, R); let e = t.base(1, "Edge of Night"); t.hand(0, "Relentless Pursuit");
    t.act("Play Relentless Pursuit"); t.opt(Opt::At(B0));
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(e))); run(&mut t, &[], false);
    assert_eq!(t.at(u), Some(B0));
}

#[test] fn void_rush() {
    let mut t = lab(); let u = t.base(0, R); let a = t.deck(0, "Stupefy"); t.deck(0, "Pit Rookie"); t.hand(0, "Void Rush");
    play_once(&mut t, "Void Rush", &[a, u], true); assert_eq!((zone(&t, a), t.hand_n(0)), (Zone::Trash, 2)); let _ = u;
    let mut t = lab(); let a = t.deck(0, "Stupefy"); let b = t.deck(0, "Pit Rookie"); t.hand(0, "Void Rush");
    play_once(&mut t, "Void Rush", &[], false); assert!(t.g().pl[0].hand.contains(&a) && t.g().pl[0].hand.contains(&b));
}

#[test] fn shurelyas_requiem() {
    let mut t = lab(); let a = t.base(0, R); let b = t.base(0, "Recruit"); t.g.om(a).exhausted = true; t.g.om(b).exhausted = true; t.hand(0, "Shurelya's Requiem");
    play_once(&mut t, "Shurelya's Requiem", &[], false);
    let s = find_on(&t, "Shurelya's Requiem"); assert_eq!(kw(t.g(), s, Kw::Unique), 1);
    assert!(!t.g().o(a).exhausted && !t.g().o(b).exhausted);
}

#[test] fn jax_grandmaster_at_arms() {
    let mut t = lab(); t.legend(0, "Jax, Grandmaster at Arms"); let u = t.base(0, R); let e = t.base(0, "Edge of Night"); let x = t.base(1, "Serrated Dirk");
    act(&mut t, "Jax, Grandmaster at Arms: Attach"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(x)));
    run(&mut t, &[e, u], true); assert_eq!(t.g().o(e).host, u);
    let mut t = lab(); t.legend(0, "Jax, Grandmaster at Arms"); let u = t.base(0, R); let v = t.base(0, "Recruit"); let e = t.base(0, "Edge of Night"); t.g.om(e).host = u;
    act(&mut t, "Jax, Grandmaster at Arms: Move"); run(&mut t, &[e, v], true); assert_eq!(t.g().o(e).host, v);
}

#[test] fn ezreal_prodigal_explorer() {
    let mut t = lab(); let l = t.legend(0, "Ezreal, Prodigal Explorer"); let u = t.base(1, R); let e = t.base(1, "Edge of Night"); t.hand(0, "Angle Shot");
    assert!(!t.options().iter().any(|x| x.1.starts_with("Ezreal")));
    cast(&mut t, "Angle Shot", &[u, e]);
    assert!(t.options().iter().any(|x| x.1.starts_with("Ezreal")));
    act(&mut t, "Ezreal"); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 2); assert!(t.g().o(l).exhausted);
}

#[test] fn arcane_shift() {
    let mut t = lab(); let u = t.base(0, R); let e = t.put(1, "Pit Rookie", B0); let s = t.hand(0, "Arcane Shift");
    play_once(&mut t, "Arcane Shift", &[u, e], false);
    assert_eq!(t.at(u), Some(BASE0)); assert!(t.g().o(u).exhausted); assert!(dead(&t, e)); assert_eq!(zone(&t, s), Zone::Banish);
    let mut t = lab(); let k = t.base(0, "Pit Rookie"); let e = t.put(1, "Pit Rookie", B0); t.hand(0, "Arcane Shift");
    play_once(&mut t, "Arcane Shift", &[k, e], false); assert_eq!(t.at(k), Some(BASE0)); assert!(dead(&t, e));
}

#[test] fn renata_glasc_chem_baroness() {
    let mut t = lab(); let l = t.legend(0, "Renata Glasc, Chem-Baroness"); t.put(0, R, B0);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Gold"), 1); assert!(t.g().o(l).exhausted); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
}

#[test]
#[ignore = "engine: Chem-Baroness extra [1] on Gold is not applied when paying"]
fn renata_glasc_chem_baroness_gold_plus() {
    let mut t = lab(); t.legend(0, "Renata Glasc, Chem-Baroness"); let g = t.base(0, "Gold"); t.base(0, R); t.hand(0, "Stupefy");
    t.g.om(g).exhausted = false;
    for &r in &t.g.pl[0].runes.clone() { t.g.om(r).exhausted = true }
    t.g.pl[0].score = 5;
    assert!(t.can("Play Stupefy"));
}

#[test] fn sivir_battle_mistress() {
    let mut t = lab(); let l = t.legend(0, "Sivir, Battle Mistress"); let u = t.put(1, R, B0); t.hand(0, "Hextech Ray");
    play_once(&mut t, "Hextech Ray", &[u], true); assert_eq!(count(&t, 0, "Gold"), 1); assert!(t.g().o(l).exhausted);
    let mut t = lab(); let l = t.legend(0, "Sivir, Battle Mistress"); t.g.om(l).exhausted = true; let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Hextech Ray");
    play_once(&mut t, "Hextech Ray", &[u], false); assert!(dead(&t, u)); assert!(!t.g().o(l).exhausted);
}

#[test] fn on_the_hunt() {
    let mut t = lab(); let a = t.base(0, R); let b = t.base(0, "Recruit"); let e = t.base(1, R);
    t.g.om(a).exhausted = true; t.g.om(b).exhausted = true; t.g.om(e).exhausted = true; t.hand(0, "On the Hunt");
    play_once(&mut t, "On the Hunt", &[], false);
    assert!(!t.g().o(a).exhausted && !t.g().o(b).exhausted && t.g().o(e).exhausted);
}

#[test] fn emperors_dais() {
    let mut t = lab(); t.bf(0, "Emperor's Dais"); let u = t.base(0, R);
    t.mv(u, B0); run(&mut t, &[u], true); assert_eq!(zone(&t, u), Zone::Hand); let s = find_on(&t, "Sand Soldier");
    assert_eq!((t.m(s), t.at(s)), (2, Some(B0)));
    let mut t = lab(); t.bf(0, "Emperor's Dais"); let u = t.base(0, R);
    t.mv(u, B0); run(&mut t, &[], false); assert_eq!(t.at(u), Some(B0)); assert_eq!(count(&t, 0, "Sand Soldier"), 0);
}

#[test] fn forge_of_the_fluft() {
    let mut t = lab(); t.bf(0, "Forge of the Fluft"); t.put(0, R, B0); t.legend(0, "Sett, The Boss"); t.base(0, "Edge of Night");
    assert!(t.options().iter().any(|x| x.1.contains("Attach an Equipment")));
    let mut t = lab(); t.bf(0, "Forge of the Fluft"); t.legend(0, "Sett, The Boss"); t.base(0, "Edge of Night");
    assert!(!t.options().iter().any(|x| x.1.contains("Attach an Equipment")));
}

#[test] fn marai_spire() {
    let mut t = lab(); t.bf(0, "Marai Spire"); t.put(0, "Recruit", B0); let u = t.base(0, R); t.hand(0, "Feral Strength");
    let n = free(&t, 0); t.act("Play Feral Strength"); t.act("Yes"); run(&mut t, &[u, u], false); assert_eq!(n - free(&t, 0), 3);
    let mut t = lab(); t.bf(0, "Marai Spire"); let u = t.base(0, R); t.hand(0, "Feral Strength");
    let n = free(&t, 0); t.act("Play Feral Strength"); t.act("Yes"); run(&mut t, &[u, u], false); assert_eq!(n - free(&t, 0), 4);
}

#[test] fn power_nexus() {
    let mut t = lab(); t.bf(0, "Power Nexus"); t.put(1, R, B0); pass_turn(&mut t, &[], true); assert_eq!(t.score(1), 2);
    let mut t = lab(); t.bf(0, "Power Nexus"); t.put(1, R, B0); pass_turn(&mut t, &[], false); assert_eq!(t.score(1), 1);
}

#[test] fn ravenbloom_conservatory() {
    let mut t = lab(); t.bf(0, "Ravenbloom Conservatory"); t.put(0, R, B0); let s = t.deck(0, "Stupefy"); let a = t.base(1, "Recruit");
    pass_turn(&mut t, &[], false); t.mv(a, B0); run(&mut t, &[], false); assert_eq!(zone(&t, s), Zone::Hand);
    let mut t = lab(); t.bf(0, "Ravenbloom Conservatory"); t.put(0, R, B0); let r = t.deck(0, R); let a = t.base(1, "Recruit");
    pass_turn(&mut t, &[], false); t.mv(a, B0); run(&mut t, &[], false); assert_eq!(zone(&t, r), Zone::Deck); assert!(!t.g().pl[0].hand.contains(&r));
}

#[test] fn the_papertree() {
    let mut t = Lab::new(); t.bf(0, "The Papertree"); t.put(1, R, B0);
    assert!(!t.g.pl[0].rdeck.is_empty() && !t.g.pl[1].rdeck.is_empty());
    pass_turn(&mut t, &[], true);
    assert_eq!(t.g().pl[0].runes.len(), 1); assert!(t.g().o(t.g().pl[0].runes[0]).exhausted);
    assert!(t.g().pl[1].runes.iter().any(|&o| t.g().o(o).exhausted));
}

#[test] fn treasure_hoard() {
    let mut t = lab(); t.bf(0, "Treasure Hoard"); let u = t.base(0, R);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(count(&t, 0, "Gold"), 1); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
    let mut t = lab(); t.bf(0, "Treasure Hoard"); let u = t.base(0, R);
    t.mv(u, B0); run(&mut t, &[], false); assert_eq!(count(&t, 0, "Gold"), 0);
}
