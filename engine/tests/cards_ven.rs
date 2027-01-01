//! Vendetta cards, each checked against its printed text.
use riftbound_engine::{db::*, g::*, lab::*};
mod common;
use common::*;
const R: &str = "Battering Ram"; // 5 Might, no abilities

fn t_bf(t: &Lab, b: usize) -> O { t.g().bfs[b].o }

#[test] fn baccai_sandspinner() {
    let mut t = lab(); let u = t.base(0, "Baccai Sandspinner"); assert_eq!((t.m(u), kw(t.g(), u, Kw::Deflect), kw(t.g(), u, Kw::Assault)), (6, 0, 0));
    let n = free(&t, 0); act(&mut t, "Baccai Sandspinner: Empower"); run(&mut t, &[], true);
    assert_eq!((t.g().o(u).emp, t.m(u), kw(t.g(), u, Kw::Deflect), kw(t.g(), u, Kw::Assault), n - free(&t, 0)), (1, 6, 1, 2, 5));
    let mut t = Lab::new(); t.runes(0, "Fury", 4); t.rich(1); let u = t.base(0, "Baccai Sandspinner"); let n = free(&t, 0);
    act(&mut t, "Baccai Sandspinner: Empower"); run(&mut t, &[], true); assert_eq!((t.g().o(u).emp, n - free(&t, 0)), (1, 2));
}

#[test] fn blade_twirler() {
    let mut t = lab(); let c = t.deck(0, "Stupefy"); let u = t.base(0, "Blade Twirler"); t.mv(u, B0); run(&mut t, &[], true);
    assert_eq!(zone(&t, c), Zone::Trash);
    let mut t = lab(); let a = t.deck(0, "Stupefy"); let b = t.deck(1, "Stupefy"); let u = t.base(0, "Blade Twirler"); t.mv(u, B0);
    while t.kind() != Some(Dk::Main) { if t.can("Player 2") { t.act("Player 2"); break } let s = t.options()[0].1.clone(); t.act(&s); }
    run(&mut t, &[], true); assert_eq!((zone(&t, a), zone(&t, b)), (Zone::Deck, Zone::Trash));
}

#[test] fn brittle_steel() {
    let mut t = lab(); let g = t.base(1, "Pack of Wonders"); let h = t.base(1, "Gold"); let u = t.base(1, R); t.hand(0, "Brittle Steel");
    t.act("Play Brittle Steel"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(u))); run(&mut t, &[g], true);
    assert!(dead(&t, g)); let s = t.g().pl[0].trash.iter().copied().find(|&o| t.g().c(o).name == "Brittle Steel").unwrap();
    cast(&mut t, "Brittle Steel", &[h]); assert!(dead(&t, h)); assert_eq!(zone(&t, s), Zone::Banish);
}

#[test] fn dune_surfer() {
    let mut t = lab(); let tank = t.put(1, "Horns of the Dragon", B0); let r = t.put(1, "Recruit", B0); let d = t.base(0, "Dune Surfer");
    t.mv(d, B0); run(&mut t, &[r], true); assert!(dead(&t, r)); assert!(!dead(&t, tank));
}

#[test] fn forsaken_baccai() {
    let mut t = Lab::new(); t.runes(0, "Fury", 3); t.rich(1); let u = t.base(0, "Forsaken Baccai");
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.m(u), 3);
    pass_turn(&mut t, &[], true); assert_eq!(t.m(u), 2);
    // more runes than the opponent even after they channel
    let mut t = Lab::new(); t.rich(0); t.runes(1, "Fury", 2); let u = t.base(0, "Forsaken Baccai");
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.m(u), 2);
}

#[test] fn oasis_raider() {
    let mut t = Lab::new(); t.runes(0, "Fury", 3); t.rich(1); let u = t.base(0, "Oasis Raider");
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!((t.m(u), kw(t.g(), u, Kw::Ganking)), (6, 1));
    pass_turn(&mut t, &[], true); assert_eq!((t.m(u), kw(t.g(), u, Kw::Ganking)), (4, 0));
    let mut t = Lab::new(); t.rich(0); t.runes(1, "Fury", 2); let u = t.base(0, "Oasis Raider");
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!((t.m(u), kw(t.g(), u, Kw::Ganking)), (4, 0));
}

#[test] fn punching_poro() {
    let mut t = lab(); let u = t.base(0, "Punching Poro"); let c = t.hand(0, "Stupefy"); assert_eq!(t.m(u), 2);
    act(&mut t, "Punching Poro: Empower"); run(&mut t, &[c], true); assert_eq!((t.g().o(u).emp, t.m(u), zone(&t, c)), (1, 3, Zone::Trash));
}

#[test] fn ruthless_strike() {
    let mut t = lab(); let u = t.put(1, R, B0); let b = t.base(1, "Recruit"); t.hand(0, "Ruthless Strike"); t.hand(0, "Stupefy");
    t.act("Play Ruthless Strike"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(b)));
    while t.kind() == Some(Dk::PayOptional) { t.act("No"); } run(&mut t, &[u], true); assert_eq!(t.g().o(u).damage, 3);
    let mut t = lab(); let u = t.put(1, R, B0); t.hand(0, "Ruthless Strike"); t.hand(0, "Stupefy");
    t.act("Play Ruthless Strike"); while t.kind() == Some(Dk::PayOptional) { t.act("Yes"); } run(&mut t, &[], true); assert!(dead(&t, u));
}

#[test] fn baccai_reaper() {
    let mut t = lab(); let e = t.put(1, "Recruit", B0); let u = t.base(0, "Baccai Reaper"); t.mv(u, B0); run(&mut t, &[], true);
    assert_eq!(kw(t.g(), u, Kw::Assault), 2); let _ = e;
    let mut t = lab(); let e = t.put(1, "Recruit", B0); let u = t.base(0, "Baccai Reaper"); t.mv(u, B0); run(&mut t, &[], false);
    assert_eq!(kw(t.g(), u, Kw::Assault), 0); let _ = e;
}

#[test] fn consuming_curse() {
    let mut t = lab(); let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Consuming Curse"); cast(&mut t, "Consuming Curse", &[u]); assert!(dead(&t, u));
    let mut t = lab(); let u = t.put(1, R, B0); t.trash(0, "Consuming Curse"); t.hand(0, "Consuming Curse"); cast(&mut t, "Consuming Curse", &[u]);
    assert_eq!(t.g().o(u).damage, 3);
}

#[test] fn perfect_execution() {
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).exhausted = true; t.hand(0, "Perfect Execution");
    cast(&mut t, "Perfect Execution", &[u]); assert!(!t.g().o(u).exhausted); assert_eq!(kw(t.g(), u, Kw::Assault), 3);
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), u, Kw::Assault), 0);
    let mut t = lab(); let u = t.base(0, R); let v = t.base(0, "Pit Rookie"); t.g.om(u).exhausted = true; t.g.om(v).exhausted = true; t.hand(0, "Perfect Execution");
    cast(&mut t, "Perfect Execution", &[u]); let s = t.g().pl[0].trash.iter().copied().find(|&o| t.g().c(o).name == "Perfect Execution").unwrap();
    cast(&mut t, "Perfect Execution", &[v]); assert!(!t.g().o(v).exhausted); assert_eq!(zone(&t, s), Zone::Banish);
}

#[test] fn shadow_assassin() {
    let mut t = lab(); t.hand(0, "Shadow Assassin"); cast(&mut t, "Shadow Assassin", &[]); assert!(t.g().o(find_on(&t, "Shadow Assassin")).exhausted);
    let mut t = lab(); t.trash(0, "Shadow Assassin"); t.hand(0, "Shadow Assassin"); cast(&mut t, "Shadow Assassin", &[]);
    assert!(!t.g().o(find_on(&t, "Shadow Assassin")).exhausted);
}

#[test] fn shadow_fiend() {
    let mut t = lab(); let u = t.base(0, "Shadow Fiend"); assert_eq!(kw(t.g(), u, Kw::Assault), 0);
    let n = free(&t, 0); let r = t.g().pl[0].runes.len(); act(&mut t, "Shadow Fiend: Empower"); run(&mut t, &[], true);
    assert_eq!((t.g().o(u).emp, kw(t.g(), u, Kw::Assault), r - t.g().pl[0].runes.len()), (1, 3, 1)); let _ = n;
}

#[test] fn decree_of_rage() {
    let mut t = lab(); let (calm, fury) = (t.base(1, "Clockwork Keeper"), t.base(1, R)); t.hand(0, "Decree of Rage");
    t.hand(1, "Not So Fast"); t.act("Play Decree of Rage");
    if t.can("Play Not So Fast") { t.act("Play Not So Fast"); run(&mut t, &[], true); }
    run(&mut t, &[calm], true); assert!(dead(&t, calm)); assert!(!dead(&t, fury));
}

#[test] fn eclipse_dragon() {
    let mut t = lab(); t.hand(0, "Eclipse Dragon"); t.act("Play Eclipse Dragon"); while t.kind() == Some(Dk::PayOptional) { t.act("No"); } run(&mut t, &[], true);
    assert!(t.g().o(find_on(&t, "Eclipse Dragon")).exhausted);
    let mut t = lab(); t.hand(0, "Eclipse Dragon"); t.act("Play Eclipse Dragon"); while t.kind() == Some(Dk::PayOptional) { t.act("Yes"); } run(&mut t, &[], true);
    assert!(!t.g().o(find_on(&t, "Eclipse Dragon")).exhausted);
    let mut t = Lab::new(); t.runes(0, "Fury", 4); t.rich(1); t.deck(0, "Stupefy"); let u = t.base(0, "Eclipse Dragon"); t.mv(u, B0); run(&mut t, &[], true);
    assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); t.deck(0, "Stupefy"); let u = t.base(0, "Eclipse Dragon"); t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 0);
}

#[test] fn morgana_vindictive() {
    let mut t = lab(); let u = t.put(1, "Pit Rookie", B0); t.g.om(u).damage = 1; t.hand(0, "Morgana, Vindictive");
    cast(&mut t, "Morgana, Vindictive", &[u]); assert!(dead(&t, u));
    let mut t = lab(); let u = t.put(1, R, B0); t.hand(0, "Morgana, Vindictive"); cast(&mut t, "Morgana, Vindictive", &[u]);
    assert_eq!(t.g().o(u).damage, 0);
}

#[test] fn rage_amplifier() {
    let mut t = lab(); let g = t.base(0, "Rage Amplifier"); let (a, b, e) = (t.base(0, R), t.put(0, "Recruit", B0), t.put(1, R, B1));
    assert_eq!((t.m(a), t.m(b), t.m(e)), (6, 2, 5));
    t.g.om(g).emp = 1; assert_eq!((t.m(a), t.m(b), t.m(e)), (7, 3, 5));
}

#[test] fn renekton_rage_fueled() {
    let mut t = Lab::new(); t.runes(0, "Fury", 4); t.rich(1); let (here, away, friend) = (t.put(1, "Pit Rookie", B0), t.put(1, "Recruit", B1), t.base(0, "Recruit"));
    let u = t.base(0, "Renekton, Rage Fueled"); t.mv(u, B0); run(&mut t, &[], true);
    assert!(dead(&t, here)); assert!(!dead(&t, away)); assert!(!dead(&t, friend));
    let mut t = lab(); let here = t.put(1, "The Empyrean", B0); let u = t.base(0, "Renekton, Rage Fueled"); t.mv(u, B0); run(&mut t, &[], true);
    assert!(!dead(&t, here));
}

#[test] fn twilight_reveler() {
    let mut t = lab(); let e = t.put(1, "Recruit", B0); let other = t.base(0, R); t.g.om(other).exhausted = true; let u = t.base(0, "Twilight Reveler");
    t.mv(u, B0); until(&mut t, &[], true); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(u))); run(&mut t, &[other], true);
    assert!(!t.g().o(other).exhausted); let _ = e;
}

#[test] fn endless_riches() {
    let mut t = lab(); let h = t.hand(0, "Stupefy"); let tr = t.trash(0, "Salvage"); t.deck(0, "Pit Rookie"); let u = t.base(0, "Pit Rookie"); t.put(1, R, B0);
    t.hand(0, "Endless Riches"); cast(&mut t, "Endless Riches", &[]);
    assert_eq!((zone(&t, h), zone(&t, tr)), (Zone::Banish, Zone::Banish));
    assert!(t.g().pl[0].trash.iter().any(|&o| t.g().c(o).name == "Pit Rookie"));
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(zone(&t, u), Zone::Banish);
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.hand_n(0), 0);
    assert!(t.can("Play Pit Rookie"));
}

#[test] fn zed_from_the_shadows() {
    let mut t = lab(); t.hand(0, "Zed, From the Shadows"); t.hand(0, "Stupefy");
    t.act("Play Zed, From the Shadows"); while t.kind() == Some(Dk::PayOptional) { t.act("Yes"); } run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Shadow Clone"), 1); let c = find_on(&t, "Shadow Clone"); assert_eq!((t.m(c), t.at(c)), (0, Some(BASE0)));
    let mut t = lab(); t.hand(0, "Zed, From the Shadows"); t.hand(0, "Stupefy");
    t.act("Play Zed, From the Shadows"); while t.kind() == Some(Dk::PayOptional) { t.act("No"); } run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Shadow Clone"), 0);
}

#[test] fn affectionate_poro() {
    let mut t = lab(); t.put(1, "Shadow Clone", B0); let u = t.base(0, "Affectionate Poro"); t.mv(u, B0); run(&mut t, &[], true);
    assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); t.put(1, R, B0); let u = t.base(0, "Affectionate Poro"); t.mv(u, B0); run(&mut t, &[], true);
    assert_eq!(t.hand_n(0), 0);
}

#[test] fn esteemed_hierophant() {
    let mut t = lab(); let u = t.put(1, "Esteemed Hierophant", B0); t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[u]);
    assert_eq!(t.g().o(u).damage, 0);
    let mut t = Lab::new(); t.rich(0); t.runes(1, "Fury", 6); let u = t.put(1, "Esteemed Hierophant", B0); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[u]); assert_eq!(t.g().o(u).damage, 3);
}

#[test] fn field_musicians() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Field Musicians"); cast(&mut t, "Field Musicians", &[u]); assert_eq!(t.m(u), 8);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn mournful_witness() {
    let mut t = lab(); t.put(1, "Shadow Clone", B0); let u = t.base(0, "Mournful Witness"); t.mv(u, B0); run(&mut t, &[], true);
    assert_eq!((t.g().o(u).emp, t.m(u)), (1, 4));
}

#[test] fn ol_poro() {
    let mut t = lab(); t.hand(0, "Ol' Poro"); assert!(!t.can("Play Ol' Poro"));
    let mut t = lab(); t.g.pl[0].turns = 4; t.hand(0, "Ol' Poro"); assert!(t.can("Play Ol' Poro"));
}

#[test] fn serene_ascetic() {
    let mut t = lab(); let u = t.base(0, "Serene Ascetic"); assert_eq!((kw(t.g(), u, Kw::Deflect), kw(t.g(), u, Kw::Shield)), (0, 0));
    let n = free(&t, 0); act(&mut t, "Serene Ascetic: Empower"); run(&mut t, &[], true);
    assert_eq!((t.g().o(u).emp, kw(t.g(), u, Kw::Deflect), kw(t.g(), u, Kw::Shield), n - free(&t, 0)), (1, 1, 3, 3));
}

#[test] fn frostcoat_mother() {
    let mut t = lab(); let u = t.base(0, "Frostcoat Mother"); let n = free(&t, 0);
    act(&mut t, "Frostcoat Mother: Empower"); run(&mut t, &[], true); assert_eq!((t.g().o(u).emp, t.m(u), n - free(&t, 0)), (1, 6, 0));
    let mut t = Lab::new(); t.runes(0, "Fury", 8); t.rich(1); let u = t.base(0, "Frostcoat Mother"); let n = free(&t, 0);
    act(&mut t, "Frostcoat Mother: Empower"); run(&mut t, &[], true); assert_eq!((t.g().o(u).emp, n - free(&t, 0)), (1, 4));
}

#[test] fn pakaa_protector() {
    let mut t = lab(); let c = t.deck(0, "Pit Rookie"); let u = t.base(0, "Pakaa Protector"); t.mv(u, B0); run(&mut t, &[], true);
    assert_eq!((zone(&t, c), t.m(u)), (Zone::Hand, 4));
    let mut t = lab(); let c = t.deck(0, "Stupefy"); let u = t.base(0, "Pakaa Protector"); t.mv(u, B0); run(&mut t, &[], true);
    assert_eq!((zone(&t, c), t.m(u)), (Zone::Trash, 6)); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 4);
}

#[test] fn resonating_strike() {
    let mut t = lab(); let here = t.put(0, "Recruit", B0); let u = t.base(0, R); t.hand(0, "Resonating Strike");
    t.act("Play Resonating Strike"); let b = t_bf(&t, 0);
    for _ in 0..8 { if t.options().iter().any(|x| x.2 == Opt::Pick(b)) { t.pick(b); break } if t.can("Pass") { t.act("Pass"); } else { break } }
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(here))); run(&mut t, &[u], true);
    assert_eq!((t.at(u), t.m(u)), (Some(B0), 7)); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
    let mut t = lab(); t.put(1, "Recruit", B0); t.base(0, R); t.hand(0, "Resonating Strike");
    assert!(!t.can("Play Resonating Strike"));
}
