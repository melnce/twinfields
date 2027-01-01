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
    let mut t = lab(); t.legend(0, "Lucian, Purifier"); let u = t.base(0, R); let a = t.base(0, "Edge of Night"); let b = t.base(0, "Serrated Dirk"); t.g.om(a).host = u; t.g.om(b).host = u;
    assert_eq!(kw(t.g(), u, Kw::Assault), 2);
    let mut t = lab(); t.legend(0, "Lucian, Purifier"); let u = t.base(0, R); t.base(0, "Edge of Night");
    assert_eq!(kw(t.g(), u, Kw::Assault), 0);
    let mut t = lab(); t.legend(0, "Lucian, Purifier"); let u = t.base(1, R); let e = t.base(1, "Edge of Night"); t.g.om(e).host = u;
    assert_eq!(kw(t.g(), u, Kw::Assault), 0);
}

#[test] fn relentless_pursuit() {
    let mut t = lab(); let u = t.base(0, R); let e = t.base(0, "Edge of Night"); t.hand(0, "Relentless Pursuit");
    play_once(&mut t, "Relentless Pursuit", &[u, e], true); assert_eq!((t.at(u), t.g().o(e).host), (Some(BASE0), u));
    let mut t = lab(); let u = t.base(0, R); let e = t.base(0, "Edge of Night"); t.hand(0, "Relentless Pursuit");
    play_once(&mut t, "Relentless Pursuit", &[u, e], false); assert_eq!((t.at(u), t.score(0), t.g().o(e).host), (Some(B0), 1, u));
    let mut t = lab(); let u = t.base(0, R); let e = t.base(1, "Edge of Night"); t.hand(0, "Relentless Pursuit");
    t.act("Play Relentless Pursuit"); for _ in 0..12 { if t.kind() == Some(Dk::PayOptional) { t.act("No"); } else { break } }
    t.pick(u); if t.kind() == Some(Dk::Location) { t.opt(Opt::At(B0)); }
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(e))); run(&mut t, &[], false);
}

#[test] fn void_rush() {
    let mut t = lab(); let u = t.base(0, R); let a = t.deck(0, "Stupefy"); t.deck(0, "Pit Rookie"); t.hand(0, "Void Rush");
    play_once(&mut t, "Void Rush", &[a, u], true); assert_eq!((zone(&t, a), t.hand_n(0), t.m(u)), (Zone::Trash, 1, 4));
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
    let mut t = lab(); let k = t.base(0, "Recruit"); let e = t.put(1, "Pit Rookie", B0); t.hand(0, "Arcane Shift");
    play_once(&mut t, "Arcane Shift", &[k, e], false); assert!(dead(&t, k) && dead(&t, e));
}

#[test] fn renata_glasc_chem_baroness() {
    let mut t = lab(); let l = t.legend(0, "Renata Glasc, Chem-Baroness"); t.put(0, R, B0);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Gold"), 1); assert!(t.g().o(l).exhausted); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
    for near in [false, true] {
        let mut t = lab(); t.legend(0, "Renata Glasc, Chem-Baroness"); t.base(0, "Gold"); t.hand(0, "Stupefy");
        for &r in &t.g.pl[0].runes.clone() { t.g.om(r).exhausted = true }
        if near { t.g.pl[0].score = 5 }
        assert_eq!(t.can("Play Stupefy"), near);
    }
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
