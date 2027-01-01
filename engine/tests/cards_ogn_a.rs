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
    assert_eq!(t.kind(), Some(Dk::Focus)); assert_eq!(t.m(w), 2);
}
