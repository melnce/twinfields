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

fn until_label(t: &mut Lab, s: &str) { for _ in 0..12 { if t.can(s) { return } if t.can("Pass") { t.act("Pass"); } else { let x = t.options()[0].1.clone(); t.act(&x); } } }
#[test] fn sanction() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Sanction");
    t.act("Play Sanction"); run(&mut t, &[u], true);
    assert_eq!(t.g().o(u).emp, 1); pass_turn(&mut t, &[], false); assert_eq!(t.g().o(u).emp, 0);
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).emp = 1; t.hand(0, "Sanction");
    t.act("Play Sanction"); run(&mut t, &[u], true);
    assert_eq!(t.g().o(u).emp, 0); pass_turn(&mut t, &[], false); assert_eq!(t.g().o(u).emp, 1);
    let mut t = lab(); let a = t.base(0, R); let b = t.base(0, "Recruit"); t.g.om(b).emp = 1; t.hand(0, "Sanction");
    t.act("Play Sanction"); until_label(&mut t, "Empower a unit until end of turn");
    assert!(t.can("Empower a unit until end of turn") && t.can("Disempower a unit until end of turn"));
    t.act("Empower a unit until end of turn");
    if t.options().iter().any(|x| x.2 == Opt::Pick(a)) {
        assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(b))); t.pick(a);
    }
    run(&mut t, &[], true); assert_eq!((t.g().o(a).emp, t.g().o(b).emp), (1, 1));
}

#[test] fn sandstone_chimera() {
    let mut t = lab(); t.base(0, "Sandstone Chimera"); let n = t.g.pl[1].runes.len();
    pass_turn(&mut t, &[], true); assert_eq!(t.g().pl[1].runes.len(), n + 2);
    let mut t = lab(); t.put(0, "Sandstone Chimera", B0); let n = t.g.pl[1].runes.len();
    pass_turn(&mut t, &[], true); assert_eq!(t.g().pl[1].runes.len(), n + 1);
}

#[test] fn riven_shattered() {
    let mut t = lab(); let e = t.put(1, R, B0); let r = t.base(0, "Riven, Shattered"); t.mv(r, B0); run(&mut t, &[e], true);
    assert!(!dead(&t, e));
    let mut t = lab(); let e = t.put(1, R, B0); let away = t.put(1, "Recruit", B1); let r = t.base(0, "Riven, Shattered");
    let g = t.base(0, "Edge of Night"); t.g.om(g).host = r; t.mv(r, B0);
    until(&mut t, &[], true); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(away))); run(&mut t, &[e], true);
    assert!(dead(&t, e));
}

#[test] fn shen_scourge_of_shadows() {
    let mut t = lab(); t.bf(0, "Hunters' Circle"); t.deck(0, "Stupefy"); t.put(0, "Shen, Scourge of Shadows", B0); t.put(0, "Recruit", B0);
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.hand_n(0), 2);
    let mut t = lab(); t.bf(0, "Hunters' Circle"); t.deck(0, "Stupefy"); t.put(0, "Shen, Scourge of Shadows", B0);
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); t.bf(0, "Hunters' Circle"); t.deck(0, "Stupefy"); t.put(0, "Shen, Scourge of Shadows", B0); t.put(0, "Recruit", B0); t.put(0, "Recruit", B0);
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.hand_n(0), 1);
}

#[test] fn helm_of_suppression() {
    let mut t = lab(); t.base(1, "Helm of Suppression"); t.hand(0, "Stupefy"); t.deck(0, "Salvage");
    let u = t.base(0, R); let n = free(&t, 0); cast(&mut t, "Stupefy", &[u]); assert_eq!(n - free(&t, 0), 2);
    let mut t = lab(); let h = t.base(1, "Helm of Suppression"); t.g.om(h).emp = 1; t.hand(0, "Stupefy"); t.deck(0, "Salvage");
    let r = t.g.pl[0].runes.len(); let u = t.base(0, R); cast(&mut t, "Stupefy", &[u]); assert_eq!(r - t.g().pl[0].runes.len(), 1);
}

#[test] fn apprentice_mage() {
    let mut t = lab(); let a = t.deck(0, "Stupefy"); let b = t.deck(0, "Salvage"); let u = t.base(0, "Apprentice Mage");
    let n = free(&t, 0); act(&mut t, "Apprentice Mage: Empower"); run(&mut t, &[], true);
    assert_eq!((t.g().o(u).emp, t.m(u), n - free(&t, 0)), (1, 4, 2));
    let _ = (a, b);
}

#[test] fn cloud_drake() {
    let mut t = lab(); t.deck(0, "Stupefy"); t.hand(0, "Cloud Drake"); cast(&mut t, "Cloud Drake", &[]); assert_eq!(t.hand_n(0), 1);
}

#[test] fn dredge_up() {
    let mut t = lab(); t.deck(0, "Stupefy"); t.deck(0, "Salvage"); t.hand(0, "Dredge Up");
    cast(&mut t, "Dredge Up", &[]); assert_eq!(t.hand_n(0), 1);
    let s = t.g().pl[0].trash.iter().copied().find(|&o| t.g().c(o).name == "Dredge Up").unwrap();
    cast(&mut t, "Dredge Up", &[]); assert_eq!(t.hand_n(0), 2); assert_eq!(zone(&t, s), Zone::Banish);
}

#[test] fn grumpy_rockbear() {
    let mut t = lab(); let u = t.base(0, "Grumpy Rockbear"); let n = free(&t, 0);
    act(&mut t, "Grumpy Rockbear: Empower"); run(&mut t, &[], true);
    assert_eq!((t.g().o(u).emp, kw(t.g(), u, Kw::Deflect), kw(t.g(), u, Kw::Shield), n - free(&t, 0)), (1, 1, 3, 0));
    let mut t = Lab::new(); t.runes(0, "Fury", 8); t.rich(1); let u = t.base(0, "Grumpy Rockbear"); let n = free(&t, 0);
    act(&mut t, "Grumpy Rockbear: Empower"); run(&mut t, &[], true); assert_eq!(n - free(&t, 0), 4);
}

#[test] fn iterative_design() {
    let mut t = lab(); t.hand(0, "Iterative Design"); cast(&mut t, "Iterative Design", &[]);
    let m = find_on(&t, "Mech"); assert_eq!((t.m(m), t.at(m), t.g().o(m).exhausted), (3, Some(BASE0), true));
    let s = t.g().pl[0].trash.iter().copied().find(|&o| t.g().c(o).name == "Iterative Design").unwrap();
    cast(&mut t, "Iterative Design", &[]); assert_eq!(count(&t, 0, "Mech"), 2); assert_eq!(zone(&t, s), Zone::Banish);
}

#[test] fn mesmerize() {
    let mut t = lab(); let u = t.base(0, R); let e = t.base(1, R); t.hand(0, "Mesmerize");
    t.act("Play Mesmerize"); t.act("Return a friendly unit to hand");
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(e))); run(&mut t, &[u], true); assert_eq!(zone(&t, u), Zone::Hand);
    let mut t = lab(); let u = t.base(0, R); let e = t.base(1, R); t.hand(0, "Mesmerize");
    t.act("Play Mesmerize"); t.act("Give an enemy unit -2 Might");
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(u))); run(&mut t, &[e], true);
    assert_eq!(t.m(e), 3); pass_turn(&mut t, &[], false); assert_eq!(t.m(e), 5);
}

#[test] fn otterpus() {
    let mut t = lab(); t.g.pl[0].turns = 2; t.deck(0, "Stupefy"); t.base(0, "Otterpus"); let u = t.base(0, R);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!((t.score(0), t.hand_n(0)), (0, 1));
    let mut t = lab(); t.g.pl[0].turns = 3; t.deck(0, "Stupefy"); t.base(0, "Otterpus"); let u = t.base(0, R);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!((t.score(0), t.hand_n(0)), (1, 0));
}

#[test] fn questionable_tome() {
    let mut t = lab(); t.hand(0, "Questionable Tome"); cast(&mut t, "Questionable Tome", &[]);
    let g = find_on(&t, "Questionable Tome"); assert!(!t.g().o(g).exhausted);
    act(&mut t, "Questionable Tome: Empower"); run(&mut t, &[], true);
    assert_eq!((t.g().o(g).emp, t.g().o(g).exhausted), (1, true));
    let mut t = lab(); let g = t.base(0, "Questionable Tome"); t.g.om(g).emp = 1; t.deck(0, "Stupefy");
    act(&mut t, "Questionable Tome: Draw 1"); run(&mut t, &[], true);
    assert_eq!((t.hand_n(0), t.g().o(g).emp, t.g().o(g).exhausted), (1, 0, true));
}

#[test] fn applied_researchers() {
    let mut t = lab(); let u = t.base(0, "Applied Researchers"); t.hand(0, "Consult the Past");
    let n = free(&t, 0); cast(&mut t, "Consult the Past", &[]); assert_eq!(n - free(&t, 0), 4);
    let mut t = lab(); let u = t.base(0, "Applied Researchers"); t.g.om(u).emp = 1; t.hand(0, "Consult the Past");
    let n = free(&t, 0); cast(&mut t, "Consult the Past", &[]); assert_eq!(n - free(&t, 0), 3);
    let mut t = lab(); let u = t.base(0, "Applied Researchers"); t.g.om(u).emp = 1; t.hand(0, "Stupefy"); t.deck(0, "Salvage");
    let n = free(&t, 0); let v = t.base(0, R); cast(&mut t, "Stupefy", &[v]); assert_eq!(n - free(&t, 0), 1); let _ = u;
}

#[test] fn clairvoyance() {
    let mut t = lab(); for n in ["Stupefy", "Salvage", "Cleave", "Hextech Ray", "Punch First"] { t.deck(0, n); }
    t.hand(0, "Clairvoyance"); cast(&mut t, "Clairvoyance", &[]); assert_eq!(t.hand_n(0), 2);
}

#[test] fn covert_informant() {
    let mut t = lab(); t.deck(0, "Stupefy"); let u = t.base(0, "Covert Informant"); t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 0);
    let mut t = lab(); t.deck(0, "Stupefy"); let u = t.base(0, "Covert Informant"); t.g.om(u).emp = 1; t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 1);
}

#[test] fn shock_blast() {
    let mut t = lab(); let u = t.put(1, R, B0); let b = t.base(1, "Recruit"); t.hand(0, "Shock Blast");
    t.act("Play Shock Blast"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(b))); run(&mut t, &[u], true);
    assert_eq!(t.g().o(u).damage, 4);
    let mut t = lab(); let e = t.base(0, "Serene Ascetic"); t.g.om(e).emp = 1; let u = t.put(1, R, B0); t.hand(0, "Shock Blast");
    let n = free(&t, 0); let r = t.g.pl[0].runes.len(); cast(&mut t, "Shock Blast", &[u]);
    assert_eq!((t.g().o(u).damage, r - t.g().pl[0].runes.len()), (4, 1)); let _ = n;
}

#[test] fn sky_cruiser() {
    let mut t = lab(); let u = t.put(1, R, B0); let b = t.base(1, "Recruit"); t.base(0, "Sky Cruiser"); t.hand(0, "Pack of Wonders");
    act(&mut t, "Sky Cruiser: Discard a gear"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(b))); run(&mut t, &[], true);
    assert_eq!(t.g().o(u).damage, 4);
}

#[test] fn hextech_formula() {
    let mut t = lab(); t.hand(0, "Hextech Formula"); cast(&mut t, "Hextech Formula", &[]);
    assert!(t.g().o(find_on(&t, "Hextech Formula")).exhausted);
    let mut t = lab(); let f = t.base(0, "Hextech Formula"); let g = t.base(0, "Gold");
    act(&mut t, "Hextech Formula: Empower another gear"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(f)));
    run(&mut t, &[g], true); assert_eq!((t.g().o(g).emp, t.g().o(f).exhausted), (1, true));
}

#[test] fn nasus_guardian_of_knowledge() {
    let mut t = lab(); for _ in 0..3 { let o = t.g.new_obj(find("Fury Rune").unwrap(), 0, Zone::RuneDeck); t.g.pl[0].rdeck.push(o); }
    let n = t.base(0, "Nasus, Guardian of Knowledge"); let a = t.put(1, "Pit Rookie", B0); let r = t.g.pl[0].runes.len();
    t.mv(n, B0); run(&mut t, &[a], true); assert!(dead(&t, a));
    assert_eq!(t.g().pl[0].runes.len(), r + 1);
    assert!(t.g().pl[0].runes.iter().any(|&o| t.g().o(o).exhausted));
    let mut t = lab(); for _ in 0..3 { let o = t.g.new_obj(find("Fury Rune").unwrap(), 0, Zone::RuneDeck); t.g.pl[0].rdeck.push(o); }
    t.put(0, "Nasus, Guardian of Knowledge", B0); let h = t.base(0, R); let b = t.put(1, "Pit Rookie", B1); let r = t.g.pl[0].runes.len();
    t.mv(h, B1); run(&mut t, &[b], true); assert!(dead(&t, b)); assert_eq!(t.g().pl[0].runes.len(), r);
}

#[test] fn plaza_guardian() {
    let mut t = lab(); t.hand(0, "Plaza Guardian"); let n = free(&t, 0); cast(&mut t, "Plaza Guardian", &[]); assert_eq!(n - free(&t, 0), 10);
    let mut t = lab(); t.base(0, "Gold"); t.base(0, "Gold"); t.hand(0, "Plaza Guardian"); let n = free(&t, 0);
    cast(&mut t, "Plaza Guardian", &[]); assert_eq!(n - free(&t, 0), 8);
    assert_eq!(kw(t.g(), find_on(&t, "Plaza Guardian"), Kw::Deflect), 1);
}

#[test] fn bottled_constellation() {
    let mut t = lab(); t.base(0, "Bottled Constellation"); let a = t.base(0, "Gold"); let b = t.base(0, "Gold"); let c = t.base(0, "Recruit");
    pass_turn(&mut t, &[a, b, c], true); pass_turn(&mut t, &[a, b, c], true);
    assert!(dead(&t, a) && dead(&t, b) && dead(&t, c)); assert_eq!(t.score(0), 1);
    let mut t = lab(); t.base(0, "Bottled Constellation"); let a = t.base(0, "Gold"); let b = t.base(0, "Gold"); let c = t.base(0, "Recruit");
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false);
    assert!(!dead(&t, a) && !dead(&t, b) && !dead(&t, c)); assert_eq!(t.score(0), 0);
}

#[test] fn jayce_brilliant_inventor() {
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).exhausted = true; t.hand(0, "Jayce, Brilliant Inventor");
    t.act("Play Jayce, Brilliant Inventor"); run(&mut t, &[u], true); assert!(!t.g().o(u).exhausted);
    let j = find_on(&t, "Jayce, Brilliant Inventor"); assert!(t.g().o(j).exhausted);
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).exhausted = true; t.base(0, "Jayce, Brilliant Inventor"); t.hand(0, "Pack of Wonders");
    t.act("Play Pack of Wonders"); run(&mut t, &[u], true); assert!(!t.g().o(u).exhausted);
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).exhausted = true; t.hand(0, "Jayce, Brilliant Inventor");
    t.act("Play Jayce, Brilliant Inventor"); run(&mut t, &[], false); assert!(t.g().o(u).exhausted);
}

#[test] fn brutal_hunter() {
    let mut t = lab(); let u = t.base(0, "Brutal Hunter"); assert_eq!((t.m(u), kw(t.g(), u, Kw::Ganking)), (4, 0));
    let n = free(&t, 0); act(&mut t, "Brutal Hunter: Empower"); run(&mut t, &[], true);
    assert_eq!((t.g().o(u).emp, t.m(u), kw(t.g(), u, Kw::Ganking), n - free(&t, 0)), (1, 6, 1, 3));
}

#[test] fn fretful_feline() {
    let mut t = lab(); t.hand(0, "Fretful Feline"); t.hand(0, "Perfect Execution");
    cast(&mut t, "Fretful Feline", &[]); let u = find_on(&t, "Fretful Feline"); assert_eq!(t.m(u), 5);
    cast(&mut t, "Perfect Execution", &[u]); assert_eq!(t.m(u), 7); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn guttural_roar() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Guttural Roar"); cast(&mut t, "Guttural Roar", &[u]);
    assert_eq!(t.m(u), 7); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).emp = 1; t.hand(0, "Guttural Roar"); cast(&mut t, "Guttural Roar", &[u]);
    assert_eq!(t.m(u), 9);
}

#[test] fn legion_marauder() {
    let mut t = lab(); let u = t.base(0, "Legion Marauder"); let n = free(&t, 0);
    act(&mut t, "Legion Marauder: Empower for 1 energy"); run(&mut t, &[], true);
    assert_eq!((t.g().o(u).emp, t.m(u), n - free(&t, 0)), (1, 3, 1));
    let mut t = lab(); let u = t.base(0, "Legion Marauder"); let r = t.g.pl[0].runes.len();
    act(&mut t, "Legion Marauder: Empower for 1 Body"); run(&mut t, &[], true);
    assert_eq!((t.g().o(u).emp, t.m(u), r - t.g().pl[0].runes.len()), (1, 3, 1));
}

#[test] fn platewyrm_egg() {
    let mut t = lab(); t.hand(0, "Platewyrm Egg"); cast(&mut t, "Platewyrm Egg", &[]);
    assert!(t.g().o(find_on(&t, "Platewyrm Egg")).exhausted);
    let mut t = lab(); let g = t.base(0, "Platewyrm Egg"); let n = free(&t, 0);
    act(&mut t, "Platewyrm Egg: Empower"); run(&mut t, &[], true);
    assert_eq!((t.g().o(g).emp, t.g().o(g).exhausted, n - free(&t, 0)), (1, true, 1));
}

#[test] fn repair_specialist() {
    let mut t = lab(); let u = t.base(0, "Repair Specialist"); assert_eq!(kw(t.g(), u, Kw::Assault), 0);
    t.base(0, "Gold"); t.base(0, "Gold"); assert_eq!(kw(t.g(), u, Kw::Assault), 2);
    t.base(1, "Gold"); assert_eq!(kw(t.g(), u, Kw::Assault), 2);
}

#[test] fn tools_of_empire() {
    let mut t = lab(); let g = t.base(0, "Tools of Empire"); let u = t.base(0, R);
    act(&mut t, "Tools of Empire: Give a unit"); run(&mut t, &[u], true); assert_eq!(t.m(u), 7);
    let mut t = lab(); let g = t.base(0, "Tools of Empire"); t.g.om(g).emp = 1; let u = t.base(0, R);
    act(&mut t, "Tools of Empire: Give a unit"); run(&mut t, &[u], true); assert_eq!(t.m(u), 9);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}
