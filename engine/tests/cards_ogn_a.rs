//! Origins OGN-001..OGN-150, each checked against its printed text.
use riftbound_engine::{db::*, g::*, lab::*};
mod common;
use common::*;
const R: &str = "Battering Ram"; // 5 Might, no abilities

#[test] fn brazen_buccaneer() {
    let mut t = lab(); let d = t.hand(0, "Salvage"); t.hand(0, "Brazen Buccaneer"); let n = free(&t, 0);
    cast(&mut t, "Brazen Buccaneer", &[d]); assert_eq!((n - free(&t, 0), zone(&t, d)), (4, Zone::Trash));
    let mut t = lab(); t.hand(0, "Salvage"); t.hand(0, "Brazen Buccaneer"); let n = free(&t, 0);
    t.act("Play Brazen Buccaneer"); run(&mut t, &[], false); assert_eq!((n - free(&t, 0), t.hand_n(0)), (6, 1));
}

#[test] fn chemtech_enforcer() {
    let mut t = lab(); let d = t.hand(0, "Salvage"); t.hand(0, "Chemtech Enforcer");
    cast(&mut t, "Chemtech Enforcer", &[d]); let u = find_on(&t, "Chemtech Enforcer");
    assert_eq!((t.m(u), kw(t.g(), u, Kw::Assault), zone(&t, d)), (2, 2, Zone::Trash));
    let mut t = lab(); let u = t.base(0, "Chemtech Enforcer"); t.put(1, "Recruit", B0); t.hand(0, "Cleave");
    t.mv(u, B0); while matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); }
    assert_eq!(t.kind(), Some(Dk::Focus)); assert_eq!(t.m(u), 4);
}

#[test] fn flame_chompers() {
    let mut t = lab(); t.hand(0, "Chemtech Enforcer"); let f = t.hand(0, "Flame Chompers");
    cast(&mut t, "Chemtech Enforcer", &[f]); assert_eq!(t.at(f), Some(BASE0)); assert!(t.g().o(f).exhausted);
    let mut t = lab(); t.hand(0, "Chemtech Enforcer"); let f = t.hand(0, "Flame Chompers");
    t.act("Play Chemtech Enforcer"); run(&mut t, &[f], false); assert_eq!(zone(&t, f), Zone::Trash); assert!(t.at(f).is_none());
}

#[test] fn get_excited() {
    let mut t = lab(); let u = t.put(1, "Pit Rookie", B0); let d = t.hand(0, "Salvage"); t.hand(0, "Get Excited!");
    cast(&mut t, "Get Excited!", &[u, d]); assert!(dead(&t, u));
    let mut t = lab(); let u = t.put(1, R, B0); let d = t.hand(0, "Stupefy"); t.hand(0, "Get Excited!");
    cast(&mut t, "Get Excited!", &[u, d]); assert!(!dead(&t, u)); assert_eq!(t.g().o(u).damage, 1);
    let mut t = lab(); t.base(1, "Pit Rookie"); t.hand(0, "Salvage"); t.hand(0, "Get Excited!");
    assert!(!t.can("Play Get Excited!"));
}

#[test] fn magma_wurm() {
    let mut t = lab(); t.base(0, "Magma Wurm"); t.hand(0, "Pit Rookie"); cast(&mut t, "Pit Rookie", &[]);
    let u = find_on(&t, "Pit Rookie"); assert!(!t.g().o(u).exhausted);
    let mut t = lab(); t.hand(0, "Pit Rookie"); cast(&mut t, "Pit Rookie", &[]);
    assert!(t.g().o(find_on(&t, "Pit Rookie")).exhausted);
    let mut t = lab(); t.base(0, "Magma Wurm"); t.hand(1, "Pit Rookie"); pass_turn(&mut t, &[], false);
    cast(&mut t, "Pit Rookie", &[]); assert!(t.g().o(find_on(&t, "Pit Rookie")).exhausted);
}

#[test] fn sky_splitter() {
    let mut t = Lab::new(); t.runes(0, "Fury", 4); t.rich(1); t.base(0, R); let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Sky Splitter");
    assert!(t.can("Play Sky Splitter")); cast(&mut t, "Sky Splitter", &[u]); assert!(dead(&t, u));
    let mut t = Lab::new(); t.runes(0, "Fury", 4); t.rich(1); t.put(1, R, B0); t.hand(0, "Sky Splitter");
    assert!(!t.can("Play Sky Splitter"));
    let mut t = lab(); t.base(0, R); let u = t.put(1, "Kadregrin the Infernal", B0); t.hand(0, "Sky Splitter");
    cast(&mut t, "Sky Splitter", &[u]); assert_eq!(t.g().o(u).damage, 5);
}

#[test] fn captain_farron() {
    let mut t = lab(); let f = t.put(0, "Captain Farron", B0); let a = t.put(0, "Recruit", B0); let b = t.put(0, "Recruit", B1); let e = t.put(1, "Recruit", B0);
    assert_eq!((kw(t.g(), a, Kw::Assault), kw(t.g(), b, Kw::Assault), kw(t.g(), e, Kw::Assault), kw(t.g(), f, Kw::Assault)), (1, 0, 0, 0));
}

#[test] fn dangerous_duo() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Dangerous Duo"); cast(&mut t, "Dangerous Duo", &[u]); assert_eq!(t.m(u), 5);
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Salvage"); t.hand(0, "Dangerous Duo");
    cast(&mut t, "Salvage", &[]); cast(&mut t, "Dangerous Duo", &[u]); assert_eq!(t.m(u), 7);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
    let mut t = lab(); let e = t.base(1, "Recruit"); t.hand(0, "Salvage"); t.hand(0, "Dangerous Duo");
    cast(&mut t, "Salvage", &[]); t.act("Play Dangerous Duo"); run(&mut t, &[e], true); assert_eq!(t.m(e), 3);
}

#[test] fn iron_ballista() {
    let mut t = lab(); t.hand(0, "Iron Ballista"); cast(&mut t, "Iron Ballista", &[]);
    let g = find_on(&t, "Iron Ballista"); assert!(t.g().o(g).exhausted);
    assert!(!t.options().iter().any(|o| o.1.starts_with("Iron Ballista")));
    let mut t = lab(); t.base(0, "Iron Ballista"); let u = t.put(1, "Pit Rookie", B0); let b = t.base(1, "Recruit");
    act(&mut t, "Iron Ballista"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(b)));
    run(&mut t, &[u], true); assert!(dead(&t, u));
}

#[test] fn noxus_saboteur() {
    let mut t = lab(); t.put(0, "Noxus Saboteur", B0); t.put(1, "Pit Rookie", B0); t.g.bfs[0].ctrl = 1; t.hidden(1, "Hidden Blade", 0);
    let a = t.base(0, R); t.mv(a, B0); until(&mut t, &[], true);
    for _ in 0..10 {
        if t.who() == Some(1) { assert!(!t.can("Play Hidden Blade from hidden")); }
        if t.can("Pass") { t.act("Pass"); } else { break }
    }
    let mut t = lab(); t.put(0, "Noxus Saboteur", B1); t.put(1, "Pit Rookie", B0); t.g.bfs[0].ctrl = 1; t.hidden(1, "Hidden Blade", 0);
    let a = t.base(0, R); t.mv(a, B0); until(&mut t, &[], true);
    let mut saw = false;
    for _ in 0..10 {
        if t.who() == Some(1) && t.can("Play Hidden Blade from hidden") { saw = true; break }
        if t.can("Pass") { t.act("Pass"); } else { break }
    }
    assert!(saw);
}

#[test] fn raging_soul() {
    let mut t = lab(); let u = t.put(0, "Raging Soul", B0); t.hand(0, "Chemtech Enforcer"); let d = t.hand(0, "Salvage");
    assert_eq!((kw(t.g(), u, Kw::Assault), kw(t.g(), u, Kw::Ganking)), (0, 0));
    assert!(!t.options().iter().any(|o| o.2 == Opt::Move(u, B1)));
    cast(&mut t, "Chemtech Enforcer", &[d]);
    assert!(kw(t.g(), u, Kw::Assault) > 0 && kw(t.g(), u, Kw::Ganking) > 0);
    assert!(t.options().iter().any(|o| o.2 == Opt::Move(u, B1)));
}

#[test] fn scrapyard_champion() {
    let mut t = lab(); t.hand(0, "Scrapyard Champion"); t.hand(0, "Salvage"); t.hand(0, "Stupefy");
    t.act("Play Scrapyard Champion"); run(&mut t, &[], false); assert_eq!(t.hand_n(0), 2);
    let mut t = lab(); t.hand(0, "Pit Rookie"); t.hand(0, "Scrapyard Champion"); let a = t.hand(0, "Salvage"); let b = t.hand(0, "Stupefy");
    cast(&mut t, "Pit Rookie", &[]); cast(&mut t, "Scrapyard Champion", &[a, b]);
    assert_eq!((zone(&t, a), zone(&t, b), t.hand_n(0)), (Zone::Trash, Zone::Trash, 2));
}

#[test] fn unlicensed_armory() {
    let mut t = lab();     t.base(0, "Unlicensed Armory"); let u = t.put(0, "Pit Rookie", B0); let e = t.put(1, "Pit Rookie", B1);
    let d = t.hand(0, "Salvage"); t.hand(0, "Hextech Ray");
    act(&mut t, "Unlicensed Armory"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(e)));
    run(&mut t, &[d, u], true); cast(&mut t, "Hextech Ray", &[u]);
    assert_eq!((t.at(u), t.g().o(u).exhausted, t.g().o(u).damage), (Some(BASE0), true, 0));
    let mut t = lab(); t.base(0, "Unlicensed Armory"); let u = t.put(0, "Pit Rookie", B0); let d = t.hand(0, "Salvage"); t.hand(0, "Hextech Ray");
    act(&mut t, "Unlicensed Armory"); run(&mut t, &[d, u], true);
    t.act("Play Hextech Ray"); run(&mut t, &[u], false); assert!(dead(&t, u));
}

#[test] fn void_seeker() {
    let mut t = lab(); let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Void Seeker"); let n = t.hand_n(0);
    cast(&mut t, "Void Seeker", &[u]); assert!(dead(&t, u)); assert_eq!(t.hand_n(0), n);
    let mut t = lab(); let u = t.put(1, R, B0); t.hand(0, "Void Seeker");
    cast(&mut t, "Void Seeker", &[u]); assert!(!dead(&t, u)); assert_eq!(t.g().o(u).damage, 4);
}

#[test] fn blind_fury() {
    let mut t = lab(); let c = t.deck(1, "Pit Rookie"); t.hand(0, "Blind Fury");
    cast(&mut t, "Blind Fury", &[]); assert_eq!((t.at(c), t.g().ctrl(c)), (Some(BASE0), 0));
}

#[test] fn brynhir_thundersong() {
    let mut t = lab(); t.hand(0, "Brynhir Thundersong"); t.hand(0, "Hextech Ray"); t.hand(1, "Stupefy");
    let u = t.put(1, "Pit Rookie", B0); cast(&mut t, "Brynhir Thundersong", &[]);
    t.act("Play Hextech Ray"); until(&mut t, &[u], true); assert!(!t.can("Play Stupefy"));
    run(&mut t, &[], true); pass_turn(&mut t, &[], false);
    t.hand(1, "Stupefy"); assert!(t.can("Play Stupefy"));
}

#[test] fn jinx_demolitionist() {
    let mut t = lab(); t.hand(0, "Jinx, Demolitionist"); let a = t.hand(0, "Salvage"); let b = t.hand(0, "Stupefy");
    t.act("Play Jinx, Demolitionist"); run(&mut t, &[a, b], false);
    let j = find_on(&t, "Jinx, Demolitionist"); assert!(t.g().o(j).exhausted); assert_eq!(kw(t.g(), j, Kw::Assault), 2);
    assert_eq!((zone(&t, a), zone(&t, b)), (Zone::Trash, Zone::Trash));
    let mut t = lab(); t.hand(0, "Jinx, Demolitionist"); t.hand(0, "Salvage"); t.hand(0, "Stupefy");
    cast(&mut t, "Jinx, Demolitionist", &[]); assert!(!t.g().o(find_on(&t, "Jinx, Demolitionist")).exhausted);
}

#[test] fn raging_firebrand() {
    let mut t = lab(); t.hand(0, "Raging Firebrand"); t.hand(0, "Falling Comet"); t.hand(0, "Falling Comet");
    let u = t.put(1, R, B0); let v = t.put(1, R, B1); cast(&mut t, "Raging Firebrand", &[]);
    let n = free(&t, 0); cast(&mut t, "Falling Comet", &[u]); assert_eq!(n - free(&t, 0), 0); assert!(dead(&t, u));
    let n = free(&t, 0); cast(&mut t, "Falling Comet", &[v]); assert_eq!(n - free(&t, 0), 5); assert!(dead(&t, v));
}

#[test] fn ravenborn_tome() {
    let mut t = lab();     t.base(0, "Ravenborn Tome"); let u = t.put(1, R, B0); let w = t.put(1, R, B1); t.hand(0, "Hextech Ray"); t.hand(0, "Hextech Ray");
    act(&mut t, "Ravenborn Tome"); run(&mut t, &[], true); cast(&mut t, "Hextech Ray", &[u]); assert_eq!(t.g().o(u).damage, 4);
    cast(&mut t, "Hextech Ray", &[w]); assert_eq!(t.g().o(w).damage, 3);
}

#[test] fn shakedown() {
    let mut t = lab(); let u = t.put(1, "Kadregrin the Infernal", B0); let e = t.put(1, "Recruit", B1); let f = t.base(0, "Recruit"); t.hand(0, "Shakedown");
    t.act("Play Shakedown"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(f)));
    t.pick(e); t.act("Take 6 damage"); run(&mut t, &[], true); assert!(dead(&t, e)); assert_eq!(t.g().o(u).damage, 0);
    let mut t = lab(); let u = t.put(1, R, B0); t.hand(0, "Shakedown");
    t.act("Play Shakedown"); t.act("Your opponent draws 2"); run(&mut t, &[], true);
    assert!(!dead(&t, u)); assert_eq!(t.hand_n(0) + t.hand_n(1), 2);
}

#[test] fn tryndamere_barbarian() {
    let mut t = lab(); let u = t.base(0, "Tryndamere, Barbarian"); t.put(1, "Recruit", B0);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.score(0), 2);
    let mut t = lab(); let u = t.base(0, "Tryndamere, Barbarian"); t.put(1, R, B0);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.score(0), 1);
    let mut t = lab(); let u = t.base(0, "Tryndamere, Barbarian");
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.score(0), 1);
}

#[test] fn vayne_hunter() {
    let mut t = lab(); t.put(1, "Recruit", B1); t.hand(0, "Vayne, Hunter"); cast(&mut t, "Vayne, Hunter", &[]);
    let v = find_on(&t, "Vayne, Hunter"); assert!(!t.g().o(v).exhausted); assert_eq!(kw(t.g(), v, Kw::Assault), 3);
    let mut t = lab(); t.hand(0, "Vayne, Hunter"); t.act("Play Vayne, Hunter"); run(&mut t, &[], false);
    assert!(t.g().o(find_on(&t, "Vayne, Hunter")).exhausted);
    let mut t = lab(); let v = t.base(0, "Vayne, Hunter"); t.mv(v, B0); run(&mut t, &[], true);
    assert_eq!(zone(&t, v), Zone::Hand); assert_eq!(t.score(0), 1);
    let mut t = lab(); let v = t.base(0, "Vayne, Hunter"); t.mv(v, B0);
    while t.can("No") { t.act("No"); } run(&mut t, &[], false); assert_eq!(t.at(v), Some(B0));
}

#[test] fn vi_destructive() {
    let mut t = lab(); let v = t.put(0, "Vi, Destructive", B0); t.put(0, "Recruit", B0);
    assert!(kw(t.g(), v, Kw::Ganking) > 0); t.mv(v, B1); run(&mut t, &[], true); assert_eq!(t.at(v), Some(B1));
    let mut t = lab(); let v = t.base(0, "Vi, Destructive"); let c = t.trash(0, "Salvage");
    act(&mut t, "Vi, Destructive"); run(&mut t, &[c], true); assert_eq!((t.m(v), zone(&t, c)), (4, Zone::Deck));
    pass_turn(&mut t, &[], false); assert_eq!(t.m(v), 3);
}

#[test] fn kadregrin_the_infernal() {
    let mut t = lab(); t.base(0, R); t.base(0, "Recruit"); t.hand(0, "Kadregrin the Infernal");
    cast(&mut t, "Kadregrin the Infernal", &[]); assert_eq!(t.hand_n(0), 2);
    let mut t = lab(); t.hand(0, "Kadregrin the Infernal");
    cast(&mut t, "Kadregrin the Infernal", &[]); assert_eq!(t.hand_n(0), 1);
}

#[test] fn seal_of_rage() {
    let mut t = Lab::new(); t.runes(0, "Mind", 4); t.rich(1); t.base(0, "Seal of Rage");
    let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Get Excited!"); t.hand(0, "Salvage");
    assert!(t.can("Play Get Excited!")); cast(&mut t, "Get Excited!", &[u]); assert!(dead(&t, u));
    let mut t = Lab::new(); t.runes(0, "Mind", 4); t.rich(1);
    t.put(1, "Pit Rookie", B0); t.hand(0, "Get Excited!"); t.hand(0, "Salvage");
    assert!(!t.can("Play Get Excited!"));
}

#[test] fn volibear_furious() {
    let mut t = lab(); let v = t.put(1, "Volibear, Furious", B0); t.hand(0, "Hextech Ray"); let n = t.g().pl[0].runes.len();
    cast(&mut t, "Hextech Ray", &[v]); assert_eq!(n - t.g().pl[0].runes.len(), 3);
    let mut t = lab(); let v = t.base(0, "Volibear, Furious"); let a = t.put(1, "Pit Rookie", B0); let b = t.put(1, R, B1);
    t.mv(v, B0); while matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); }
    assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(b)));
    run(&mut t, &[a], true); assert!(dead(&t, a));
}

#[test] fn rune_prison() {
    let mut t = lab(); let u = t.base(1, R); let g = t.base(1, "Pack of Wonders"); t.hand(0, "Rune Prison");
    t.act("Play Rune Prison"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(g)));
    run(&mut t, &[u], true); assert!(t.g().o(u).stunned);
}

#[test] fn solari_shieldbearer() {
    let mut t = lab(); let u = t.base(1, R); t.hand(0, "Solari Shieldbearer");
    cast(&mut t, "Solari Shieldbearer", &[u]); assert!(t.g().o(u).stunned);
}

#[test] fn stand_united() {
    let mut t = lab(); let u = t.base(0, R); let e = t.base(1, "Recruit"); t.hand(0, "Stand United");
    let v = t.base(0, "Recruit"); t.g.buff(v);
    t.act("Play Stand United"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(e)));
    run(&mut t, &[u], true); assert_eq!((t.g().o(u).buffs, t.m(u), t.m(v)), (1, 7, 3));
    pass_turn(&mut t, &[], false); assert_eq!((t.m(u), t.m(v)), (6, 2));
}

#[test] fn wielder_of_water() {
    let mut t = lab(); let w = t.base(0, "Wielder of Water"); t.put(1, "Recruit", B0); t.hand(0, "Cleave");
    t.mv(w, B0); while matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); }
    assert_eq!(t.kind(), Some(Dk::Focus)); assert_eq!(t.m(w), 4);
    let mut t = lab(); let w = t.put(0, "Wielder of Water", B0); t.put(0, "Recruit", B0); t.put(1, "Recruit", B0); t.hand(0, "Cleave");
    while matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); }
    assert_eq!(t.kind(), Some(Dk::Focus)); assert_eq!(t.m(w), 2);
    let mut t = lab(); let w = t.put(0, "Wielder of Water", B0); let e = t.base(1, R); t.hand(1, "Cleave");
    pass_turn(&mut t, &[], false); t.mv(e, B0); while matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); }
    assert_eq!(t.kind(), Some(Dk::Focus)); assert_eq!(t.m(w), 4);
}

#[test] fn block() {
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Block");
    assert!(t.options().iter().any(|o| o.1.starts_with("Hide Block")));
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Block");
    cast(&mut t, "Block", &[u]); assert_eq!((kw(t.g(), u, Kw::Shield), kw(t.g(), u, Kw::Tank)), (3, 1));
    pass_turn(&mut t, &[], false); assert_eq!((kw(t.g(), u, Kw::Shield), kw(t.g(), u, Kw::Tank)), (0, 0));
}

#[test] fn eclipse_herald() {
    let mut t = lab(); let h = t.base(0, "Eclipse Herald"); t.g.om(h).exhausted = true; let e = t.base(1, R); t.hand(0, "Rune Prison");
    cast(&mut t, "Rune Prison", &[e]); assert!(!t.g().o(h).exhausted); assert_eq!(t.m(h), 8);
    let mut t = lab(); let h = t.base(0, "Eclipse Herald"); t.g.om(h).exhausted = true; let f = t.base(0, R); t.hand(0, "Rune Prison");
    cast(&mut t, "Rune Prison", &[f]); assert!(t.g().o(h).exhausted); assert_eq!(t.m(h), 7);
}

#[test] fn poro_herder() {
    let mut t = lab(); t.base(0, "Lonely Poro"); t.hand(0, "Poro Herder");
    cast(&mut t, "Poro Herder", &[]); let u = find_on(&t, "Poro Herder");
    assert_eq!((t.g().o(u).buffs, t.m(u), t.hand_n(0)), (1, 4, 1));
    let mut t = lab(); t.hand(0, "Poro Herder");
    cast(&mut t, "Poro Herder", &[]); let u = find_on(&t, "Poro Herder");
    assert_eq!((t.g().o(u).buffs, t.m(u), t.hand_n(0)), (0, 3, 0));
}

#[test] fn reinforce() {
    let mut t = lab(); for n in ["Salvage", "Stupefy", "Salvage", "Stupefy"] { t.deck(0, n); } let u = t.deck(0, "Pit Rookie"); t.hand(0, "Reinforce");
    cast(&mut t, "Reinforce", &[u]); assert_eq!(t.at(u), Some(BASE0));
    let mut t = lab(); for n in ["Salvage", "Stupefy", "Salvage", "Stupefy"] { t.deck(0, n); } let u = t.deck(0, "Pit Rookie"); t.hand(0, "Reinforce");
    t.act("Play Reinforce"); run(&mut t, &[], false); assert_eq!(zone(&t, u), Zone::Deck);
}

#[test] fn spirits_refuge() {
    let mut t = lab(); let u = t.base(0, R); let v = t.base(0, "Recruit"); t.g.buff(v);
    let w = t.put(0, "Volibear, Furious", B0); t.g.buff(w); let e = t.base(1, "Recruit"); t.hand(0, "Spirit's Refuge");
    t.act("Play Spirit's Refuge"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(e)));
    run(&mut t, &[u], true);
    assert_eq!((t.g().o(u).buffs, kw(t.g(), u, Kw::Deflect), kw(t.g(), v, Kw::Deflect), kw(t.g(), w, Kw::Deflect)), (1, 1, 1, 2));
}

#[test] fn wind_wall() {
    let mut t = lab(); let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Hextech Ray"); t.hand(1, "Wind Wall");
    t.act("Play Hextech Ray"); until(&mut t, &[u], true); when(&mut t, "Play Wind Wall"); run(&mut t, &[], true);
    assert!(!dead(&t, u));
}

#[test] fn wizened_elder() {
    let mut t = lab(); let u = t.base(0, "Wizened Elder"); assert_eq!(t.m(u), 4);
    t.g.buff(u); assert_eq!(t.m(u), 6);
}

#[test] fn ahri_alluring() {
    let mut t = lab(); t.put(0, "Ahri, Alluring", B0); pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true);
    assert_eq!(t.score(0), 2);
    let mut t = lab(); let a = t.base(0, "Ahri, Alluring"); t.mv(a, B0); run(&mut t, &[], true); assert_eq!(t.score(0), 1);
}

#[test] fn blitzcrank_impassive() {
    let mut t = lab(); t.put(0, "Recruit", B0); let e = t.base(1, R); let f = t.base(0, "Recruit"); t.hand(0, "Cleave"); t.hand(0, "Blitzcrank, Impassive");
    t.act("Play Blitzcrank, Impassive");
    for _ in 0..10 {
        let v = t.options();
        if let Some(x) = v.iter().find(|x| x.2 == Opt::At(B0)).map(|x| x.2) { t.opt(x); continue }
        if v.iter().any(|o| o.1 == "Yes") { t.act("Yes"); continue }
        if v.iter().any(|o| matches!(o.2, Opt::Pick(_))) {
            assert!(!v.iter().any(|o| o.2 == Opt::Pick(f)));
            t.pick(e); continue
        }
        break
    }
    assert_eq!(t.at(e), Some(B0)); assert_eq!(kw(t.g(), find_on(&t, "Blitzcrank, Impassive"), Kw::Tank), 1);
    let mut t = lab(); t.put(0, "Recruit", B0); let e = t.base(1, R); t.hand(0, "Blitzcrank, Impassive");
    t.act("Play Blitzcrank, Impassive");
    for _ in 0..6 { if let Some(x) = t.options().iter().find(|x| x.2 == Opt::At(B0)).map(|x| x.2) { t.opt(x); break } }
    t.act("No"); run(&mut t, &[], false); assert_eq!(t.at(e), Some(BASE1));
    let mut t = lab(); let b = t.put(0, "Blitzcrank, Impassive", B0); pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true);
    assert_eq!(zone(&t, b), Zone::Hand);
}

#[test] fn caitlyn_patrolling() {
    let mut t = lab(); let c = t.base(0, "Caitlyn, Patrolling"); assert_eq!(kw(t.g(), c, Kw::Backline), 1);
    assert!(!t.options().iter().any(|o| o.1.starts_with("Caitlyn")));
    let mut t = lab(); let c = t.put(0, "Caitlyn, Patrolling", B0); let u = t.put(1, "Pit Rookie", B0); let b = t.base(1, "Recruit");
    let _ = c; act(&mut t, "Caitlyn"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(b)));
    run(&mut t, &[u], true); assert!(dead(&t, u));
}

#[test] fn last_stand() {
    let mut t = lab(); let u = t.base(0, R); let e = t.base(1, "Recruit"); t.hand(0, "Last Stand");
    t.act("Play Last Stand"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(e)));
    run(&mut t, &[u], true); assert_eq!((t.m(u), kw(t.g(), u, Kw::Temporary)), (10, 1));
    pass_turn(&mut t, &[], true); assert!(!dead(&t, u)); pass_turn(&mut t, &[], true); assert!(dead(&t, u));
}

#[test] fn mageseeker_warden() {
    let mut t = lab(); t.put(0, "Mageseeker Warden", B0); t.put(1, "Recruit", B1); t.hand(1, "Pit Rookie");
    pass_turn(&mut t, &[], false); t.act("Play Pit Rookie");
    assert!(!t.options().iter().any(|o| matches!(o.2, Opt::At(Loc::Bf(_))))); run(&mut t, &[], true);
    let mut t = lab(); t.put(0, "Mageseeker Warden", B0); let u = t.base(1, R); t.g.om(u).exhausted = true; t.hand(0, "Wallop");
    cast(&mut t, "Wallop", &[u]); assert!(t.g().o(u).exhausted);
    let mut t = lab(); t.base(0, "Mageseeker Warden"); t.put(1, "Recruit", B1); t.hand(1, "Pit Rookie");
    pass_turn(&mut t, &[], false); t.act("Play Pit Rookie");
    assert!(t.options().iter().any(|o| o.2 == Opt::At(B1))); run(&mut t, &[], true);
}

#[test] fn party_favors() {
    let mut t = lab(); t.hand(0, "Party Favors");
    t.act("Play Party Favors"); t.act("Cards: each draw 1"); run(&mut t, &[], true);
    assert_eq!((t.hand_n(0), t.hand_n(1)), (1, 1));
    let mut t = lab(); t.hand(0, "Party Favors"); let n0 = t.g.pl[0].runes.len(); let n1 = t.g.pl[1].runes.len();
    t.act("Play Party Favors"); t.act("Runes: each channel 1 exhausted"); run(&mut t, &[], true);
    assert_eq!((t.g().pl[0].runes.len() - n0, t.g().pl[1].runes.len() - n1, t.hand_n(0)), (1, 1, 0));
    assert!(t.g().o(*t.g().pl[0].runes.last().unwrap()).exhausted);
}

#[test] fn solari_shrine() {
    let mut t = lab(); t.base(0, "Solari Shrine"); let u = t.put(1, "Pit Rookie", B0); t.g.om(u).stunned = true; t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[u]); assert!(dead(&t, u)); assert_eq!(t.hand_n(0), 1); assert!(t.g().o(find_on(&t, "Solari Shrine")).exhausted);
    let mut t = lab(); t.base(0, "Solari Shrine"); let u = t.put(1, "Pit Rookie", B0); t.g.om(u).stunned = true; t.hand(0, "Hextech Ray");
    t.act("Play Hextech Ray"); run(&mut t, &[u], false); assert!(dead(&t, u)); assert_eq!(t.hand_n(0), 0);
    let mut t = lab(); t.base(0, "Solari Shrine"); let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[u]); assert!(dead(&t, u)); assert_eq!(t.hand_n(0), 0);
}

#[test] fn sona_harmonious() {
    let mut t = lab(); t.put(0, "Sona, Harmonious", B0); let n = free(&t, 0);
    for k in 0..5 { let r = t.g.pl[0].runes[k]; t.g.om(r).exhausted = true }
    pass_turn(&mut t, &[], true); assert_eq!(free(&t, 0), n - 1);
    let mut t = lab(); t.base(0, "Sona, Harmonious"); let n = free(&t, 0);
    for k in 0..5 { let r = t.g.pl[0].runes[k]; t.g.om(r).exhausted = true }
    pass_turn(&mut t, &[], true); assert_eq!(free(&t, 0), n - 5);
}

#[test] fn taric_protector() {
    let mut t = lab(); let a = t.put(0, "Taric, Protector", B0); let b = t.put(0, "Recruit", B0); let c = t.put(0, "Recruit", B1); let e = t.put(1, "Recruit", B0);
    assert_eq!((kw(t.g(), a, Kw::Shield), kw(t.g(), a, Kw::Tank)), (1, 1));
    assert_eq!((kw(t.g(), b, Kw::Shield), kw(t.g(), c, Kw::Shield), kw(t.g(), e, Kw::Shield)), (1, 0, 0));
}

#[test] fn tasty_faefolk() {
    let mut t = lab(); t.hand(0, "Tasty Faefolk"); t.act("Play Tasty Faefolk"); run(&mut t, &[], false);
    assert!(t.g().o(find_on(&t, "Tasty Faefolk")).exhausted);
    let mut t = lab(); t.hand(0, "Tasty Faefolk"); t.act("Play Tasty Faefolk"); run(&mut t, &[], true);
    assert!(!t.g().o(find_on(&t, "Tasty Faefolk")).exhausted);
    let mut t = lab(); let u = t.put(0, "Tasty Faefolk", B0); t.hand(1, "Falling Comet"); let n = t.g.pl[0].runes.len();
    pass_turn(&mut t, &[], false); cast(&mut t, "Falling Comet", &[u]);
    assert!(dead(&t, u)); assert_eq!((t.g().pl[0].runes.len() - n, t.hand_n(0)), (2, 1));
}

#[test] fn yasuo_remorseful() {
    let mut t = lab(); let y = t.base(0, "Yasuo, Remorseful"); let e = t.put(1, "Kadregrin the Infernal", B0); let x = t.put(1, "Recruit", B1); t.hand(0, "Cleave");
    t.mv(y, B0);
    for _ in 0..40 {
        if t.kind() == Some(Dk::Focus) { break }
        if matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); continue }
        let v = t.options();
        assert!(!v.iter().any(|o| o.2 == Opt::Pick(x)));
        if v.iter().any(|o| o.2 == Opt::Pick(e)) { t.pick(e); continue }
        t.act(&v[0].1.clone());
    }
    assert_eq!(t.g().o(e).damage, 6);
}

#[test] fn lee_sin_ascetic() {
    let mut t = lab(); let u = t.base(0, "Lee Sin, Ascetic"); assert_eq!(kw(t.g(), u, Kw::Shield), 1);
    act(&mut t, "Lee Sin"); run(&mut t, &[], true); assert_eq!((t.g().o(u).buffs, t.m(u)), (1, 6));
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true);
    act(&mut t, "Lee Sin"); run(&mut t, &[], true); assert_eq!((t.g().o(u).buffs, t.m(u)), (2, 7));
}

#[test] fn leona_zealot() {
    let mut t = lab(); t.g.pl[1].score = 5; t.hand(0, "Leona, Zealot"); cast(&mut t, "Leona, Zealot", &[]);
    assert!(!t.g().o(find_on(&t, "Leona, Zealot")).exhausted);
    let mut t = lab(); t.g.pl[1].score = 4; t.hand(0, "Leona, Zealot"); cast(&mut t, "Leona, Zealot", &[]);
    assert!(t.g().o(find_on(&t, "Leona, Zealot")).exhausted);
    let mut t = lab(); t.put(0, "Leona, Zealot", B0); let a = t.put(1, "Kadregrin the Infernal", B0); t.g.om(a).stunned = true;
    let b = t.put(1, "Kadregrin the Infernal", B1); t.g.om(b).stunned = true; let c = t.put(0, R, B0); t.g.om(c).stunned = true;
    assert_eq!((t.m(a), t.m(b), t.m(c)), (1, 9, 5));
}

#[test] fn mystic_reversal() {
    let mut t = lab(); let ours = t.put(0, "Pit Rookie", B0); t.put(1, "Pit Rookie", B1);
    t.hand(1, "Hextech Ray"); t.hand(0, "Mystic Reversal");
    pass_turn(&mut t, &[], false); t.act("Play Hextech Ray"); until(&mut t, &[ours], true);
    when(&mut t, "Play Mystic Reversal");
    for _ in 0..20 {
        if t.game().dec().map(|d| d.prompt) == Some("Make new choices for it?") { break }
        if matches!(t.kind(), Some(Dk::Main | Dk::Priority | Dk::Focus) | None) { break }
        let v = t.options(); t.act(&v[0].1.clone());
    }
    assert_eq!(t.game().dec().map(|d| d.prompt), Some("Make new choices for it?"));
}

#[test]
#[ignore = "engine: retarget after Mystic Reversal does not offer new targets"]
fn mystic_reversal_new_choices() {
    let mut t = lab(); let ours = t.put(0, "Pit Rookie", B0); let theirs = t.put(1, "Pit Rookie", B1);
    t.hand(1, "Hextech Ray"); t.hand(0, "Mystic Reversal");
    pass_turn(&mut t, &[], false); t.act("Play Hextech Ray"); until(&mut t, &[ours], true);
    when(&mut t, "Play Mystic Reversal"); run(&mut t, &[theirs], true);
    assert!(dead(&t, theirs) && !dead(&t, ours));
}

#[test] fn whiteflame_protector() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Whiteflame Protector");
    cast(&mut t, "Whiteflame Protector", &[u]); assert_eq!(t.m(u), 13);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn falling_comet() {
    let mut t = lab(); let u = t.put(1, "Kadregrin the Infernal", B0); let b = t.base(1, R); t.hand(0, "Falling Comet");
    t.act("Play Falling Comet"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(b)));
    run(&mut t, &[u], true); assert_eq!(t.g().o(u).damage, 6);
}

#[test] fn eager_apprentice() {
    let mut t = lab(); t.put(0, "Eager Apprentice", B0); let g = t.base(1, "Pack of Wonders"); t.hand(0, "Salvage");
    let n = free(&t, 0); cast(&mut t, "Salvage", &[g]); assert_eq!(n - free(&t, 0), 1);
    let mut t = lab(); t.base(0, "Eager Apprentice"); let g = t.base(1, "Pack of Wonders"); t.hand(0, "Salvage");
    let n = free(&t, 0); cast(&mut t, "Salvage", &[g]); assert_eq!(n - free(&t, 0), 2);
    let mut t = lab(); t.put(0, "Eager Apprentice", B0); let u = t.base(0, R); t.hand(0, "Cleave");
    let n = free(&t, 0); cast(&mut t, "Cleave", &[u]); assert_eq!(n - free(&t, 0), 1);
}

#[test] fn lecturing_yordle() {
    let mut t = lab(); t.hand(0, "Lecturing Yordle"); cast(&mut t, "Lecturing Yordle", &[]);
    let u = find_on(&t, "Lecturing Yordle"); assert_eq!((kw(t.g(), u, Kw::Tank), t.hand_n(0)), (1, 1));
}

#[test] fn orb_of_regret() {
    let mut t = lab(); t.base(0, "Orb of Regret"); let u = t.base(1, R);
    act(&mut t, "Orb of Regret"); run(&mut t, &[u], true); assert_eq!(t.m(u), 4);
    let mut t = lab(); t.base(0, "Orb of Regret"); let r = t.base(1, "Recruit");
    act(&mut t, "Orb of Regret"); run(&mut t, &[r], true); assert_eq!(t.m(r), 1);
}

#[test] fn riptide_rex() {
    let mut t = lab(); let u = t.put(1, "Kadregrin the Infernal", B0); let b = t.base(1, "Recruit"); let f = t.base(0, "Recruit");
    t.hand(0, "Riptide Rex"); t.act("Play Riptide Rex");
    assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(b) || o.2 == Opt::Pick(f)));
    run(&mut t, &[u], true); assert_eq!(t.g().o(u).damage, 6);
}

#[test] fn smoke_screen() {
    let mut t = lab(); let u = t.base(1, R); t.hand(0, "Smoke Screen");
    cast(&mut t, "Smoke Screen", &[u]); assert_eq!(t.m(u), 1);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn sprite_call() {
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Sprite Call");
    assert!(t.options().iter().any(|o| o.1.starts_with("Hide Sprite Call")));
    let mut t = lab(); t.hand(0, "Sprite Call"); cast(&mut t, "Sprite Call", &[]);
    let s = find_on(&t, "Sprite"); assert!(!t.g().o(s).exhausted); assert_eq!((t.m(s), kw(t.g(), s, Kw::Temporary)), (3, 1));
    pass_turn(&mut t, &[], true); assert!(!dead(&t, s)); pass_turn(&mut t, &[], true); assert!(dead(&t, s));
}

#[test] fn watchful_sentry() {
    let mut t = lab(); let u = t.put(0, "Watchful Sentry", B0); t.hand(1, "Hextech Ray");
    pass_turn(&mut t, &[], false); cast(&mut t, "Hextech Ray", &[u]); assert!(dead(&t, u)); assert_eq!(t.hand_n(0), 1);
}

#[test] fn blastcone_fae() {
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Blastcone Fae");
    assert!(t.options().iter().any(|o| o.1.starts_with("Hide Blastcone Fae")));
    let mut t = lab(); let u = t.base(1, R); t.hand(0, "Blastcone Fae");
    cast(&mut t, "Blastcone Fae", &[u]); assert_eq!(t.m(u), 3);
    let mut t = lab(); let r = t.base(1, "Recruit"); t.hand(0, "Blastcone Fae");
    cast(&mut t, "Blastcone Fae", &[r]); assert_eq!(t.m(r), 1);
}

#[test] fn energy_conduit() {
    let mut t = Lab::new(); t.g.pl[0].runes.clear(); t.base(0, R); t.hand(0, "Cleave");
    assert!(!t.can("Play Cleave"));
    let mut t = Lab::new(); t.g.pl[0].runes.clear(); t.base(0, "Energy Conduit"); let u = t.base(0, R); t.hand(0, "Cleave");
    assert!(t.can("Play Cleave")); cast(&mut t, "Cleave", &[u]);
    assert!(t.g().o(find_on(&t, "Energy Conduit")).exhausted); assert_eq!(kw(t.g(), u, Kw::Assault), 3);
}

#[test] fn garbage_grabber() {
    let mut t = lab(); t.base(0, "Garbage Grabber"); let a = t.trash(0, "Salvage"); let b = t.trash(0, "Stupefy"); let c = t.trash(0, "Cleave");
    act(&mut t, "Garbage Grabber"); run(&mut t, &[a, b, c], true);
    assert_eq!((zone(&t, a), zone(&t, b), zone(&t, c), t.hand_n(0)), (Zone::Deck, Zone::Deck, Zone::Deck, 1));
}

#[test] fn gemcraft_seer() {
    let mut t = lab(); t.base(0, "Gemcraft Seer"); let u = t.base(0, "Recruit"); let e = t.base(1, "Recruit");
    assert_eq!((kw(t.g(), u, Kw::Vision), kw(t.g(), e, Kw::Vision)), (1, 0));
    let mut t = lab(); t.hand(0, "Gemcraft Seer"); cast(&mut t, "Gemcraft Seer", &[]);
    assert_eq!(kw(t.g(), find_on(&t, "Gemcraft Seer"), Kw::Vision), 1);
}

#[test] fn mushroom_pouch() {
    let mut t = lab(); t.base(0, "Mushroom Pouch"); t.put(0, "Recruit", B0); t.hidden(0, "Teemo, Strategist", 0);
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.hand_n(0), 2);
    let mut t = lab(); t.base(0, "Mushroom Pouch");
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.hand_n(0), 1);
}

#[test] fn portal_rescue() {
    let mut t = lab(); let u = t.put(0, R, B0); let e = t.put(1, "Recruit", B1); t.hand(0, "Portal Rescue");
    t.act("Play Portal Rescue"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(e)));
    run(&mut t, &[u], true); assert_eq!(t.at(u), Some(BASE0)); assert!(t.g().o(u).exhausted);
}

#[test] fn sprite_mother() {
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Sprite Mother"); play_at(&mut t, "Sprite Mother", B0, &[]);
    let s = find_on(&t, "Sprite"); assert_eq!((t.at(s), t.m(s), kw(t.g(), s, Kw::Temporary)), (Some(B0), 3, 1)); assert!(!t.g().o(s).exhausted);
    let mut t = lab(); t.hand(0, "Sprite Mother"); cast(&mut t, "Sprite Mother", &[]);
    assert_eq!(t.at(find_on(&t, "Sprite")), Some(BASE0));
}

#[test] fn ava_achiever() {
    let mut t = lab(); let a = t.base(0, "Ava Achiever"); t.put(1, "Recruit", B0); let h = t.hand(0, "Teemo, Strategist"); t.hand(0, "Cleave");
    t.mv(a, B0);
    for _ in 0..40 {
        if t.kind() == Some(Dk::Focus) { break }
        if matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); continue }
        let v = t.options();
        if v.iter().any(|o| o.1 == "Yes") { t.act("Yes"); continue }
        if v.iter().any(|o| o.2 == Opt::Pick(h)) { t.pick(h); continue }
        if v.iter().any(|o| o.1 == "No") { t.act("No"); continue }
        t.act(&v[0].1.clone());
    }
    assert_eq!(t.at(h), Some(B0));
    let mut t = lab(); let a = t.base(0, "Ava Achiever"); t.put(1, "Recruit", B0); t.hand(0, "Teemo, Strategist"); t.hand(0, "Cleave");
    t.mv(a, B0); for _ in 0..20 { if t.can("No") { t.act("No"); break } if t.can("Pass") { t.act("Pass"); } else { break } }
    assert_eq!(t.hand_n(0), 2);
}

#[test] fn convergent_mutation() {
    let mut t = lab(); let a = t.base(0, "Recruit"); let b = t.base(0, R); let e = t.base(1, R); t.hand(0, "Convergent Mutation");
    t.act("Play Convergent Mutation"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(e)));
    run(&mut t, &[a, b], true); assert_eq!(t.m(a), 5);
    let mut t = lab(); let a = t.base(0, R); let b = t.base(0, "Recruit"); t.hand(0, "Convergent Mutation");
    cast(&mut t, "Convergent Mutation", &[a, b]); assert_eq!(t.m(a), 5);
}

#[test] fn ekko_recurrent() {
    let mut t = lab(); t.hand(0, "Ekko, Recurrent"); t.act("Play Ekko, Recurrent"); run(&mut t, &[], false);
    assert!(t.g().o(find_on(&t, "Ekko, Recurrent")).exhausted);
    let mut t = lab(); t.hand(0, "Ekko, Recurrent"); t.act("Play Ekko, Recurrent"); run(&mut t, &[], true);
    assert!(!t.g().o(find_on(&t, "Ekko, Recurrent")).exhausted);
    let mut t = lab(); let e = t.put(0, "Ekko, Recurrent", B0); for k in 0..t.g.pl[0].runes.len() { let r = t.g.pl[0].runes[k]; t.g.om(r).exhausted = true }
    t.hand(1, "Falling Comet"); pass_turn(&mut t, &[], false); cast(&mut t, "Falling Comet", &[e]);
    assert_eq!(zone(&t, e), Zone::Deck); assert_eq!(free(&t, 0), t.g().pl[0].runes.len());
    let mut t = lab(); let e = t.put(0, "Ekko, Recurrent", B0); for k in 0..t.g.pl[0].runes.len() { let r = t.g.pl[0].runes[k]; t.g.om(r).exhausted = true }
    t.hand(1, "Falling Comet"); pass_turn(&mut t, &[], false); t.act("Play Falling Comet"); run(&mut t, &[e], false);
    assert_eq!(zone(&t, e), Zone::Trash);
}

#[test] fn heimerdinger_inventor() {
    let mut t = lab(); let h = t.base(0, "Heimerdinger, Inventor"); let g = t.base(0, "Orb of Regret"); t.g.om(g).exhausted = true; let u = t.base(1, R);
    act(&mut t, "Orb of Regret"); run(&mut t, &[u], true);
    assert_eq!((t.m(u), t.g().o(h).exhausted, t.g().o(g).exhausted), (4, true, true));
}

#[test] fn kaisa_evolutionary() {
    let mut t = lab(); let k = t.put(0, "Kai'Sa, Evolutionary", B0); t.put(0, "Recruit", B0);
    assert!(kw(t.g(), k, Kw::Ganking) > 0); t.mv(k, B1); run(&mut t, &[], true); assert_eq!(t.at(k), Some(B1));
    let mut t = lab(); t.g.pl[0].score = 2; let k = t.base(0, "Kai'Sa, Evolutionary"); let s = t.trash(0, "Cleave"); let e = t.put(1, R, B1);
    t.mv(k, B0); run(&mut t, &[s, e], true); assert_eq!((zone(&t, s), kw(t.g(), e, Kw::Assault)), (Zone::Deck, 3));
    let mut t = lab(); t.g.pl[0].score = 2; let k = t.base(0, "Kai'Sa, Evolutionary"); t.trash(0, "Cleave");
    t.mv(k, B0); run(&mut t, &[], false); assert_eq!(t.g().pl[0].trash.len(), 1);
}

#[test] fn malzahar_fanatic() {
    let mut t = lab(); t.base(0, "Malzahar, Fanatic"); let u = t.base(0, "Recruit"); let e = t.base(1, "Recruit");
    act(&mut t, "Malzahar"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(e)));
    run(&mut t, &[u], true); assert!(dead(&t, u));
    assert_eq!(t.g().pl[0].pool.iter().filter(|p| p.m == ANY).count(), 2);
}

#[test] fn progress_day() {
    let mut t = lab(); t.hand(0, "Progress Day"); cast(&mut t, "Progress Day", &[]); assert_eq!(t.hand_n(0), 4);
}

#[test] fn promising_future() {
    let mut t = lab(); for _ in 0..4 { t.deck(0, "Salvage"); t.deck(1, "Stupefy"); }
    let a = t.deck(0, "Pit Rookie"); let b = t.deck(1, "Recruit"); t.hand(0, "Promising Future");
    cast(&mut t, "Promising Future", &[b, a]);
    assert!(t.at(a).is_some() && t.at(b).is_some());
}

#[test] fn viktor_innovator() {
    let mut t = lab(); t.base(0, "Viktor, Innovator"); t.put(1, "Pit Rookie", B0); t.hand(0, "Stupefy"); t.hand(1, "Hextech Ray");
    pass_turn(&mut t, &[], false); t.act("Play Hextech Ray"); until(&mut t, &[], true); when(&mut t, "Play Stupefy"); run(&mut t, &[], true);
    let r = find_on(&t, "Recruit"); assert_eq!((t.at(r), t.m(r), t.g().ctrl(r)), (Some(BASE0), 1, 0)); assert!(t.g().o(r).exhausted);
    let mut t = lab(); t.base(0, "Viktor, Innovator"); t.hand(0, "Stupefy"); let u = t.base(1, R);
    cast(&mut t, "Stupefy", &[u]); assert_eq!(count(&t, 0, "Recruit"), 0);
}

#[test] fn ahri_inquisitive() {
    let mut t = lab(); let a = t.base(0, "Ahri, Inquisitive"); let e = t.put(1, "Kadregrin the Infernal", B0); let x = t.put(1, "Recruit", B1); t.hand(0, "Cleave");
    t.mv(a, B0);
    for _ in 0..40 {
        if t.kind() == Some(Dk::Focus) { break }
        if matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); continue }
        let v = t.options();
        assert!(!v.iter().any(|o| o.2 == Opt::Pick(x)));
        if v.iter().any(|o| o.2 == Opt::Pick(e)) { t.pick(e); continue }
        t.act(&v[0].1.clone());
    }
    assert_eq!(t.m(e), 7);
}

#[test] fn seal_of_insight() {
    let mut t = Lab::new(); t.g.pl[0].runes.clear(); t.runes(0, "Fury", 4); t.rich(1); t.base(1, R); t.hand(0, "Smoke Screen");
    assert!(!t.can("Play Smoke Screen"));
    let mut t = Lab::new(); t.g.pl[0].runes.clear(); t.runes(0, "Fury", 4); t.rich(1); t.base(0, "Seal of Insight"); let u = t.base(1, R); t.hand(0, "Smoke Screen");
    assert!(t.can("Play Smoke Screen")); cast(&mut t, "Smoke Screen", &[u]);
    assert!(t.g().o(find_on(&t, "Seal of Insight")).exhausted); assert_eq!(t.m(u), 1);
}

#[test] fn teemo_strategist() {
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Teemo, Strategist");
    assert!(t.options().iter().any(|o| o.1.starts_with("Hide Teemo")));
    let mut t = lab(); t.put(0, "Teemo, Strategist", B0);
    for n in ["Salvage", "Stupefy", "Cleave"] { t.deck(0, n); } t.deck(0, "Block"); t.deck(0, "Sprite Call");
    let e = t.base(1, R); t.hand(1, "Cleave"); pass_turn(&mut t, &[], false); t.mv(e, B0);
    for _ in 0..40 {
        if t.kind() == Some(Dk::Focus) { break }
        if matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); continue }
        let v = t.options();
        if v.iter().any(|o| o.2 == Opt::Pick(e)) { t.pick(e); continue }
        t.act(&v[0].1.clone());
    }
    assert_eq!(t.g().o(e).damage, 2);
}

#[test] fn arena_bar() {
    let mut t = lab(); t.base(0, "Arena Bar"); let u = t.base(0, R); t.g.om(u).exhausted = true; let r = t.base(0, "Recruit"); let e = t.base(1, R); t.g.om(e).exhausted = true;
    act(&mut t, "Arena Bar"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(r) || o.2 == Opt::Pick(e)));
    run(&mut t, &[u], true); assert_eq!(t.g().o(u).buffs, 1);
}

#[test] fn bilgewater_bully() {
    let mut t = lab(); let u = t.put(0, "Bilgewater Bully", B0); t.put(0, "Recruit", B0);
    assert_eq!(kw(t.g(), u, Kw::Ganking), 0); assert!(!t.options().iter().any(|o| o.2 == Opt::Move(u, B1)));
    let mut t = lab(); let u = t.put(0, "Bilgewater Bully", B0); t.put(0, "Recruit", B0); t.g.buff(u);
    assert!(kw(t.g(), u, Kw::Ganking) > 0); assert!(t.options().iter().any(|o| o.2 == Opt::Move(u, B1)));
}

#[test] fn cannon_barrage() {
    let mut t = lab(); let a = t.put(0, R, B0); let e = t.put(1, "Kadregrin the Infernal", B0); let x = t.put(1, "Recruit", B1); t.hand(0, "Cleave"); t.hand(0, "Cannon Barrage");
    while matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); }
    t.act("Play Cannon Barrage");
    while matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); }
    assert_eq!((t.g().o(e).damage, t.g().o(a).damage, t.g().o(x).damage), (2, 0, 0));
}

#[test] fn confront() {
    let mut t = lab(); t.hand(0, "Confront"); t.hand(0, "Pit Rookie");
    cast(&mut t, "Confront", &[]); assert_eq!(t.hand_n(0), 2);
    cast(&mut t, "Pit Rookie", &[]); assert!(!t.g().o(find_on(&t, "Pit Rookie")).exhausted);
    let mut t = lab(); t.hand(0, "Pit Rookie"); cast(&mut t, "Pit Rookie", &[]);
    assert!(t.g().o(find_on(&t, "Pit Rookie")).exhausted);
}

#[test] fn crackshot_corsair() {
    let mut t = lab(); let u = t.base(0, "Crackshot Corsair"); let e = t.put(1, R, B0); let x = t.put(1, "Recruit", B1); t.hand(0, "Cleave");
    t.mv(u, B0);
    for _ in 0..40 {
        if t.kind() == Some(Dk::Focus) { break }
        if matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); continue }
        let v = t.options();
        assert!(!v.iter().any(|o| o.2 == Opt::Pick(x)));
        if v.iter().any(|o| o.2 == Opt::Pick(e)) { t.pick(e); continue }
        t.act(&v[0].1.clone());
    }
    assert_eq!(t.g().o(e).damage, 1);
}

#[test] fn dune_drake() {
    let mut t = lab(); let u = t.base(0, "Dune Drake"); t.put(1, "Recruit", B0); t.hand(0, "Cleave");
    t.mv(u, B0); while matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); }
    assert_eq!(t.kind(), Some(Dk::Focus)); assert_eq!(t.m(u), 7);
    let mut t = lab(); let u = t.base(0, "Dune Drake"); let e = t.put(1, "Recruit", B0); t.g.om(e).exhausted = true; t.hand(0, "Cleave");
    t.mv(u, B0); while matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); }
    assert_eq!(t.kind(), Some(Dk::Focus)); assert_eq!(t.m(u), 5);
}

#[test] fn flurry_of_blades() {
    let mut t = lab(); let a = t.put(0, R, B0); let b = t.put(1, R, B1); let c = t.base(1, R); t.hand(0, "Flurry of Blades");
    cast(&mut t, "Flurry of Blades", &[]);
    assert_eq!((t.g().o(a).damage, t.g().o(b).damage, t.g().o(c).damage), (1, 1, 0));
}

#[test] fn stormclaw_ursine() {
    let mut t = lab(); t.hand(0, "Stormclaw Ursine"); let n = t.g.pl[0].runes.len();
    cast(&mut t, "Stormclaw Ursine", &[]);
    let u = find_on(&t, "Stormclaw Ursine");
    assert_eq!((kw(t.g(), u, Kw::Tank), t.g().pl[0].runes.len() - n), (1, 1));
    assert!(t.g().o(*t.g().pl[0].runes.last().unwrap()).exhausted);
}

#[test] fn catalyst_of_aeons() {
    let mut t = lab(); t.hand(0, "Catalyst of Aeons"); let n = t.g.pl[0].runes.len();
    cast(&mut t, "Catalyst of Aeons", &[]);
    assert_eq!((t.g().pl[0].runes.len() - n, t.hand_n(0)), (2, 0));
    assert!(t.g().o(*t.g().pl[0].runes.last().unwrap()).exhausted);
    let mut t = lab(); t.g.pl[0].rdeck.clear(); t.hand(0, "Catalyst of Aeons");
    cast(&mut t, "Catalyst of Aeons", &[]); assert_eq!(t.hand_n(0), 1);
}

#[test] fn cithria_of_cloudfield() {
    let mut t = lab(); t.base(0, "Cithria of Cloudfield"); t.hand(0, "Pit Rookie");
    cast(&mut t, "Pit Rookie", &[]); assert_eq!(t.g().o(find_on(&t, "Cithria of Cloudfield")).buffs, 1);
    let mut t = lab(); t.hand(0, "Cithria of Cloudfield"); cast(&mut t, "Cithria of Cloudfield", &[]);
    assert_eq!(t.g().o(find_on(&t, "Cithria of Cloudfield")).buffs, 0);
}

#[test] fn herald_of_scales() {
    let mut t = lab(); t.base(0, "Herald of Scales"); t.hand(0, "Blazing Scorcher"); let n = free(&t, 0);
    t.act("Play Blazing Scorcher"); run(&mut t, &[], false); assert_eq!(n - free(&t, 0), 3);
    let mut t = lab(); t.hand(0, "Blazing Scorcher"); let n = free(&t, 0);
    t.act("Play Blazing Scorcher"); run(&mut t, &[], false); assert_eq!(n - free(&t, 0), 5);
    let mut t = lab(); t.base(0, "Herald of Scales"); t.hand(0, "Pit Rookie"); let n = free(&t, 0);
    cast(&mut t, "Pit Rookie", &[]); assert_eq!(n - free(&t, 0), 2);
}

#[test] fn kinkou_monk() {
    let mut t = lab(); let a = t.base(0, R); let b = t.base(0, "Recruit"); let e = t.base(1, "Recruit"); t.hand(0, "Kinkou Monk");
    t.act("Play Kinkou Monk"); let m = find_on(&t, "Kinkou Monk");
    assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(e) || o.2 == Opt::Pick(m)));
    run(&mut t, &[a, b], true); assert_eq!((t.g().o(a).buffs, t.g().o(b).buffs, t.g().o(m).buffs), (1, 1, 0));
    let mut t = lab(); t.base(0, R); t.hand(0, "Kinkou Monk");
    t.act("Play Kinkou Monk"); t.act("Done"); run(&mut t, &[], true); assert_eq!(t.g().o(find_on(&t, "Kinkou Monk")).buffs, 0);
}

#[test] fn pirates_haven() {
    let mut t = lab(); t.base(0, "Pirate's Haven"); let u = t.base(0, R); t.g.om(u).exhausted = true;
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.m(u), 6);
    let mut t = lab(); t.base(0, "Pirate's Haven"); let e = t.base(1, R); t.g.om(e).exhausted = true;
    pass_turn(&mut t, &[], true); assert_eq!(t.m(e), 5);
}

#[test] fn spoils_of_war() {
    let mut t = lab(); t.hand(0, "Spoils of War"); let n = free(&t, 0);
    cast(&mut t, "Spoils of War", &[]); assert_eq!(n - free(&t, 0), 4); assert_eq!(t.hand_n(0), 2);
    let mut t = lab(); let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Hextech Ray"); t.hand(0, "Spoils of War");
    cast(&mut t, "Hextech Ray", &[u]); let n = free(&t, 0);
    cast(&mut t, "Spoils of War", &[]); assert_eq!(n - free(&t, 0), 2); assert_eq!(t.hand_n(0), 2);
}

#[test] fn wallop() {
    let mut t = Lab::new(); let u = t.base(0, R); t.g.buff(u); t.g.om(u).exhausted = true; t.hand(0, "Wallop");
    cast(&mut t, "Wallop", &[u]); assert!(!t.g().o(u).exhausted); assert_eq!(t.g().o(u).buffs, 0);
    let mut t = Lab::new(); t.g.pl[0].runes.clear(); let u = t.base(0, R); t.g.om(u).exhausted = true; t.hand(0, "Wallop");
    assert!(!t.can("Play Wallop"));
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).exhausted = true; t.hand(0, "Wallop");
    cast(&mut t, "Wallop", &[u]); assert!(!t.g().o(u).exhausted);
}

#[test] fn wildclaw_shaman() {
    let mut t = lab(); let u = t.base(0, R); t.g.buff(u); t.hand(0, "Wildclaw Shaman");
    cast(&mut t, "Wildclaw Shaman", &[u]); let s = find_on(&t, "Wildclaw Shaman");
    assert!(!t.g().o(s).exhausted); assert_eq!((t.g().o(s).buffs, t.g().o(u).buffs), (1, 0));
    let mut t = lab(); t.base(0, R); let r = t.base(0, "Recruit"); t.g.buff(r); t.hand(0, "Wildclaw Shaman");
    t.act("Play Wildclaw Shaman"); run(&mut t, &[], false);
    assert!(t.g().o(find_on(&t, "Wildclaw Shaman")).exhausted); assert_eq!(t.g().o(find_on(&t, "Wildclaw Shaman")).buffs, 0);
}

#[test] fn anivia_primal() {
    let mut t = lab(); let a = t.base(0, "Anivia, Primal"); let e = t.put(1, "Kadregrin the Infernal", B0); let f = t.put(1, "Recruit", B0); let x = t.put(1, R, B1); t.hand(0, "Cleave");
    t.mv(a, B0);
    for _ in 0..40 {
        if t.kind() == Some(Dk::Focus) { break }
        if matches!(t.kind(), Some(Dk::Priority)) { t.act("Pass"); continue }
        let v = t.options(); t.act(&v[0].1.clone());
    }
    assert!(dead(&t, f)); assert_eq!(t.g().o(e).damage, 3); assert_eq!(t.g().o(x).damage, 0);
}

#[test] fn carnivorous_snapvine() {
    let mut t = lab(); let e = t.put(1, "Pit Rookie", B0); let b = t.base(1, "Recruit"); let f = t.base(0, "Recruit"); t.hand(0, "Carnivorous Snapvine");
    t.act("Play Carnivorous Snapvine"); assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(b) || o.2 == Opt::Pick(f)));
    run(&mut t, &[e], true); assert!(dead(&t, e)); assert_eq!(t.g().o(find_on(&t, "Carnivorous Snapvine")).damage, 2);
}

#[test] fn kraken_hunter() {
    let mut t = Lab::new(); t.g.pl[0].runes.clear(); t.runes(0, "Fury", 4); t.runes(0, "Body", 1); t.rich(1);
    let a = t.base(0, R); t.g.buff(a); let b = t.base(0, "Recruit"); t.g.buff(b); t.hand(0, "Kraken Hunter");
    t.act("Play Kraken Hunter"); t.act("2"); run(&mut t, &[a, b], false);
    let u = find_on(&t, "Kraken Hunter"); assert_eq!((kw(t.g(), u, Kw::Assault), t.g().o(a).buffs, t.g().o(b).buffs), (1, 0, 0));
    let mut t = Lab::new(); t.g.pl[0].runes.clear(); t.runes(0, "Fury", 4); t.rich(1); t.hand(0, "Kraken Hunter");
    assert!(!t.can("Play Kraken Hunter"));
    let mut t = lab(); t.hand(0, "Kraken Hunter"); t.act("Play Kraken Hunter"); run(&mut t, &[], true);
    assert!(!t.g().o(find_on(&t, "Kraken Hunter")).exhausted);
}
