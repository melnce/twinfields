//! Unleashed cards, each checked against its printed text.
use riftbound_engine::{db::*, g::*, lab::*};
mod common;
use common::*;
const R: &str = "Battering Ram"; // 5 Might, no abilities

fn decline(t: &mut Lab) { while t.kind() == Some(Dk::PayOptional) { t.act("No"); } }
fn rec(t: &Lab, n: usize) -> usize { n - t.g().pl[0].runes.len() }
fn rs(t: &Lab, p: usize) -> usize { t.g().pl[p].runes.len() }
fn bf0(t: &Lab) -> O { t.g().bfs[0].o }
fn bf1(t: &Lab) -> O { t.g().bfs[1].o }
fn bf_name(t: &Lab, b: usize) -> &str { t.g().c(t.g().bfs[b].o).name.as_str() }
fn pit() -> Loc { Loc::Bf(2) }

// ---- UNL batch 1 ----
#[test] fn arena_kingpin() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Arena Kingpin"); let n = free(&t, 0);
    cast(&mut t, "Arena Kingpin", &[]);
    let k = find_on(&t, "Arena Kingpin"); assert!(!t.g().o(k).exhausted); assert_eq!((t.m(k), n - free(&t, 0)), (3, 5));
    act(&mut t, "Arena Kingpin"); run(&mut t, &[u], true);
    assert!(t.g().o(k).exhausted); assert_eq!(t.m(u), 8); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn prepared_neophyte() {
    let mut t = lab(); let n = t.base(0, "Prepared Neophyte"); let d = t.put(1, "Recruit", B0);
    t.hand(0, "Right of Conquest"); t.hand(0, "Disintegrate");
    cast(&mut t, "Right of Conquest", &[]); assert_eq!(t.m(n), 1);
    cast(&mut t, "Disintegrate", &[d]); assert_eq!(t.m(n), 5);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(n), 1);
}

#[test] fn revna_the_lorekeeper() {
    let mut t = lab(); let r = t.put(0, "Revna the Lorekeeper", B0); t.put(0, "Recruit", B1);
    assert_eq!(kw(&t.g, r, Kw::Ganking), 1); t.mv(r, B1); run(&mut t, &[], true); assert_eq!(t.at(r), Some(B1));
    let mut t = lab(); let r = t.base(0, "Revna the Lorekeeper"); t.g.om(r).exhausted = true;
    let u = t.base(0, R); let d = t.put(1, "Recruit", B0); t.hand(0, "Cleave"); t.hand(0, "Disintegrate");
    cast(&mut t, "Cleave", &[u]); assert!(t.g().o(r).exhausted);
    cast(&mut t, "Disintegrate", &[d]); assert!(!t.g().o(r).exhausted);
    let mut t = lab(); t.hand(0, "Revna the Lorekeeper"); let n = free(&t, 0); cast(&mut t, "Revna the Lorekeeper", &[]);
    assert_eq!((n - free(&t, 0), rs(&t, 0)), (7, 23));
}

#[test] fn towering_pairofant() {
    let mut t = lab(); let p = t.base(0, "Towering Pairofant"); let e = t.put(1, "Yeti Brawler", B1);
    assert_eq!((t.g.might(p), kw(&t.g, p, Kw::Assault)), (6, 1));
    assert!(t.can("End turn")); t.mv(p, B1); while t.kind() == Some(Dk::MoveMore) { t.act("Done"); }
    if matches!(t.kind(), Some(Dk::Focus | Dk::Priority)) { assert_eq!(t.m(p), 7); }
    run(&mut t, &[], true); assert!(!dead(&t, p) && dead(&t, e));
    let mut t = lab(); t.hand(0, "Towering Pairofant"); let n = free(&t, 0); cast(&mut t, "Towering Pairofant", &[]);
    let p = find_on(&t, "Towering Pairofant"); assert!(t.g().o(p).exhausted); assert_eq!(n - free(&t, 0), 6);
    let mut t = lab(); let d = t.put(1, "Recruit", B0); t.hand(0, "Falling Star"); t.hand(0, "Towering Pairofant");
    cast(&mut t, "Falling Star", &[d, d]); assert!(dead(&t, d));
    let n = free(&t, 0); cast(&mut t, "Towering Pairofant", &[]);
    let p = find_on(&t, "Towering Pairofant"); assert!(!t.g().o(p).exhausted); assert_eq!(n - free(&t, 0), 6);
}

#[test] fn upstage_comedy() {
    let mut t = lab(); let (u, v) = (t.base(0, R), t.base(0, "Pit Rookie")); t.g.om(u).exhausted = true; t.g.om(v).exhausted = true;
    t.hand(0, "Upstage Comedy"); let n = free(&t, 0);
    t.act("Play Upstage Comedy"); decline(&mut t); run(&mut t, &[u], true);
    assert!(!t.g().o(u).exhausted && t.g().o(v).exhausted); assert_eq!(n - free(&t, 0), 2);
    let mut t = lab(); let (u, v) = (t.base(0, R), t.base(0, "Pit Rookie")); t.g.om(u).exhausted = true; t.g.om(v).exhausted = true;
    t.hand(0, "Upstage Comedy"); let n = free(&t, 0);
    t.act("Play Upstage Comedy"); t.act("Yes"); decline(&mut t); run(&mut t, &[u, v], true);
    assert!(!t.g().o(u).exhausted && !t.g().o(v).exhausted); assert_eq!(n - free(&t, 0), 4);
}

#[test] fn vault_breaker() {
    let mut t = lab(); let u = t.put(0, R, B1); t.hand(0, "Vault Breaker"); let n = free(&t, 0);
    cast(&mut t, "Vault Breaker", &[u]);
    assert_eq!((kw(t.g(), u, Kw::Assault), kw(t.g(), u, Kw::Ganking), n - free(&t, 0), rs(&t, 0)), (2, 1, 1, 23));
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.at(u), Some(B0));
    pass_turn(&mut t, &[], false); assert_eq!((kw(t.g(), u, Kw::Assault), kw(t.g(), u, Kw::Ganking)), (0, 0));
}

#[test] fn fresh_beans() {
    let mut t = lab(); t.base(0, "Fresh Beans"); t.hand(0, "Pit Rookie"); let b = find_on(&t, "Fresh Beans");
    cast(&mut t, "Pit Rookie", &[]); assert!(!t.g().o(b).exhausted); assert_eq!(t.hand_n(0), 0);
    let mut t = lab(); let b = t.base(0, "Fresh Beans"); t.put(0, "Recruit", B0); t.put(1, "Recruit", B1);
    let a = t.base(0, R); t.hand(0, "Grim Apothecary"); t.mv(a, B1);
    when(&mut t, "Play Grim Apothecary"); run(&mut t, &[], true);
    assert!(t.g().o(b).exhausted); assert!(t.hand_n(0) >= 1);
    let mut t = lab(); let b = t.base(0, "Fresh Beans"); t.put(0, "Recruit", B0); t.put(1, "Recruit", B1);
    let a = t.base(0, R); t.hand(0, "Grim Apothecary"); t.mv(a, B1);
    when(&mut t, "Play Grim Apothecary"); run(&mut t, &[], false);
    assert!(!t.g().o(b).exhausted);
}

#[test] fn lord_broadmane() {
    let mut t = lab(); let here = t.put(0, "Recruit", B0); let other = t.put(0, "Pit Rookie", B1); let base = t.base(0, "Pit Rookie");
    t.hand(0, "Lord Broadmane"); play_at(&mut t, "Lord Broadmane", B0, &[]);
    let m = find_on(&t, "Lord Broadmane");
    assert_eq!((kw(t.g(), here, Kw::Assault), kw(t.g(), m, Kw::Assault), kw(t.g(), other, Kw::Assault), kw(t.g(), base, Kw::Assault)), (1, 0, 0, 0));
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), here, Kw::Assault), 0);
    let mut t = lab(); t.put(0, "Recruit", B0); t.put(1, "Recruit", B1); let a = t.base(0, R); t.hand(0, "Lord Broadmane");
    t.mv(a, B1); for _ in 0..6 { if t.can("Play Lord Broadmane") { break } t.act("Pass"); }
    play_at(&mut t, "Lord Broadmane", B1, &[]); assert_eq!(t.at(find_on(&t, "Lord Broadmane")), Some(B1));
}

#[test] fn monster_harpoon() {
    let mut t = lab(); let bf = t.put(1, R, B0); let home = t.base(1, "Pit Rookie"); t.hand(0, "Monster Harpoon");
    t.act("Play Monster Harpoon"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(home)));
    run(&mut t, &[bf], true); assert_eq!(t.g().o(bf).damage, 2);
    let mut t = lab(); t.put(0, "Recruit", B0); t.hidden(0, "Fox-Fire", 0); let bf = t.put(1, R, B1); t.hand(0, "Monster Harpoon");
    let n = free(&t, 0); cast(&mut t, "Monster Harpoon", &[bf]);
    assert_eq!((t.g().o(bf).damage, n - free(&t, 0), rs(&t, 0)), (4, 1, 23));
}

#[test] fn right_of_conquest() {
    for k in [0usize, 1, 2] {
        let mut t = lab(); if k >= 1 { t.put(0, "Recruit", B0); } if k >= 2 { t.put(0, "Recruit", B1); }
        t.hand(0, "Right of Conquest"); let n = free(&t, 0); cast(&mut t, "Right of Conquest", &[]);
        assert_eq!((t.hand_n(0), n - free(&t, 0), rs(&t, 0)), (1 + k, 3, 23));
    }
}

#[test] fn scorchclaw() {
    let mut t = lab(); t.g.pl[0].xp = 2; t.hand(0, "Scorchclaw"); cast(&mut t, "Scorchclaw", &[]);
    let s = find_on(&t, "Scorchclaw"); assert_eq!((t.m(s), t.g().o(s).exhausted, kw(t.g(), s, Kw::Hunt)), (3, true, 2));
    let mut t = lab(); t.g.pl[0].xp = 3; t.hand(0, "Scorchclaw"); let n = free(&t, 0); cast(&mut t, "Scorchclaw", &[]);
    let s = find_on(&t, "Scorchclaw"); assert!(!t.g().o(s).exhausted); assert_eq!((t.m(s), n - free(&t, 0), rs(&t, 0)), (4, 3, 23));
    let mut t = lab(); let s = t.base(0, "Scorchclaw"); t.mv(s, B0); run(&mut t, &[], true); assert_eq!(t.g().pl[0].xp, 2);
    let mut t = lab(); t.put(0, "Scorchclaw", B0); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert_eq!(t.g().pl[0].xp, 2);
}

#[test] fn square_up() {
    let mut t = lab(); let u = t.base(0, R); t.put(1, "Recruit", B0); t.hand(0, "Square Up"); t.hand(0, "Stupefy"); let n = free(&t, 0);
    t.act("Play Square Up"); decline(&mut t); run(&mut t, &[u], true);
    assert_eq!((kw(t.g(), u, Kw::Assault), t.hand_n(0), n - free(&t, 0)), (4, 1, 4));
    t.mv(u, B0); assert_eq!(t.m(u), 9); run(&mut t, &[], true);
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), u, Kw::Assault), 0);
    let mut t = lab(); let (u, v) = (t.base(0, R), t.base(0, "Pit Rookie")); t.hand(0, "Square Up"); t.hand(0, "Stupefy");
    t.act("Play Square Up"); t.act("Yes"); decline(&mut t); run(&mut t, &[u, v], true);
    assert_eq!((kw(t.g(), u, Kw::Assault), kw(t.g(), v, Kw::Assault)), (4, 4));
    assert_eq!(t.g().pl[0].trash.iter().filter(|&&o| t.g().c(o).name == "Stupefy").count(), 1);
}

#[test] fn yeti_brawler() {
    let mut t = lab(); let y = t.base(0, "Yeti Brawler"); t.put(1, "Recruit", B0); t.mv(y, B0); run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Gold"), 2); assert!(t.g().board.iter().filter(|&&o| t.g().c(o).name == "Gold").all(|&o| t.g().o(o).exhausted));
    let mut t = lab(); let y = t.base(0, "Yeti Brawler"); t.put(1, R, B0); t.mv(y, B0); run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Gold"), 0);
    let mut t = lab(); let y = t.base(0, "Yeti Brawler"); t.mv(y, B0); run(&mut t, &[], true); assert_eq!(count(&t, 0, "Gold"), 0);
}

#[test] fn dancing_grenade() {
    let mut t = lab(); let u = t.base(1, R); t.hand(0, "Dancing Grenade"); let n = free(&t, 0);
    t.act("Play Dancing Grenade"); run(&mut t, &[u], false);
    assert_eq!((t.g().o(u).damage, n - free(&t, 0), rs(&t, 0)), (2, 2, 23));
    let mut t = lab(); let u = t.base(1, R); t.hand(0, "Dancing Grenade");
    t.act("Play Dancing Grenade"); run(&mut t, &[u, u], true); assert!(dead(&t, u));
}

#[test] fn grim_apothecary() {
    let mut t = lab(); let r = t.put(0, "Pit Rookie", B0); t.hand(0, "Grim Apothecary");
    t.act("Play Grim Apothecary"); decline(&mut t); run(&mut t, &[], false);
    assert_eq!(t.at(r), Some(B0));
    let mut t = lab(); let r = t.put(0, "Pit Rookie", B0); let home = t.base(0, R); let e = t.put(1, "Pit Rookie", B1);
    t.hand(0, "Grim Apothecary"); t.act("Play Grim Apothecary"); decline(&mut t); t.opt(Opt::At(BASE0));
    if t.kind() == Some(Dk::YesNo) { t.act("Yes"); }
    if t.kind() == Some(Dk::Target) {
        assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(home) || x.2 == Opt::Pick(e)));
        assert!(t.options().iter().any(|x| x.2 == Opt::Pick(r)));
    }
    run(&mut t, &[r], true);
    assert_eq!(zone(&t, r), Zone::Hand); assert_eq!((t.at(home), t.at(e)), (Some(BASE0), Some(B1)));
    let mut t = lab(); t.put(0, "Recruit", B0); t.put(1, "Recruit", B1); let a = t.base(0, R); t.hand(0, "Grim Apothecary");
    t.mv(a, B1); for _ in 0..6 { if t.can("Play Grim Apothecary") { break } t.act("Pass"); }
    play_at(&mut t, "Grim Apothecary", B1, &[]); assert_eq!(t.at(find_on(&t, "Grim Apothecary")), Some(B1));
}

#[test] fn katarina_reckless() {
    let mut t = lab(); t.put(0, "Recruit", B0); let k = t.base(0, "Katarina, Reckless"); t.g.om(k).exhausted = true;
    t.hand(0, "Fox-Fire"); act(&mut t, "Hide Fox-Fire"); run(&mut t, &[], true); assert!(!t.g().o(k).exhausted);
    let mut t = lab(); t.put(0, "Recruit", B0); t.base(0, "Katarina, Reckless"); t.hidden(0, "Teemo, Scout", 0);
    let e = t.put(1, R, B1); t.act("Play Teemo, Scout from hidden"); run(&mut t, &[e], true);
    assert_eq!(t.g().o(e).damage, 2);
}

#[test] fn undying_legion() {
    let mut t = lab(); t.trash(0, "Undying Legion"); t.hand(0, "Pit Rookie");
    assert!(!t.can("Play Undying Legion"));
    cast(&mut t, "Pit Rookie", &[]); assert!(t.can("Play Undying Legion"));
    let n = free(&t, 0); cast(&mut t, "Undying Legion", &[]);
    let u = find_on(&t, "Undying Legion"); assert!(t.g().o(u).exhausted); assert_eq!((t.m(u), n - free(&t, 0), rs(&t, 0)), (3, 3, 23));
    let mut t = lab(); t.hand(0, "Undying Legion"); let n = free(&t, 0); cast(&mut t, "Undying Legion", &[]);
    assert_eq!((n - free(&t, 0), rs(&t, 0)), (3, 24));
}

#[test] fn xerath_freed() {
    let mut t = lab(); let _x = t.base(0, "Xerath, Freed"); assert!(!t.options().iter().any(|o| o.1.starts_with("Xerath")));
    let mut t = lab(); let x = t.put(0, "Xerath, Freed", B0); let u = t.base(1, R); let n = free(&t, 0);
    act(&mut t, "Xerath, Freed"); run(&mut t, &[u], true);
    assert!(t.g().o(x).exhausted); assert_eq!((t.g().o(u).damage, n - free(&t, 0), rs(&t, 0)), (3, 1, 23));
}

#[test] fn inviolus_vox() {
    let mut t = lab(); let v = t.base(0, "Inviolus Vox"); t.mv(v, B0); run(&mut t, &[v], true);
    assert_eq!(t.m(v), 16); pass_turn(&mut t, &[], false); assert_eq!(t.m(v), 8);
    let mut t = lab(); t.hand(0, "Inviolus Vox"); let n = free(&t, 0); t.act("Play Inviolus Vox"); decline(&mut t); run(&mut t, &[], true);
    assert_eq!((n - free(&t, 0), rs(&t, 0)), (8, 22));
}

#[test] fn red_brambleback() {
    let mut t = lab(); t.hand(0, "Red Brambleback"); let n = free(&t, 0);
    t.act("Play Red Brambleback"); decline(&mut t); run(&mut t, &[], true);
    let b = find_on(&t, "Red Brambleback"); assert!(t.g().o(b).exhausted); assert_eq!((kw(t.g(), b, Kw::Accelerate), n - free(&t, 0), rs(&t, 0)), (1, 4, 23));
    let mut t = lab(); t.hand(0, "Red Brambleback"); let n = free(&t, 0);
    t.act("Play Red Brambleback"); t.act("Yes"); decline(&mut t); run(&mut t, &[], true);
    let b = find_on(&t, "Red Brambleback"); assert!(!t.g().o(b).exhausted); assert_eq!((n - free(&t, 0), rs(&t, 0)), (5, 22));
    let mut t = lab(); let u = t.base(0, "Pit Rookie"); let b = t.base(0, "Red Brambleback");
    t.mv(b, B0); while t.kind() == Some(Dk::MoveMore) { t.act("Done"); } run(&mut t, &[u, b], true);
    assert_eq!((t.g().o(u).buffs, t.g().o(b).buffs, t.m(u), t.m(b)), (1, 1, 3, 5));
}

#[test] fn vi_hotheaded() {
    let mut t = lab(); let r = t.put(1, "Pit Rookie", B1); t.hand(0, "Hextech Ray");
    let n = free(&t, 0); cast(&mut t, "Hextech Ray", &[r]); assert_eq!((n - free(&t, 0), rs(&t, 0)), (1, 23));
    let mut t = lab(); let v = t.put(1, "Vi, Hotheaded", B0); t.hand(0, "Hextech Ray");
    assert_eq!(kw(&t.g, v, Kw::Deflect), 1);
    let n = free(&t, 0); cast(&mut t, "Hextech Ray", &[v]); assert_eq!((n - free(&t, 0), rs(&t, 0)), (2, 22));
    let mut t = lab(); let v = t.base(0, "Vi, Hotheaded"); let n = free(&t, 0);
    act(&mut t, "Vi, Hotheaded"); run(&mut t, &[], true);
    assert!(!t.g().o(v).exhausted); assert_eq!((t.m(v), n - free(&t, 0), rs(&t, 0)), (6, 2, 23));
    act(&mut t, "Vi, Hotheaded"); run(&mut t, &[], true); assert_eq!(t.m(v), 12);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(v), 3);
}

#[test] fn combat_experience() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Combat Experience"); let n = free(&t, 0);
    cast(&mut t, "Combat Experience", &[u]); assert_eq!((t.m(u), n - free(&t, 0)), (6, 1));
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
    let mut t = lab(); t.g.pl[0].xp = 6; let u = t.base(0, R); t.hand(0, "Combat Experience");
    cast(&mut t, "Combat Experience", &[u]); assert_eq!(t.m(u), 8);
    let mut t = lab(); let u = t.put(1, R, B0); t.hand(0, "Hextech Ray"); t.hand(1, "Combat Experience");
    t.act("Play Hextech Ray"); until(&mut t, &[u], true); when(&mut t, "Play Combat Experience"); run(&mut t, &[u], true);
    assert_eq!((t.m(u), t.g().o(u).damage), (6, 3));
}

#[test] fn double_trouble() {
    let mut t = lab(); let a = t.deck(0, "Stupefy"); let b = t.deck(0, "Cleave"); let c = t.deck(0, R);
    t.hand(0, "Double Trouble"); let n = free(&t, 0);
    t.act("Play Double Trouble"); decline(&mut t); run(&mut t, &[c], true);
    assert_eq!((zone(&t, c), zone(&t, a), zone(&t, b), n - free(&t, 0)), (Zone::Hand, Zone::Deck, Zone::Deck, 2));
    let mut t = lab(); let a = t.deck(0, "Stupefy"); let b = t.deck(0, "Cleave"); let c = t.deck(0, "Singularity");
    t.hand(0, "Double Trouble"); t.act("Play Double Trouble"); decline(&mut t); run(&mut t, &[], false);
    assert_eq!((zone(&t, a), zone(&t, b), zone(&t, c), t.hand_n(0)), (Zone::Deck, Zone::Deck, Zone::Deck, 0));
}

#[test] fn frisky_hunter() {
    let mut t = lab(); t.hand(0, "Frisky Hunter"); let n = free(&t, 0); cast(&mut t, "Frisky Hunter", &[]);
    let h = find_on(&t, "Frisky Hunter"); let b = find_on(&t, "Bird");
    assert_eq!((t.at(h), t.at(b), t.m(b), kw(t.g(), b, Kw::Deflect), t.g().o(b).exhausted, n - free(&t, 0)), (Some(BASE0), Some(BASE0), 1, 1, true, 4));
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Frisky Hunter"); play_at(&mut t, "Frisky Hunter", B0, &[]);
    let b = find_on(&t, "Bird"); assert_eq!(t.at(b), Some(B0));
}

#[test] fn herald_of_spring() {
    let mut t = lab(); t.hand(0, "Herald of Spring"); let n = free(&t, 0); cast(&mut t, "Herald of Spring", &[]);
    assert_eq!((t.g().pl[0].xp, n - free(&t, 0), rs(&t, 0)), (2, 4, 23));
    let h = find_on(&t, "Herald of Spring"); assert_eq!(kw(t.g(), h, Kw::Hunt), 1);
    let mut t = lab(); let h = t.base(0, "Herald of Spring"); t.mv(h, B0); run(&mut t, &[], true); assert_eq!(t.g().pl[0].xp, 1);
}

#[test] fn monch() {
    let mut t = lab(); t.hand(0, "Monch"); let n = free(&t, 0); cast(&mut t, "Monch", &[]);
    let m = find_on(&t, "Monch"); assert!(t.g().o(m).exhausted); assert_eq!((t.m(m), n - free(&t, 0)), (6, 6));
    let mut t = lab(); let e = t.put(1, R, B0); t.g.om(e).stunned = true; t.hand(0, "Monch"); let n = free(&t, 0);
    cast(&mut t, "Monch", &[]); let m = find_on(&t, "Monch"); assert!(!t.g().o(m).exhausted); assert_eq!(n - free(&t, 0), 4);
    let mut t = lab(); let e = t.base(0, R); t.g.om(e).stunned = true; t.hand(0, "Monch"); let n = free(&t, 0);
    cast(&mut t, "Monch", &[]); let m = find_on(&t, "Monch"); assert!(t.g().o(m).exhausted); assert_eq!(n - free(&t, 0), 6);
}

#[test] fn shadow_watcher() {
    let mut t = lab(); t.hand(0, "Shadow Watcher"); let n = free(&t, 0); cast(&mut t, "Shadow Watcher", &[]);
    let s = find_on(&t, "Shadow Watcher"); assert!(t.g().o(s).exhausted); assert_eq!((t.m(s), n - free(&t, 0), rs(&t, 0)), (5, 4, 23));
    let mut t = lab(); t.base(0, "Sprite"); t.hand(0, "Shadow Watcher");
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false);
    let n = free(&t, 0); cast(&mut t, "Shadow Watcher", &[]);
    let s = find_on(&t, "Shadow Watcher"); assert!(!t.g().o(s).exhausted); assert_eq!(n - free(&t, 0), 4);
    let mut t = lab(); let d = t.put(1, "Recruit", B0); t.hand(0, "Falling Star"); t.hand(0, "Shadow Watcher");
    cast(&mut t, "Falling Star", &[d, d]); cast(&mut t, "Shadow Watcher", &[]);
    assert!(t.g().o(find_on(&t, "Shadow Watcher")).exhausted);
}

#[test] fn skyward_strike() {
    let mut t = lab(); let e = t.put(1, R, B0); let f = t.base(0, R); t.hand(0, "Skyward Strike");
    t.act("Play Skyward Strike");
    if t.kind() == Some(Dk::Target) { assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(f))); t.pick(e); }
    t.opt(Opt::At(BASE1)); run(&mut t, &[], false);
    assert_eq!((t.at(e), t.g().o(e).stunned), (Some(BASE1), false));
    let mut t = lab(); t.g.pl[0].xp = 6; let e = t.put(1, R, B0); t.hand(0, "Skyward Strike"); let n = free(&t, 0);
    t.act("Play Skyward Strike"); if t.kind() == Some(Dk::Target) { t.pick(e); } t.opt(Opt::At(BASE1)); run(&mut t, &[e], true);
    assert!(t.g().o(e).stunned); assert_eq!((t.at(e), n - free(&t, 0), rs(&t, 0)), (Some(BASE1), 2, 23));
}

#[test] fn wuju_apprentice() {
    let mut t = lab(); t.hand(0, "Wuju Apprentice"); let n = free(&t, 0); cast(&mut t, "Wuju Apprentice", &[]);
    assert_eq!((t.hand_n(0), n - free(&t, 0), kw(t.g(), find_on(&t, "Wuju Apprentice"), Kw::Hunt)), (0, 2, 1));
    let mut t = lab(); t.g.pl[0].xp = 6; t.hand(0, "Wuju Apprentice"); cast(&mut t, "Wuju Apprentice", &[]);
    assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); let w = t.base(0, "Wuju Apprentice"); t.mv(w, B0); run(&mut t, &[], true); assert_eq!(t.g().pl[0].xp, 1);
}

#[test] fn allay_eager_admirer() {
    let mut t = lab(); let a = t.base(0, "Allay, Eager Admirer"); let r = t.base(0, "Recruit");
    assert_eq!((kw(&t.g, a, Kw::Deflect), kw(&t.g, r, Kw::Deflect)), (1, 0));
    let mut t = lab(); let a = t.put(0, "Allay, Eager Admirer", B0); let r = t.put(0, "Recruit", B0); let far = t.put(0, "Pit Rookie", B1); let e = t.put(1, "Recruit", B0);
    assert_eq!((kw(&t.g, a, Kw::Deflect), kw(&t.g, r, Kw::Deflect), kw(&t.g, far, Kw::Deflect), kw(&t.g, e, Kw::Deflect)), (1, 1, 0, 0));
    t.hand(0, "Hextech Ray"); let n = free(&t, 0); cast(&mut t, "Hextech Ray", &[e]); assert_eq!((n - free(&t, 0), rs(&t, 0)), (1, 23));
    let mut t = lab(); t.put(0, "Allay, Eager Admirer", B0); let r = t.put(0, "Pit Rookie", B0); t.hand(1, "Hextech Ray");
    pass_turn(&mut t, &[], false); let n = free(&t, 1); cast(&mut t, "Hextech Ray", &[r]);
    assert_eq!((n - free(&t, 1), rs(&t, 1)), (2, 24));
}

#[test] fn enthusiastic_promoter() {
    let mut t = lab(); let p = t.put(0, "Enthusiastic Promoter", B0); let r = t.put(0, "Recruit", B0); let far = t.put(0, "Pit Rookie", B1);
    assert_eq!(kw(&t.g, p, Kw::Backline), 1);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false);
    assert_eq!((t.g().o(p).buffs, t.g().o(r).buffs, t.g().o(far).buffs, t.m(p), t.m(r)), (1, 1, 0, 3, 2));
    let mut t = lab(); let p = t.put(0, "Enthusiastic Promoter", B0); let ram = t.put(0, R, B0); let rook = t.put(0, "Pit Rookie", B0); let a = t.base(1, "Recruit");
    pass_turn(&mut t, &[], false); t.mv(a, B0); while t.kind() == Some(Dk::MoveMore) { t.act("Done"); }
    for _ in 0..12 { if t.kind() == Some(Dk::Damage) { break } if t.can("Pass") { t.act("Pass"); } else { break } }
    if t.kind() == Some(Dk::Damage) {
        assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(p)));
        assert!(t.options().iter().any(|x| x.2 == Opt::Pick(ram) || x.2 == Opt::Pick(rook)));
    }
    run(&mut t, &[], false);
}

#[test] fn flurry_of_feathers() {
    let mut t = lab(); let u = t.base(0, R); let s = t.hand(0, "Punch First"); t.hand(1, "Flurry of Feathers");
    t.act("Play Punch First"); until(&mut t, &[u], true); when(&mut t, "Play Flurry of Feathers");
    t.act("Counter a spell"); run(&mut t, &[s], true); assert_eq!(t.m(u), 5);
    let mut t = lab(); t.hand(0, "Flurry of Feathers"); let n = free(&t, 0);
    t.act("Play Flurry of Feathers"); decline(&mut t);
    if t.can("Play four 1 Might Birds with Deflect") { t.act("Play four 1 Might Birds with Deflect"); }
    run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Bird"), 4);
    assert!(t.g().units().filter(|&o| t.g().c(o).name == "Bird").all(|o| t.m(o) == 1 && kw(t.g(), o, Kw::Deflect) == 1 && t.g().o(o).exhausted));
    assert_eq!((n - free(&t, 0), rs(&t, 0)), (4, 22));
}

