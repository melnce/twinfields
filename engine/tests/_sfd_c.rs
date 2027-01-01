#[test] fn ancient_warmonger() {
    let mut t = lab(); let w = t.base(0, "Ancient Warmonger"); t.put(1, "Recruit", B0); t.put(1, "Recruit", B0);
    t.mv(w, B0); until(&mut t, &[], false); assert_eq!((kw(t.g(), w, Kw::Assault), t.m(w)), (2, 6));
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
    t.act("Play Windsinger"); for _ in 0..8 { if t.options().iter().any(|x| matches!(x.2, Opt::Pick(_))) { break } if t.kind() == Some(Dk::PayOptional) { t.act("No") } else { let v = t.options(); t.opt(v.iter().find(|x| x.2 == Opt::At(BASE0)).map(|x| x.2).unwrap_or(v[0].2)) } }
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
    let mut t = lab(); let u = t.base(0, R); let e = t.base(0, "Last Rites"); let (a, b) = (t.trash(0, "Stupefy"), t.trash(0, "Cleave")); let p = t.trash(0, "Pit Rookie");
    act(&mut t, "Last Rites"); run(&mut t, &[u, a, b], true); assert_eq!((t.g().o(e).host, t.m(u)), (u, 7)); assert_eq!((zone(&t, a), zone(&t, b)), (Zone::Deck, Zone::Deck));
    t.mv(u, B0); run(&mut t, &[p], true); assert_eq!(t.at(p), Some(BASE0));
}
#[test] fn bonds_of_strength() {
    let mut t = lab(); t.base(0, R); t.hand(0, "Bonds of Strength"); assert!(!t.can("Play Bonds of Strength"));
    let mut t = lab(); let (a, b) = (t.base(0, R), t.base(0, "Recruit")); let e = t.base(1, R); t.hand(0, "Bonds of Strength");
    t.act("Play Bonds of Strength"); for _ in 0..8 { if t.options().iter().any(|x| matches!(x.2, Opt::Pick(_))) { break } if t.kind() == Some(Dk::PayOptional) { t.act("No") } else { let v = t.options(); t.opt(v[0].2) } }
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(e))); t.pick(a); t.pick(b); run(&mut t, &[], false); assert_eq!((t.m(a), t.m(b), t.m(e)), (6, 2, 5));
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
    t.act("Play Sandshifter"); for _ in 0..8 { if t.options().iter().any(|x| matches!(x.2, Opt::Pick(_))) { break } if t.kind() == Some(Dk::PayOptional) { t.act("No") } else { let v = t.options(); t.opt(v.iter().find(|x| x.2 == Opt::At(BASE0)).map(|x| x.2).unwrap_or(v[0].2)) } }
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
    let mut t = lab(); t.put(0, "Recruit", B0); t.hidden(0, "Drag Under", 0); let u = t.put(1, "Pit Rookie", B1); let n = free(&t, 0); let r = t.g().pl[0].runes.len();
    t.act("Play Drag Under from hidden"); run(&mut t, &[u], false); assert!(dead(&t, u)); assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (3, 1));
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
    t.mv(k, B0); run(&mut t, &[sp, e], true); assert_ne!(zone(&t, sp), Zone::Deck);
}
#[test] fn renata_glasc_industrialist() {
    let mut t = lab(); t.base(0, "Renata Glasc, Industrialist"); t.hand(0, "Desert's Call"); play_once(&mut t, "Desert's Call", &[], false);
    let s = find_on(&t, "Sand Soldier"); assert!(!t.g().o(s).exhausted);
    let mut t = lab(); t.base(0, "Renata Glasc, Industrialist"); let p = t.base(0, "Plundering Poro"); t.mv(p, B0); run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Gold"), 1); assert!(!t.g().o(find_on(&t, "Gold")).exhausted);
    let mut t = lab(); let p = t.base(0, "Plundering Poro"); t.mv(p, B0); run(&mut t, &[], true); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
}
#[test] fn soraka_wanderer() {
    let mut t = lab(); let s = t.base(0, "Soraka, Wanderer"); assert_eq!(kw(t.g(), s, Kw::Backline), 1); let r = t.base(0, "Recruit"); let e = t.put(1, R, B0);
    t.mv(r, B0); t.pick(s); run(&mut t, &[], true); assert_eq!((t.at(r), t.g().o(r).exhausted, t.g().o(r).damage), (Some(BASE0), true, 0)); assert!(dead(&t, e));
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
    let mut t = lab(); let c = t.base(0, "Corina Veraza"); t.mv(c, B0); run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Recruit"), 3); assert!(t.g().units().filter(|&o| t.g().c(o).name == "Recruit").all(|o| t.at(o) == Some(B0) && t.g().o(o).exhausted && t.m(o) == 1));
}
