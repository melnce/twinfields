//! Vendetta cards, each checked against its printed text.
use riftbound_engine::{db::*, g::*, lab::*};
mod common;
use common::*;
const R: &str = "Battering Ram"; // 5 Might, no abilities

fn t_bf(t: &Lab, b: usize) -> O { t.g().bfs[b].o }
fn has_pick(t: &mut Lab, o: O) -> bool { t.options().iter().any(|x| x.2 == Opt::Pick(o)) }
fn offered(t: &mut Lab, o: O) -> bool { has_pick(t, o) }
fn has_lab(t: &mut Lab, s: &str) -> bool { t.options().iter().any(|x| x.1 == s) }
fn trash_named(t: &Lab, n: &str) -> O { *t.g().pl[0].trash.iter().find(|&&o| t.g().c(o).name == n).expect(n) }
fn go(t: &mut Lab, picks: &[O], yes: bool, want: &str) {
    let mut left = picks.to_vec();
    for _ in 0..200 {
        if !want.is_empty() && t.can(want) { t.act(want); continue }
        match t.kind() { Some(Dk::Main) | None => return, Some(Dk::Priority | Dk::Focus) => { t.act("Pass"); continue } _ => {} }
        let v = t.options();
        if let Some(k) = left.iter().position(|&o| v.iter().any(|x| x.2 == Opt::Pick(o))) { let o = left.remove(k); t.pick(o); continue }
        let prefer: &[&str] = if yes { &["Yes", "Done", "No"] } else { &["No", "Done", "Yes"] };
        let l = prefer.iter().find(|w| v.iter().any(|x| x.1 == **w)).map_or(v[0].1.clone(), |w| w.to_string()); t.act(&l);
    }
    panic!("no end: {:?}", t.options());
}
fn at_pick(t: &mut Lab) {
    for _ in 0..40 {
        if matches!(t.kind(), Some(Dk::Target | Dk::ChooseCard)) { return }
        match t.kind() {
            Some(Dk::Main) | None => return,
            Some(Dk::Priority | Dk::Focus) => { t.act("Pass"); }
            _ => { let v = t.options(); let l = if v.iter().any(|x| x.1 == "Yes") { "Yes".into() } else { v[0].1.clone() }; t.act(&l); }
        }
    }
}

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
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).exhausted = true; t.base(0, "Jayce, Brilliant Inventor"); t.hand(0, "Gold");
    t.act("Play Gold"); run(&mut t, &[], true); assert!(t.g().o(u).exhausted);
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

#[test] fn baccai_witherclaw() {
    let mut t = lab(); let u = t.base(0, "Baccai Witherclaw"); assert_eq!(t.m(u), 4);
    let n = free(&t, 0); act(&mut t, "Baccai Witherclaw: Empower"); run(&mut t, &[], true);
    assert_eq!((t.g().o(u).emp, t.m(u), n - free(&t, 0), t.g().pl[0].runes.len()), (1, 6, 2, 22));
    let mut t = lab(); let u = t.put(1, "Baccai Witherclaw", B0); t.g.om(u).emp = 1; t.hand(0, "Falling Star");
    cast(&mut t, "Falling Star", &[u, u]); assert!(dead(&t, u));
    assert_eq!((t.g().pl[1].runes.len(), free(&t, 1)), (26, 24));
    assert_eq!(t.g().pl[1].runes.iter().filter(|&&r| t.g().o(r).exhausted).count(), 2);
    let mut t = lab(); let u = t.put(1, "Baccai Witherclaw", B0); t.hand(0, "Falling Star");
    cast(&mut t, "Falling Star", &[u, u]); assert!(dead(&t, u));
    assert_eq!((t.g().pl[1].runes.len(), free(&t, 1)), (24, 24));
}

#[test] fn dame_the_despoiler() {
    let mut t = lab(); let d = t.base(0, "Dame the Despoiler"); t.g.om(d).emp = 1; let w = t.put(1, "Magma Wurm", B0); let x = t.put(1, R, B1);
    t.mv(d, B0); at_pick(&mut t); assert!(offered(&mut t, w) && !offered(&mut t, x)); t.pick(w); run(&mut t, &[], true);
    assert_eq!(t.m(d), 9); pass_turn(&mut t, &[], false); assert_eq!(t.m(d), 5);
    let mut t = lab(); let d = t.base(0, "Dame the Despoiler"); let r = t.put(1, "Recruit", B0);
    t.mv(d, B0); run(&mut t, &[], true); assert_eq!(t.m(d), 5); let _ = r;
}

#[test] fn noxian_demolitionist() {
    let mut t = lab(); let u = t.base(0, "Noxian Demolitionist"); let g = t.base(1, "Gold"); let o = t.base(1, "Orb of Regret"); let p = t.base(1, "Pack of Wonders");
    t.mv(u, B0); at_pick(&mut t); assert!(offered(&mut t, g) && offered(&mut t, o) && !offered(&mut t, p)); t.pick(g); run(&mut t, &[], true);
    assert!(dead(&t, g) && !dead(&t, o) && !dead(&t, p) && t.score(0) >= 1);
    let mut t = lab(); let u = t.base(0, "Noxian Demolitionist"); let g = t.base(1, "Gold");
    t.mv(u, B0); run(&mut t, &[], false); assert!(!dead(&t, g));
}

#[test] fn onslaught() {
    let mut t = lab(); let u = t.base(0, R); let s = t.hand(0, "Onslaught");
    cast(&mut t, "Onslaught", &[u]); assert_eq!((t.m(u), zone(&t, s)), (11, Zone::Trash));
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
    let mut t = lab(); let u = t.base(0, R); let s = t.hand(0, "Onslaught");
    cast(&mut t, "Onslaught", &[u]); assert_eq!(zone(&t, s), Zone::Trash);
    let n = free(&t, 0); cast(&mut t, "Onslaught", &[u]); assert_eq!((zone(&t, s), n - free(&t, 0), t.m(u)), (Zone::Banish, 4, 17));
}

#[test] fn ambessa_the_wolf() {
    let mut t = lab(); let a = t.base(0, "Ambessa, The Wolf"); assert_eq!(t.m(a), 4);
    let n = free(&t, 0); act(&mut t, "Ambessa, The Wolf: Empower"); run(&mut t, &[], true);
    assert_eq!((t.g().o(a).emp, t.m(a), n - free(&t, 0), t.g().pl[0].runes.len()), (1, 7, 3, 23));
    let mut t = lab(); let a = t.put(0, "Ambessa, The Wolf", B0); t.g.om(a).emp = 1; t.hand(0, "Hextech Ray");
    assert!(t.g().fl(a, chf::NO_DAMAGE)); cast(&mut t, "Hextech Ray", &[a]); assert_eq!(t.g().o(a).damage, 0);
    let mut t = lab(); let a = t.put(1, "Ambessa, The Wolf", B0); t.g.om(a).emp = 1; t.put(1, "Recruit", B0); let s = t.base(0, R);
    t.mv(s, B0); assert!(t.g().in_combat(a)); assert!(!t.g().fl(a, chf::NO_DAMAGE));
    let mut t = lab(); let a = t.put(0, "Ambessa, The Wolf", B0); t.hand(0, "Hextech Ray");
    assert_eq!(t.m(a), 4); assert!(!t.g().fl(a, chf::NO_DAMAGE)); cast(&mut t, "Hextech Ray", &[a]); assert_eq!(t.g().o(a).damage, 3);
}

#[test] fn hextech_disc() {
    let mut t = lab(); let d = t.base(0, "Hextech Disc");
    assert!(!t.can("Hextech Disc: Play a 3 Might Mech"));
    act(&mut t, "Hextech Disc: Empower"); run(&mut t, &[], true);
    assert_eq!((t.g().o(d).emp, t.g().o(d).exhausted), (1, true));
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true);
    let n = free(&t, 0); act(&mut t, "Hextech Disc: Play a 3 Might Mech"); run(&mut t, &[], true);
    let m = find_on(&t, "Mech");
    assert_eq!((t.m(m), t.at(m), t.g().o(m).exhausted, t.g().o(d).emp, n - free(&t, 0)), (3, Some(BASE0), true, 0, 1));
    assert!(!t.can("Hextech Disc: Play a 3 Might Mech"));
}

#[test] fn jayce_hammer_in_hand() {
    let mut t = lab(); let j = t.base(0, "Jayce, Hammer in Hand");
    assert_eq!((kw(t.g(), j, Kw::Assault), kw(t.g(), j, Kw::Deflect), kw(t.g(), j, Kw::Ganking)), (0, 0, 0));
    let mut t = lab(); t.hand(0, "Jayce, Hammer in Hand"); cast(&mut t, "Jayce, Hammer in Hand", &[]);
    let j = find_on(&t, "Jayce, Hammer in Hand"); assert!(t.g().o(j).exhausted);
    t.act("End turn"); run(&mut t, &[], true); t.act("End turn"); go(&mut t, &[], true, "Assault 2");
    assert_eq!((kw(t.g(), j, Kw::Assault), kw(t.g(), j, Kw::Deflect), kw(t.g(), j, Kw::Ganking)), (2, 0, 0));
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), j, Kw::Assault), 0);
    let mut t = lab(); t.hand(0, "Jayce, Hammer in Hand"); cast(&mut t, "Jayce, Hammer in Hand", &[]);
    let j = find_on(&t, "Jayce, Hammer in Hand"); t.act("End turn"); run(&mut t, &[], true); t.act("End turn"); go(&mut t, &[], true, "Deflect 2");
    assert_eq!((kw(t.g(), j, Kw::Deflect), kw(t.g(), j, Kw::Ganking)), (2, 0));
    let mut t = lab(); t.hand(0, "Jayce, Hammer in Hand"); cast(&mut t, "Jayce, Hammer in Hand", &[]);
    let j = find_on(&t, "Jayce, Hammer in Hand"); t.act("End turn"); run(&mut t, &[], true); t.act("End turn"); go(&mut t, &[], true, "Ganking");
    assert_eq!(kw(t.g(), j, Kw::Ganking), 1);
}

#[test] fn wild_claw() {
    let mut t = lab(); let (a, b, c, d, u) = (t.deck(0, "Stupefy"), t.deck(0, "Stupefy"), t.deck(0, "Stupefy"), t.deck(0, "Stupefy"), t.deck(0, "Horns of the Dragon"));
    t.hand(0, "Wild Claw"); let n = free(&t, 0); t.act("Play Wild Claw"); at_pick(&mut t);
    assert!(offered(&mut t, u) && !offered(&mut t, a) && !offered(&mut t, b) && !offered(&mut t, c) && !offered(&mut t, d));
    t.pick(u); run(&mut t, &[], true);
    assert_eq!((t.at(u), t.g().o(u).emp, n - free(&t, 0)), (Some(BASE0), 1, 8));
    assert_eq!((zone(&t, a), zone(&t, b), zone(&t, c), zone(&t, d)), (Zone::Deck, Zone::Deck, Zone::Deck, Zone::Deck));
    let mut t = lab(); let (a, b, c, d, u) = (t.deck(0, "Stupefy"), t.deck(0, "Stupefy"), t.deck(0, "Stupefy"), t.deck(0, "Stupefy"), t.deck(0, "Horns of the Dragon"));
    t.hand(0, "Wild Claw"); t.act("Play Wild Claw"); at_pick(&mut t); t.act("Done"); run(&mut t, &[], false);
    assert_eq!(t.at(u), None); assert_eq!([a, b, c, d, u].map(|o| zone(&t, o)), [Zone::Deck, Zone::Deck, Zone::Deck, Zone::Deck, Zone::Deck]);
}

#[test] fn cataclysmic_duel() {
    let mut t = lab(); let (a, b) = (t.base(0, R), t.base(0, "Recruit")); let (c, d) = (t.base(1, "Pit Rookie"), t.base(1, "Clockwork Keeper"));
    t.hand(0, "Cataclysmic Duel"); cast(&mut t, "Cataclysmic Duel", &[a, c]);
    assert!(!dead(&t, a) && dead(&t, b) && !dead(&t, c) && dead(&t, d));
    let mut t = lab(); let (a, b) = (t.base(0, R), t.base(0, "Recruit")); let c = t.base(1, "Pit Rookie");
    t.hand(0, "Cataclysmic Duel"); cast(&mut t, "Cataclysmic Duel", &[a]);
    assert!(!dead(&t, a) && dead(&t, b) && !dead(&t, c));
}

#[test] fn corrupted_dragon() {
    let mut t = lab(); let d = t.hand(0, "Corrupted Dragon"); cast(&mut t, "Corrupted Dragon", &[]); assert!(!t.g().o(d).exhausted);
    let mut t = lab(); t.g.pl[0].score = 5; let d = t.hand(0, "Corrupted Dragon"); cast(&mut t, "Corrupted Dragon", &[]); assert!(t.g().o(d).exhausted);
    let mut t = lab(); let d = t.base(0, "Corrupted Dragon"); let r = t.put(1, "Recruit", B0); let h = t.put(1, "Horns of the Dragon", B0);
    t.mv(d, B0); at_pick(&mut t); assert!(offered(&mut t, r) && !offered(&mut t, h));     t.pick(r);
    if t.can("Done") { t.act("Done"); }
    assert_eq!(t.at(r), Some(BASE1));
    let mut t = lab(); let d = t.base(0, "Corrupted Dragon"); let r = t.put(1, "Recruit", B0);
    t.mv(d, B0); assert!(t.can("No")); t.act("No"); assert_ne!(t.at(r), Some(BASE1));
}

#[test] fn kinkou_lifeblade() {
    let mut t = lab(); let u = t.base(0, "Kinkou Lifeblade");
    assert_eq!((t.m(u), kw(t.g(), u, Kw::Ganking)), (4, 0));
    let n = free(&t, 0); act(&mut t, "Kinkou Lifeblade: Empower"); run(&mut t, &[], true);
    assert_eq!((t.g().o(u).emp, t.m(u), kw(t.g(), u, Kw::Ganking), n - free(&t, 0)), (1, 5, 1, 2));
}

#[test] fn mask_mother() {
    let mut t = lab(); let f = t.base(0, R); let e = t.put(1, "Recruit", B0); t.base(0, "Punching Poro"); t.hand(0, "Mask Mother");
    act(&mut t, "Punching Poro: Empower"); at_pick(&mut t);
    assert!(offered(&mut t, f) && !offered(&mut t, e));
    t.pick(f); run(&mut t, &[], true); assert_eq!(t.m(f), 7);
    let mut t = lab(); let f = t.base(0, R); t.base(0, "Punching Poro"); t.hand(0, "Mask Mother");
    act(&mut t, "Punching Poro: Empower"); run(&mut t, &[], false); assert_eq!(t.m(f), 5);
    let mut t = lab(); t.hand(0, "Mask Mother"); t.hand(0, "Ruthless Strike"); let e = t.put(1, "Recruit", B0);
    t.act("Play Ruthless Strike"); go(&mut t, &[e], true, ""); assert_eq!(t.m(e), 1); assert!(!offered(&mut t, e) || t.kind() == Some(Dk::Main));
}

#[test] fn shadow_order_disciple() {
    let mut t = lab(); let s = t.deck(0, "Stupefy"); let u = t.base(0, "Shadow Order Disciple");
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!((t.m(u), zone(&t, s)), (3, Zone::Trash));
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 2);
    let mut t = lab(); let s = t.deck(0, "Stupefy"); let u = t.base(0, "Shadow Order Disciple");
    t.mv(u, B0); run(&mut t, &[], false); assert_eq!((t.m(u), zone(&t, s)), (2, Zone::Deck));
}

#[test] fn shadowblade_lurker() {
    let mut t = lab(); t.hand(0, "Shadowblade Lurker"); let n = free(&t, 0); cast(&mut t, "Shadowblade Lurker", &[]); assert_eq!(n - free(&t, 0), 5);
    let mut t = lab(); t.trash(0, "Shadowblade Lurker"); t.hand(0, "Shadowblade Lurker"); let n = free(&t, 0); cast(&mut t, "Shadowblade Lurker", &[]); assert_eq!(n - free(&t, 0), 3);
    let mut t = lab(); t.trash(0, "Shadowblade Lurker"); t.trash(0, "Shadowblade Lurker"); t.hand(0, "Shadowblade Lurker"); let n = free(&t, 0); cast(&mut t, "Shadowblade Lurker", &[]); assert_eq!(n - free(&t, 0), 1);
}

#[test] fn spiderling() {
    let mut t = lab(); let a = t.put(0, "Spiderling", B0); assert_eq!(t.m(a), 1);
    let b = t.put(0, "Spiderling", B0); assert_eq!((t.m(a), t.m(b)), (2, 2));
    let mut t = lab(); let a = t.put(0, "Spiderling", B0); let b = t.base(0, "Spiderling"); assert_eq!((t.m(a), t.m(b)), (1, 1));
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Spiderling");
    assert!(t.options().iter().any(|x| x.1.starts_with("Hide Spiderling")));
}

#[test] fn stargazer() {
    let mut t = lab(); t.deck(0, "Stupefy"); t.hand(0, "Dredge Up"); let n = free(&t, 0);
    cast(&mut t, "Dredge Up", &[]); assert_eq!(n - free(&t, 0), 2);
    let n = free(&t, 0); cast(&mut t, "Dredge Up", &[]); assert_eq!(n - free(&t, 0), 2);
    let mut t = lab(); t.base(0, "Stargazer"); t.deck(0, "Stupefy"); t.hand(0, "Dredge Up");
    cast(&mut t, "Dredge Up", &[]); let n = free(&t, 0); cast(&mut t, "Dredge Up", &[]); assert_eq!(n - free(&t, 0), 1);
    let mut t = lab(); t.base(0, "Stargazer"); let u = t.base(0, R); t.hand(0, "Onslaught");
    cast(&mut t, "Onslaught", &[u]); let n = free(&t, 0); cast(&mut t, "Onslaught", &[u]); assert_eq!(n - free(&t, 0), 2);
}

#[test] fn gust_monk() {
    let mut t = lab(); let x = t.trash(0, "Stupefy"); let y = t.trash(1, "Salvage"); let u = t.base(0, R); t.hand(0, "Gust Monk");
    let n = free(&t, 0); t.act("Play Gust Monk"); go(&mut t, &[x, u], true, "");
    assert_eq!((zone(&t, x), zone(&t, y), kw(t.g(), u, Kw::Assault), n - free(&t, 0)), (Zone::Banish, Zone::Trash, 2, 3));
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), u, Kw::Assault), 0);
    let mut t = lab(); let x = t.trash(0, "Stupefy"); let u = t.base(0, R); t.hand(0, "Gust Monk");
    let n = free(&t, 0); t.act("Play Gust Monk"); run(&mut t, &[], false);
    assert_eq!((zone(&t, x), kw(t.g(), u, Kw::Assault), n - free(&t, 0)), (Zone::Trash, 0, 2));
}

#[test] fn ravenbloom_prefect() {
    let mut t = lab(); t.base(0, "Ravenbloom Prefect"); t.hand(1, "Pack of Wonders");
    pass_turn(&mut t, &[], true); cast(&mut t, "Pack of Wonders", &[]);
    assert_eq!((count(&t, 0, "Ravenbloom Prefect"), count(&t, 1, "Pack of Wonders")), (0, 0));
    let p = t.g().pl[0].banish.iter().chain(t.g().pl[1].banish.iter()).count(); assert!(p >= 2);
    let mut t = lab(); t.base(0, "Ravenbloom Prefect"); t.hand(1, "Pack of Wonders");
    pass_turn(&mut t, &[], true); t.act("Play Pack of Wonders"); run(&mut t, &[], false);
    assert_eq!((count(&t, 0, "Ravenbloom Prefect"), count(&t, 1, "Pack of Wonders")), (1, 1));
}

#[test] fn twilight_step() {
    let mut t = lab(); let a = t.base(0, "Clockwork Keeper"); let c = t.base(0, "Pit Rookie"); let b = t.base(0, "Kinkou Lifeblade"); t.hand(0, "Twilight Step");
    t.act("Play Twilight Step"); at_pick(&mut t); assert!(offered(&mut t, a) && offered(&mut t, c) && !offered(&mut t, b)); t.pick(a); t.opt(Opt::At(B0)); run(&mut t, &[], true);
    assert_eq!(t.at(a), Some(B0));
    let mut t = lab(); let u = t.base(0, "Clockwork Keeper"); let s = t.hand(0, "Twilight Step");
    cast(&mut t, "Twilight Step", &[u]); assert_eq!(zone(&t, s), Zone::Trash);
    let n = free(&t, 0); let r = t.g().pl[0].runes.len(); cast(&mut t, "Twilight Step", &[u]);
    assert_eq!((zone(&t, s), n - free(&t, 0), r - t.g().pl[0].runes.len()), (Zone::Banish, 4, 1));
}

#[test] fn wind_and_ghosts() {
    let mut t = lab(); let a = t.put(1, "Pit Rookie", B0); t.hand(0, "Wind and Ghosts"); cast(&mut t, "Wind and Ghosts", &[a]); assert_eq!(zone(&t, a), Zone::Banish);
    let mut t = lab(); let a = t.put(1, R, B0); t.hand(0, "Wind and Ghosts"); cast(&mut t, "Wind and Ghosts", &[a]); assert_eq!(zone(&t, a), Zone::Hand);
    let mut t = lab(); let a = t.put(1, "Pit Rookie", B0); let b = t.put(1, "Clockwork Keeper", B1); let c = t.base(1, "Pit Rookie"); t.hand(0, "Wind and Ghosts");
    t.act("Play Wind and Ghosts"); at_pick(&mut t); assert!(offered(&mut t, a) && offered(&mut t, b) && !offered(&mut t, c));
}

#[test] fn decree_of_discord() {
    let mut t = lab(); let (a, b, c) = (t.base(1, "Daring Poro"), t.base(1, "Kayle, Justified"), t.base(1, "Disciple of Shen")); let r = t.base(1, R);
    t.hand(0, "Decree of Discord"); t.act("Play Decree of Discord"); at_pick(&mut t);
    assert!(offered(&mut t, a) && offered(&mut t, b) && offered(&mut t, c) && !offered(&mut t, r));
    t.pick(a); t.pick(b); run(&mut t, &[], true);
    assert_eq!((zone(&t, a), zone(&t, b), zone(&t, c), t.at(r)), (Zone::Hand, Zone::Hand, Zone::Board, Some(BASE1)));
    let mut t = lab(); let a = t.base(1, "Daring Poro"); t.hand(0, "Decree of Discord");
    t.act("Play Decree of Discord"); at_pick(&mut t); t.act("Done"); run(&mut t, &[], true); assert_eq!(t.at(a), Some(BASE1));
}

#[test] fn forgotten_relic() {
    let mut t = lab(); t.deck(0, "Stupefy"); t.deck(0, "Pit Rookie"); let u = t.base(0, R); t.hand(0, "Forgotten Relic");
    cast(&mut t, "Forgotten Relic", &[u]); assert_eq!(t.m(u), 7); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
    let mut t = lab(); t.deck(0, "Pit Rookie"); t.deck(0, "Stupefy"); let u = t.base(0, R); t.hand(0, "Forgotten Relic");
    cast(&mut t, "Forgotten Relic", &[]); assert_eq!(t.m(u), 5);
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[u], true); assert_eq!(t.m(u), 7);
}

#[test] fn mel_defiant_soul() {
    let mut t = lab(); let m = t.base(0, "Mel, Defiant Soul"); t.hand(0, "Stupefy");
    let a = t.put(1, "Recruit", B0); let d = t.put(1, "Clockwork Keeper", B0); let b = t.put(1, R, B1); let c = t.base(1, "Pit Rookie");
    act(&mut t, "Mel, Defiant Soul: Empower"); at_pick(&mut t);
    if t.options().iter().any(|x| x.1 == "Stupefy") { t.act("Stupefy"); at_pick(&mut t); }
    assert!(offered(&mut t, a) && offered(&mut t, d) && !offered(&mut t, b) && !offered(&mut t, c)); t.pick(a); run(&mut t, &[], true);
    assert_eq!((t.g().o(m).emp, zone(&t, a), t.at(b), t.at(c)), (1, Zone::Gone, Some(B1), Some(BASE1)));
}

#[test] fn minah_swiftfoot() {
    let mut t = lab(); t.hand(0, "Stupefy"); t.hand(1, "Stupefy"); t.deck(0, "Salvage"); t.deck(1, "Salvage");
    let m = t.base(0, "Minah Swiftfoot"); t.mv(m, B0); go(&mut t, &[], true, "Each player draws 1");
    assert_eq!((t.hand_n(0), t.hand_n(1)), (2, 2));
    let mut t = lab(); t.hand(0, "Stupefy"); t.hand(1, "Stupefy");
    let m = t.base(0, "Minah Swiftfoot"); t.mv(m, B0); go(&mut t, &[], true, "Each player discards 1");
    assert_eq!((t.hand_n(0), t.hand_n(1)), (0, 0));
    let mut t = lab(); t.hand(0, "Stupefy"); t.hand(1, "Stupefy");
    let m = t.put(0, "Minah Swiftfoot", B0); t.mv(m, BASE0); run(&mut t, &[], true);
    assert_eq!((t.hand_n(0), t.hand_n(1), t.at(m)), (1, 1, Some(BASE0)));
}

#[test] fn zed_without_a_sound() {
    let mut t = lab(); let z = t.base(0, "Zed, Without a Sound"); t.mv(z, B0); run(&mut t, &[], true);
    let c = find_on(&t, "Shadow Clone");
    assert_eq!((t.m(c), t.at(c), t.at(z), t.g().o(c).exhausted), (0, Some(BASE0), Some(B0), true));
    let n = free(&t, 0); act(&mut t, "Zed, Without a Sound: Swap places with a Shadow Clone"); run(&mut t, &[c], true);
    assert_eq!((t.at(z), t.at(c), n - free(&t, 0), t.g().pl[0].runes.len()), (Some(BASE0), Some(B0), 1, 23));
    let mut t = lab(); let z = t.put(0, "Zed, Without a Sound", B0); t.put(0, "Shadow Clone", B0);
    assert!(!t.can("Zed, Without a Sound: Swap places with a Shadow Clone")); let _ = z;
}

#[test] fn disciple_of_shen() {
    let mut t = lab(); let d = t.put(0, "Disciple of Shen", B0); assert_eq!(kw(t.g(), d, Kw::Shield), 0);
    t.put(0, R, B0); assert_eq!(kw(t.g(), d, Kw::Shield), 3);
    t.put(0, "Recruit", B0); assert_eq!(kw(t.g(), d, Kw::Shield), 0);
    let mut t = lab(); let d = t.base(0, "Disciple of Shen"); t.base(0, R); assert_eq!(kw(t.g(), d, Kw::Shield), 0);
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Disciple of Shen");
    assert!(t.options().iter().any(|x| x.1.starts_with("Hide Disciple of Shen")));
}

#[test] fn keeper_of_law() {
    let mut t = lab(); t.hand(0, "Keeper of Law"); let n = free(&t, 0); let r = t.g.pl[0].runes.len();
    cast(&mut t, "Keeper of Law", &[]); assert_eq!((n - free(&t, 0), t.g().pl[0].runes.len()), (5, r - 1));
    let mut t = lab(); t.put(0, "Recruit", B0); t.put(0, R, B0); t.hand(0, "Keeper of Law"); let n = free(&t, 0); let r = t.g.pl[0].runes.len();
    cast(&mut t, "Keeper of Law", &[]); assert_eq!((n - free(&t, 0), t.g().pl[0].runes.len()), (3, r));
    let mut t = lab(); t.put(0, "Recruit", B1); t.put(0, R, B1); t.hand(0, "Keeper of Law"); let n = free(&t, 0); let r = t.g.pl[0].runes.len();
    cast(&mut t, "Keeper of Law", &[]); assert_eq!((n - free(&t, 0), t.g().pl[0].runes.len()), (3, r));
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Keeper of Law"); let n = free(&t, 0);
    cast(&mut t, "Keeper of Law", &[]); assert_eq!(n - free(&t, 0), 5);
    let mut t = lab(); t.put(0, "Recruit", B0); t.put(0, R, B0); t.put(0, "Pit Rookie", B0); t.hand(0, "Keeper of Law"); let n = free(&t, 0);
    cast(&mut t, "Keeper of Law", &[]); assert_eq!(n - free(&t, 0), 5);
    let mut t = lab(); t.put(1, "Recruit", B0); t.put(1, R, B0); t.hand(0, "Keeper of Law"); let n = free(&t, 0);
    cast(&mut t, "Keeper of Law", &[]); assert_eq!(n - free(&t, 0), 5);
}

#[test] fn masa_crashing_thunder() {
    let mut t = lab(); let e = t.put(1, "Recruit", B0); let b = t.base(1, "Recruit"); t.hand(0, "Masa, Crashing Thunder");
    let n = free(&t, 0); t.act("Play Masa, Crashing Thunder"); run(&mut t, &[], true);
    assert!(t.g().o(e).stunned && !t.g().o(b).stunned); assert_eq!((n - free(&t, 0), t.g().pl[0].runes.len()), (4, 23));
    let mut t = lab(); let e = t.put(1, "Recruit", B0); t.hand(0, "Masa, Crashing Thunder");
    let n = free(&t, 0); t.act("Play Masa, Crashing Thunder"); run(&mut t, &[], false);
    assert!(!t.g().o(e).stunned); assert_eq!(n - free(&t, 0), 4);
}

#[test] fn reluctant_leader() {
    let mut t = lab(); let l = t.base(0, "Reluctant Leader"); let d = t.base(0, R); t.hand(0, "Pit Rookie");
    cast(&mut t, "Pit Rookie", &[d]); assert_eq!(t.m(l), 5); pass_turn(&mut t, &[], false); assert_eq!(t.m(l), 3);
    let mut t = lab(); let l = t.base(0, "Reluctant Leader"); t.deck(0, "Stupefy"); t.hand(0, "Dredge Up");
    cast(&mut t, "Dredge Up", &[]); assert_eq!(t.m(l), 3);
    let mut t = lab(); t.hand(0, "Reluctant Leader"); cast(&mut t, "Reluctant Leader", &[]);
    let l = find_on(&t, "Reluctant Leader"); assert_eq!(t.m(l), 3);
}

#[test] fn solari_sunhawk() {
    let mut t = lab(); let u = t.base(0, "Solari Sunhawk");
    assert_eq!((t.m(u), kw(t.g(), u, Kw::Deflect)), (3, 0));
    let n = free(&t, 0); act(&mut t, "Solari Sunhawk: Empower"); run(&mut t, &[], true);
    assert_eq!((t.g().o(u).emp, t.m(u), kw(t.g(), u, Kw::Deflect), n - free(&t, 0)), (1, 4, 2, 2));
}

#[test] fn escaped_grayback() {
    let mut t = lab(); let u = t.base(0, "Escaped Grayback"); let r = t.base(0, "Recruit"); let e = t.base(1, "Recruit"); assert_eq!(t.m(u), 3);
    t.act("Escaped Grayback: Empower"); assert!(!has_pick(&mut t, e)); run(&mut t, &[r], true);
    assert!(dead(&t, r) && !dead(&t, u)); assert_eq!((t.m(u), t.g().o(u).emp), (5, 1));
}

#[test] fn hungry_wolf() {
    let mut t = lab(); let w = t.base(0, "Hungry Wolf"); t.g.om(w).exhausted = true; assert!(!has_lab(&mut t, "Hungry Wolf: Ready this and +1 Might"));
    let mut t = lab(); let w = t.base(0, "Hungry Wolf"); t.g.om(w).exhausted = true; let e = t.base(1, "Recruit"); t.hand(0, "Cleave");
    let n = t.g.pl[0].runes.len(); cast(&mut t, "Cleave", &[e]);
    t.act("Hungry Wolf: Ready this and +1 Might"); run(&mut t, &[], true);
    assert!(!t.g().o(w).exhausted && t.m(w) == 5); assert_eq!(t.g().pl[0].runes.len(), n - 1);
    assert!(!has_lab(&mut t, "Hungry Wolf: Ready this and +1 Might"));
}

#[test] fn lacerate() {
    let mut t = lab(); let u = t.base(1, "Serene Ascetic"); t.hand(0, "Lacerate"); cast(&mut t, "Lacerate", &[u]); assert!(dead(&t, u));
    let mut t = lab(); let u = t.base(1, R); t.hand(0, "Lacerate"); cast(&mut t, "Lacerate", &[u]); assert!(!dead(&t, u));
    let mut t = lab(); let u = t.base(1, "Serene Ascetic"); t.g.om(u).emp = 1; t.hand(0, "Lacerate"); cast(&mut t, "Lacerate", &[u]); assert!(dead(&t, u));
    let mut t = lab(); let u = t.base(1, R); t.g.om(u).emp = 1; t.hand(0, "Lacerate"); cast(&mut t, "Lacerate", &[u]);
    assert!(!dead(&t, u) && t.g().o(u).emp == 0);
    let mut t = lab(); let u = t.base(1, "Serene Ascetic"); let v = t.base(1, "Serene Ascetic"); t.hand(0, "Lacerate");
    cast(&mut t, "Lacerate", &[u]); let c = trash_named(&t, "Lacerate");
    let n = free(&t, 0); let r = t.g().pl[0].runes.len();
    t.act("Play Lacerate"); run(&mut t, &[v], true);
    assert!(dead(&t, v) && zone(&t, c) == Zone::Banish); assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (4, 2));
}

#[test] fn noxian_emissary() {
    let mut t = lab(); let u = t.put(0, "Noxian Emissary", B0); t.g.om(u).emp = 1; t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[u]);
    assert_eq!(count(&t, 0, "Recruit"), 2);
    for o in t.g().board.iter().copied().filter(|&o| t.g().c(o).name == "Recruit") {
        assert_eq!((t.at(o), t.m(o), t.g().o(o).exhausted), (Some(BASE0), 1, true));
    }
    let mut t = lab(); let u = t.put(0, "Noxian Emissary", B0); t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[u]);
    assert_eq!(count(&t, 0, "Recruit"), 0);
}

#[test] fn sacred_protector() {
    let mut t = lab(); let p = t.base(0, "Sacred Protector"); let d = t.put(1, "Pit Rookie", B0);
    t.mv(p, B0); run(&mut t, &[], false); assert!(!dead(&t, d));
    let mut t = lab(); let d = t.put(1, "Pit Rookie", B0); let r = t.base(0, "Recruit"); let p = t.base(0, "Sacred Protector");
    t.mv(p, B0); if has_pick(&mut t, r) { t.pick(r); } run(&mut t, &[], false); assert!(dead(&t, d));
    let mut t = lab(); let p = t.base(0, "Sacred Protector"); let d = t.put(1, "Pit Rookie", B0); t.put(0, "Recruit", B1);
    t.mv(p, B0); run(&mut t, &[], false); assert!(!dead(&t, d));
}

#[test] fn aurok_general() {
    let mut t = lab(); let g = t.base(0, "Aurok General"); let a = t.base(0, "Serene Ascetic"); let r = t.base(0, "Recruit"); let e = t.base(1, "Serene Ascetic");
    t.g.om(g).emp = 1; t.g.om(a).emp = 1; t.g.om(e).emp = 1;
    assert_eq!((t.m(g), t.m(a), t.m(r), t.m(e)), (7, 5, 1, 3));
    let mut t = lab(); let g = t.base(0, "Aurok General"); let a = t.base(0, "Serene Ascetic"); t.g.om(a).emp = 1;
    assert_eq!((t.m(g), t.m(a)), (5, 3));
}

#[test] fn fallen_feline() {
    let mut t = lab(); t.legend(1, "Sett, The Boss"); t.put(0, R, B0); t.trash(1, "Punch First"); t.hand(1, "Punch First"); t.hand(0, "Fallen Feline");
    t.act("Play Fallen Feline");
    for _ in 0..12 {
        let v = t.options();
        if v.iter().any(|x| x.2 == Opt::Text("Punch First")) { t.opt(Opt::Text("Punch First")); break }
        if v.iter().any(|x| x.2 == Opt::At(B0)) { t.opt(Opt::At(B0)); continue }
        if matches!(t.kind(), Some(Dk::Main) | None) { break }
        let w = v.iter().find(|x| x.1 == "Yes").or(v.first()).unwrap().2; t.opt(w);
    }
    run(&mut t, &[], true);
    assert_eq!(t.at(find_on(&t, "Fallen Feline")), Some(B0));
    pass_turn(&mut t, &[], false); assert!(!t.can("Play Punch First"));
    let mut t = lab(); t.legend(1, "Sett, The Boss"); t.hand(1, "Punch First"); t.hand(0, "Fallen Feline");
    t.act("Play Fallen Feline");
    for _ in 0..12 {
        let v = t.options();
        if v.iter().any(|x| x.2 == Opt::Text("Punch First")) { t.opt(Opt::Text("Punch First")); break }
        if v.iter().any(|x| x.2 == Opt::At(BASE0)) { t.opt(Opt::At(BASE0)); continue }
        if matches!(t.kind(), Some(Dk::Main) | None) { break }
        let w = v.iter().find(|x| x.1 == "Base").map(|x| x.2).unwrap_or(v[0].2); t.opt(w);
    }
    run(&mut t, &[], true);
    assert_eq!(t.at(find_on(&t, "Fallen Feline")), Some(BASE0));
    pass_turn(&mut t, &[], false); assert!(t.can("Play Punch First"));
}

#[test] fn glowstone() {
    let mut t = lab(); let g = t.base(0, "Glowstone"); let a = t.base(0, R); let b = t.base(0, "Recruit"); let e = t.base(1, R);
    pass_turn(&mut t, &[], false);
    assert!(dead(&t, g) && dead(&t, a) && dead(&t, b) && !dead(&t, e));
    let mut t = lab(); let g = t.base(0, "Glowstone"); t.g.om(g).emp = 1;
    t.act("Glowstone: Give this to a player"); t.opt(Opt::Player(1)); run(&mut t, &[], true);
    assert_eq!((t.g().ctrl(g), t.at(g), t.g().o(g).emp), (1, Some(BASE1), 0));
}

#[test] fn ambessa_respected_and_feared() {
    let mut t = lab(); let a = t.base(0, "Ambessa, Respected and Feared"); t.g.om(a).emp = 1;
    assert_eq!((t.m(a), kw(&t.g, a, Kw::Assault)), (5, 2));
    let d = t.put(1, "Recruit", B0); let big = t.put(1, "The Empyrean", B0);
    t.mv(a, B0); if t.can("Done") { t.act("Done"); } run(&mut t, &[d], false); assert!(dead(&t, d) && !dead(&t, big));
    let mut t = lab(); let a = t.base(0, "Ambessa, Respected and Feared"); let d = t.put(1, "Recruit", B0); let big = t.put(1, "The Empyrean", B0);
    t.mv(a, B0); run(&mut t, &[], false); assert!(!dead(&t, big)); let _ = d;
}

#[test] fn shen_leader_of_the_kinkou_order() {
    let mut t = lab(); let s = t.put(0, "Shen, Leader of the Kinkou Order", B0); assert_eq!(kw(&t.g, s, Kw::Shield), 1);
    t.put(0, "Recruit", B0); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert_eq!(t.score(0), 2);
    let mut t = lab(); t.put(0, "Shen, Leader of the Kinkou Order", B0);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert_eq!(t.score(0), 1);
}

#[test] fn akali_rogue_assassin() {
    let mut t = lab(); let l = t.legend(0, "Akali, Rogue Assassin"); let u = t.base(0, R); t.put(1, "Pit Rookie", B0);
    t.mv(u, B0); if t.can("Done") { t.act("Done"); } when(&mut t, "Akali, Rogue Assassin: Move a friendly unit in the showdown to base"); run(&mut t, &[u], true);
    assert_eq!(t.at(u), Some(BASE0)); assert!(t.g().o(u).exhausted); assert!(t.g().o(l).exhausted);
    let mut t = lab(); let l = t.legend(0, "Akali, Rogue Assassin"); t.g.om(l).emp = 1; let u = t.base(0, R); t.put(1, "Pit Rookie", B0);
    t.mv(u, B0); if t.can("Done") { t.act("Done"); } when(&mut t, "Akali, Rogue Assassin: Move a friendly unit in the showdown to base"); run(&mut t, &[u], true);
    assert_eq!(t.at(u), Some(BASE0)); assert!(!t.g().o(u).exhausted);
    let mut t = lab(); t.legend(0, "Akali, Rogue Assassin"); let home = t.base(0, "Recruit"); t.put(1, "Pit Rookie", B0); let u = t.base(0, R);
    t.mv(u, B0); if t.can("Done") { t.act("Done"); } when(&mut t, "Akali, Rogue Assassin: Move a friendly unit in the showdown to base");
    assert!(!has_pick(&mut t, home)); run(&mut t, &[u], true);
    let mut t = lab(); t.legend(0, "Akali, Rogue Assassin"); t.base(0, R);
    assert!(!has_lab(&mut t, "Akali, Rogue Assassin: Move a friendly unit in the showdown to base"));
}

#[test] fn shuriken_flip() {
    let mut t = lab(); let e = t.put(1, "Pit Rookie", B0); let home = t.base(1, R); let f = t.base(0, R); t.hand(0, "Shuriken Flip");
    t.act("Play Shuriken Flip"); assert!(!has_pick(&mut t, home));
    run(&mut t, &[e, f], true); assert!(dead(&t, e));
    let mut t = lab(); let f = t.base(0, R); t.hand(0, "Shuriken Flip");
    t.act("Play Shuriken Flip"); if t.can("Done") { t.act("Done"); } run(&mut t, &[f], true);
    assert_ne!(t.at(f), Some(BASE0));
    let mut t = lab(); let e = t.put(1, "Pit Rookie", B0); let e2 = t.put(1, "Pit Rookie", B1); let f = t.base(0, R); let f2 = t.base(0, "Recruit");
    t.hand(0, "Shuriken Flip");
    t.act("Play Shuriken Flip"); run(&mut t, &[e, f], true);
    let s = trash_named(&t, "Shuriken Flip"); let n = free(&t, 0); let r = t.g().pl[0].runes.len();
    t.act("Play Shuriken Flip"); run(&mut t, &[e2, f2], true);
    assert_eq!(zone(&t, s), Zone::Banish); assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (3, 1));
}

#[test] fn renekton_butcher_of_the_sands() {
    let mut t = Lab::new(); t.legend(0, "Renekton, Butcher of the Sands"); t.runes(0, "Fury", 2);
    for r in t.g.pl[0].runes.clone() { t.g.om(r).exhausted = true }
    t.hand(0, "Clockwork Keeper"); t.hand(0, "Stupefy");
    assert!(!t.can("Play Clockwork Keeper") && !t.can("Play Stupefy"));
    t.act("Renekton, Butcher of the Sands: Add resources"); run(&mut t, &[], true);
    assert!(t.can("Play Clockwork Keeper") && !t.can("Play Stupefy"));
    t.act("Play Clockwork Keeper"); run(&mut t, &[], false); assert_eq!(count(&t, 0, "Clockwork Keeper"), 1);
}

#[test] fn dominus() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Dominus"); t.hand(0, "Meditation");
    cast(&mut t, "Dominus", &[u]); assert_eq!(t.m(u), 10);
    cast(&mut t, "Meditation", &[u]); assert!(t.g().o(u).exhausted);
    t.act("Dominus: Ready this"); run(&mut t, &[], true); assert!(!t.g().o(u).exhausted);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5); assert!(!has_lab(&mut t, "Dominus: Ready this"));
}

#[test] fn zed_master_of_shadows() {
    let mut t = lab(); let l = t.legend(0, "Zed, Master of Shadows"); let u = t.put(0, "Pit Rookie", B0);
    t.hand(0, "Smite"); let d = t.hand(0, "Stupefy"); t.deck(0, "Cleave");
    cast(&mut t, "Smite", &[u]); assert_eq!((zone(&t, u), t.g().o(l).emp), (Zone::Banish, 1));
    t.act("Zed, Master of Shadows: Discard 1, then draw 1"); run(&mut t, &[d], true);
    assert_eq!((t.g().o(l).emp, t.g().o(l).exhausted, zone(&t, d), t.hand_n(0)), (0, true, Zone::Trash, 1));
}

#[test] fn death_mark() {
    let mut t = lab(); let a = t.deck(0, "Stupefy"); let b = t.deck(0, "Cleave"); let c = t.deck(0, "Salvage");
    t.hand(0, "Death Mark"); cast(&mut t, "Death Mark", &[]);
    assert_eq!([a, b, c].map(|o| zone(&t, o)), [Zone::Trash, Zone::Trash, Zone::Trash]);
    let k = find_on(&t, "Shadow Clone"); assert_eq!((t.m(k), t.at(k), t.g().o(k).exhausted), (0, Some(BASE0), true));
    let s = trash_named(&t, "Death Mark");
    t.act("Play Death Mark"); run(&mut t, &[], true);
    assert_eq!((count(&t, 0, "Shadow Clone"), zone(&t, s)), (2, Zone::Banish));
}

#[test] fn siphoning_strike() {
    let mut t = lab(); let u = t.put(1, R, B0); let home = t.base(1, "Recruit"); t.hand(0, "Siphoning Strike");
    t.act("Play Siphoning Strike"); assert!(!has_pick(&mut t, home)); run(&mut t, &[u], true);
    assert!(dead(&t, u)); assert_eq!(t.g().pl[0].runes.len(), 25); assert!(t.g().o(*t.g().pl[0].runes.last().unwrap()).exhausted);
    let mut t = Lab::new(); t.runes(0, "Fury", 6); t.rich(1); let u = t.put(1, R, B0); t.hand(0, "Siphoning Strike");
    cast(&mut t, "Siphoning Strike", &[u]); assert!(!dead(&t, u) && t.g().o(u).damage == 4); assert_eq!(t.g().pl[0].runes.len(), 6);
}

#[test] fn shen_eye_of_twilight() {
    let mut t = lab(); let l = t.legend(0, "Shen, Eye of Twilight"); let u = t.base(0, R); let e = t.base(1, R);
    t.act("Shen, Eye of Twilight: Give a friendly unit Tank"); assert!(!has_pick(&mut t, e)); run(&mut t, &[u], true);
    assert_eq!((kw(t.g(), u, Kw::Tank), t.g().o(l).exhausted), (1, true));
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), u, Kw::Tank), 0);
}

#[test] fn shadow_dash() {
    let mut t = lab(); let f = t.put(0, R, B0); let e = t.base(1, "The Empyrean"); t.hand(0, "Shadow Dash"); let b0 = t.g.bfs[0].o; let b1 = t.g.bfs[1].o;
    t.act("Play Shadow Dash"); if has_pick(&mut t, e) { t.pick(e); } if has_pick(&mut t, b1) { panic!("empty battlefield offered"); } if has_pick(&mut t, b0) { t.pick(b0); } run(&mut t, &[], true);
    assert_eq!((t.at(e), t.m(f)), (Some(B0), 5));
    let mut t = lab(); let a = t.put(0, R, B0); let b = t.put(0, "Recruit", B0); let e = t.base(1, "Pit Rookie"); t.hand(0, "Shadow Dash"); let b0 = t.g.bfs[0].o;
    t.act("Play Shadow Dash"); if has_pick(&mut t, e) { t.pick(e); } if has_pick(&mut t, b0) { t.pick(b0); } run(&mut t, &[], true);
    assert_eq!((t.m(a), t.m(b)), (6, 2)); pass_turn(&mut t, &[], false); assert_eq!((t.m(a), t.m(b)), (5, 1));
    let mut t = lab(); let e = t.base(1, "Recruit"); let e2 = t.base(1, "Pit Rookie"); t.put(0, R, B0); t.put(0, "Recruit", B0); t.hand(0, "Shadow Dash"); let b0 = t.g.bfs[0].o;
    t.act("Play Shadow Dash"); if has_pick(&mut t, e) { t.pick(e); } if has_pick(&mut t, b0) { t.pick(b0); } run(&mut t, &[], true);
    let s = trash_named(&t, "Shadow Dash"); let n = free(&t, 0); let r = t.g().pl[0].runes.len();
    t.act("Play Shadow Dash"); if has_pick(&mut t, e2) { t.pick(e2); } if has_pick(&mut t, b0) { t.pick(b0); } run(&mut t, &[], true);
    assert_eq!(zone(&t, s), Zone::Banish); assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (5, 2));
}

#[test] fn jayce_defender_of_tomorrow() {
    let mut t = lab(); let l = t.legend(0, "Jayce, Defender of Tomorrow"); let a = t.base(0, "Gold"); let b = t.base(0, "Pack of Wonders");
    t.g.om(a).exhausted = true; t.g.om(b).exhausted = true;
    assert!(has_lab(&mut t, "Jayce, Defender of Tomorrow: Ready a gear"));
    assert!(!has_lab(&mut t, "Jayce, Defender of Tomorrow: Ready 2 gear"));
    t.act("Jayce, Defender of Tomorrow: Ready a gear"); run(&mut t, &[a], true);
    assert!(!t.g().o(a).exhausted && t.g().o(l).exhausted);
    let mut t = lab(); let l = t.legend(0, "Jayce, Defender of Tomorrow"); t.g.om(l).emp = 1;
    let a = t.base(0, "Gold"); let b = t.base(0, "Pack of Wonders"); t.g.om(a).exhausted = true; t.g.om(b).exhausted = true;
    assert!(has_lab(&mut t, "Jayce, Defender of Tomorrow: Ready 2 gear"));
    t.act("Jayce, Defender of Tomorrow: Ready 2 gear"); run(&mut t, &[a, b], true);
    assert!(!t.g().o(a).exhausted && !t.g().o(b).exhausted && t.g().o(l).exhausted);
}

#[test] fn acceleration_gate() {
    let mut t = lab(); let u = t.base(0, R); let g = t.base(0, "Gold"); let r = t.g.pl[0].runes[0]; let l = t.legend(0, "Sett, The Boss");
    t.g.om(u).exhausted = true; t.g.om(g).exhausted = true; t.g.om(r).exhausted = true; t.g.om(l).exhausted = true;
    t.hand(0, "Acceleration Gate"); t.act("Play Acceleration Gate"); assert!(!has_pick(&mut t, l));
    run(&mut t, &[u, g, r], true);
    assert!(!t.g().o(u).exhausted && !t.g().o(g).exhausted && !t.g().o(r).exhausted && t.g().o(l).exhausted);
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).exhausted = true; t.hand(0, "Acceleration Gate");
    t.act("Play Acceleration Gate"); run(&mut t, &[], true); assert!(t.g().o(u).exhausted);
}

#[test] fn mel_souls_reflection() {
    let mut t = lab(); let l = t.legend(0, "Mel, Soul's Reflection"); t.base(0, "Noxian Emissary");
    let u = t.put(0, R, B0); let home = t.base(0, "Recruit");
    t.act("Noxian Emissary: Empower"); run(&mut t, &[], true); assert_eq!(t.g().o(l).emp, 1);
    t.act("Mel, Soul's Reflection: Give a unit at a battlefield -2 Might"); assert!(!has_pick(&mut t, home));
    run(&mut t, &[u], true);
    assert_eq!((t.m(u), t.g().o(l).emp, t.g().o(l).exhausted), (3, 0, true));
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn ambessa_matriarch_of_war() {
    let mut t = lab(); let l = t.legend(0, "Ambessa, Matriarch of War"); t.base(0, "Noxian Emissary");
    let u = t.base(0, R); t.g.om(u).exhausted = true;
    t.act("Noxian Emissary: Empower"); run(&mut t, &[], true); assert_eq!(t.g().o(l).emp, 1);
    t.act("Ambessa, Matriarch of War: Ready a unit"); run(&mut t, &[u], true);
    assert!(!t.g().o(u).exhausted && t.g().o(l).emp == 0 && t.g().o(l).exhausted);
}

#[test] fn public_execution() {
    let mut t = lab(); let f = t.base(0, R); let w = t.base(1, "Hungry Wolf"); let eq = t.base(1, R); t.hand(0, "Public Execution");
    t.act("Play Public Execution"); run(&mut t, &[f, w], true); assert!(dead(&t, w) && !dead(&t, eq));
    let mut t = lab(); let f = t.base(0, R); let w = t.base(1, "Recruit"); let f2 = t.base(0, "The Empyrean"); let w2 = t.base(1, "Hungry Wolf");
    t.hand(0, "Public Execution");
    cast(&mut t, "Public Execution", &[f, w]); assert!(dead(&t, w)); let s = trash_named(&t, "Public Execution");
    let n = free(&t, 0); let r = t.g().pl[0].runes.len();
    t.act("Play Public Execution"); run(&mut t, &[f2, w2], true);
    assert!(dead(&t, w2) && zone(&t, s) == Zone::Banish); assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (5, 2));
}

#[test] fn kinkou_temple() {
    let mut t = lab(); t.bf(0, "Kinkou Temple"); let u = t.put(0, "Horns of the Dragon", B0); let v = t.put(0, "Horns of the Dragon", B1); let r = t.put(0, R, B0);
    assert_eq!((t.m(u), t.m(v), t.m(r)), (7, 6, 5));
}

#[test] fn mystic_vortex() {
    let mut t = lab(); t.bf(0, "Mystic Vortex"); let u = t.base(0, R); t.put(1, "Pit Rookie", B0); t.hand(0, "Stupefy");
    t.mv(u, B0); if t.can("Done") { t.act("Done"); } until(&mut t, &[], true);
    let n = free(&t, 0); let r = t.g().pl[0].runes.len(); t.act("Play Stupefy"); run(&mut t, &[u], true);
    assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (1, 1));
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Stupefy"); let n = free(&t, 0); let r = t.g.pl[0].runes.len();
    cast(&mut t, "Stupefy", &[u]); assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (1, 0));
    let mut t = lab(); t.bf(0, "Mystic Vortex"); let u = t.base(0, R); t.put(1, "Pit Rookie", B1); t.hand(0, "Stupefy");
    t.mv(u, B1); if t.can("Done") { t.act("Done"); } until(&mut t, &[], true);
    let n = free(&t, 0); let r = t.g().pl[0].runes.len(); t.act("Play Stupefy"); run(&mut t, &[u], true);
    assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (1, 0));
}

#[test] fn piltovan_forge() {
    let mut t = lab(); t.bf(0, "Piltovan Forge"); t.put(0, R, B0);
    let a = t.base(0, "Questionable Tome"); let b = t.base(0, "Questionable Tome"); t.g.om(a).emp = 1; t.g.om(b).emp = 1;
    t.deck(0, "Stupefy"); t.deck(0, "Cleave");
    let n = free(&t, 0); t.act("Questionable Tome: Draw 1"); run(&mut t, &[], true); assert_eq!(n - free(&t, 0), 0);
    let n = free(&t, 0); t.act("Questionable Tome: Draw 1"); run(&mut t, &[], true); assert_eq!(n - free(&t, 0), 1);
    let mut t = lab(); t.bf(0, "Piltovan Forge");
    let a = t.base(0, "Questionable Tome"); t.g.om(a).emp = 1; t.deck(0, "Stupefy");
    let n = free(&t, 0); t.act("Questionable Tome: Draw 1"); run(&mut t, &[], true); assert_eq!(n - free(&t, 0), 1);
    let mut t = lab(); t.bf(0, "Piltovan Forge"); t.put(0, R, B0); let a = t.base(1, "Questionable Tome"); t.g.om(a).emp = 1;
    t.deck(1, "Stupefy"); pass_turn(&mut t, &[], false);
    let n = free(&t, 1); t.act("Questionable Tome: Draw 1"); run(&mut t, &[], true); assert_eq!(n - free(&t, 1), 1);
}

#[test] fn protective_sands() {
    let mut t = Lab::new(); t.runes(0, "Fury", 4); t.rich(1); t.bf(0, "Protective Sands"); t.deck(0, "Stupefy");
    let u = t.base(0, R); t.mv(u, B0); run(&mut t, &[], true); assert_eq!((t.hand_n(0), free(&t, 0)), (1, 3));
    let mut t = Lab::new(); t.runes(0, "Fury", 4); t.rich(1); t.bf(0, "Protective Sands"); t.deck(0, "Stupefy");
    let u = t.base(0, R); t.mv(u, B0); run(&mut t, &[], false); assert_eq!((t.hand_n(0), free(&t, 0)), (0, 4));
    let mut t = Lab::new(); t.runes(0, "Fury", 5); t.rich(1); t.bf(0, "Protective Sands"); t.deck(0, "Stupefy");
    let u = t.base(0, R); t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 0);
}

#[test] fn sandswept_tomb() {
    let mut t = lab(); t.bf(0, "Sandswept Tomb"); let u = t.put(0, R, B0); t.hand(0, "Punch First");
    let n = free(&t, 0); let r = t.g.pl[0].runes.len();
    t.act("Play Punch First"); run(&mut t, &[u], true);
    assert_eq!(t.m(u), 10); assert_eq!(r - t.g().pl[0].runes.len(), 1); assert_eq!(n - free(&t, 0), 1);
    let mut t = lab(); t.bf(0, "Sandswept Tomb"); t.put(0, R, B0); let e = t.put(1, R, B0); t.hand(0, "Punch First");
    let n = free(&t, 0); let r = t.g.pl[0].runes.len(); cast(&mut t, "Punch First", &[e]);
    assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (2, 2));
    let mut t = lab(); t.bf(0, "Sandswept Tomb"); t.put(0, R, B0); let u = t.put(0, R, B1); t.hand(0, "Punch First");
    let n = free(&t, 0); let r = t.g.pl[0].runes.len(); cast(&mut t, "Punch First", &[u]);
    assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (2, 2));
}

#[test] fn shadow_temple() {
    let mut t = lab(); t.bf(0, "Shadow Temple"); let a = t.deck(0, "Stupefy"); let b = t.deck(0, "Cleave"); let c = t.deck(0, "Salvage");
    t.put(0, R, B0); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false);
    assert_eq!([a, b, c].map(|o| zone(&t, o)), [Zone::Trash, Zone::Trash, Zone::Trash]);
}

#[test] fn threshold_of_the_gray() {
    let mut t = lab(); t.bf(0, "Threshold of the Gray"); for r in t.g.pl[0].runes.clone() { t.g.om(r).exhausted = true }
    let u = t.base(0, R); t.put(1, "Pit Rookie", B0); t.hand(0, "Stupefy"); t.deck(0, "Cleave");
    t.mv(u, B0); when(&mut t, "Play Stupefy"); run(&mut t, &[u], true); assert_eq!(t.hand_n(0), 1);
}
