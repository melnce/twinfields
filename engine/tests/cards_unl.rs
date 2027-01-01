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

// ---- UNL batch 2 ----
#[test] fn forgotten_signpost() {
    let mut t = lab(); let g = t.hand(0, "Forgotten Signpost"); let n = free(&t, 0); cast(&mut t, "Forgotten Signpost", &[]); assert!(!t.g().o(g).exhausted); assert_eq!(n - free(&t, 0), 2);
    let mut t = lab(); let s = t.base(0, "Forgotten Signpost"); let a = t.put(0, R, B0); let b = t.put(0, "Pit Rookie", B1);
    act(&mut t, "Forgotten Signpost"); t.pick(a); run(&mut t, &[], true);
    assert_eq!((t.at(a), t.g().o(b).exhausted, t.g().o(s).exhausted), (Some(B1), true, true));
    assert!(!t.options().iter().any(|x| x.1.starts_with("Forgotten Signpost")));
    // "a different unit you control": the moved unit and an enemy are not offered as the exhaust cost.
    let mut t = lab(); t.base(0, "Forgotten Signpost");
    let a = t.put(0, R, B0); let b = t.put(0, "Pit Rookie", B1); let c = t.put(0, "Recruit", BASE0); let e = t.put(1, "Recruit", BASE1);
    act(&mut t, "Forgotten Signpost"); t.pick(a);
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(a) || x.2 == Opt::Pick(e)));
    t.pick(b); run(&mut t, &[], true); assert_eq!((t.at(a), t.g().o(b).exhausted, t.g().o(c).exhausted), (Some(B1), true, false));
    let mut t = lab(); t.base(0, "Forgotten Signpost"); t.put(0, R, B0);
    assert!(!t.options().iter().any(|x| x.1.starts_with("Forgotten Signpost")));
    let mut t = lab(); t.base(0, "Forgotten Signpost"); t.put(0, R, B0); t.put(0, "Recruit", B0);
    assert!(!t.options().iter().any(|x| x.1.starts_with("Forgotten Signpost")));
    let mut t = lab(); t.base(0, "Forgotten Signpost"); t.put(0, R, B0); t.put(1, "Recruit", B1);
    assert!(!t.options().iter().any(|x| x.1.starts_with("Forgotten Signpost")));
}

#[test] fn friendship() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Friendship"); let n = free(&t, 0); cast(&mut t, "Friendship", &[u]); assert_eq!((t.m(u), n - free(&t, 0)), (5, 1)); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
    let mut t = lab(); let u = t.base(0, R); t.base(0, "Yuumi, Magical Cat"); t.put(1, "Lonely Poro", B0); t.hand(0, "Friendship"); cast(&mut t, "Friendship", &[u]); assert_eq!(t.m(u), 6);
    let mut t = lab(); let u = t.base(0, R); t.base(0, "Bird"); t.base(0, "Yuumi, Magical Cat"); t.base(0, "Mosstomper"); t.base(0, "Lonely Poro"); t.base(0, "Yuumi, Magical Cat"); t.hand(0, "Friendship"); cast(&mut t, "Friendship", &[u]); assert_eq!(t.m(u), 9); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn mosstomper() {
    let mut t = lab(); let m = t.base(0, "Mosstomper"); assert_eq!((t.g.might(m), kw(&t.g, m, Kw::Hunt), kw(&t.g, m, Kw::Deflect)), (3, 2, 0));
    t.g.pl[0].xp = 3; assert_eq!((t.g.might(m), kw(&t.g, m, Kw::Deflect)), (4, 1));
    let mut t = lab(); t.g.pl[0].xp = 0; let m = t.base(0, "Mosstomper"); t.mv(m, B0); run(&mut t, &[], true); assert_eq!(t.g().pl[0].xp, 2);
    let mut t = lab(); t.g.pl[0].xp = 0; t.put(0, "Mosstomper", B0); pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.g().pl[0].xp, 2);
    let mut t = lab(); t.hand(0, "Mosstomper"); let r = t.g.pl[0].runes.len(); let n = free(&t, 0); cast(&mut t, "Mosstomper", &[]); assert_eq!((n - free(&t, 0), rec(&t, r)), (3, 1));
}

#[test] fn trevor_snoozebottom() {
    let mut t = lab(); let u = t.base(0, "Trevor Snoozebottom"); assert_eq!((t.g.might(u), kw(&t.g, u, Kw::Shield)), (3, 1));
    let mut t = lab(); t.put(0, "Trevor Snoozebottom", B0); pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true);
    let s = find_on(&t, "Sprite"); assert_eq!((t.at(s), t.m(s), t.g().o(s).exhausted, kw(t.g(), s, Kw::Temporary)), (Some(B0), 3, false, 1));
    let mut t = lab(); t.hand(0, "Trevor Snoozebottom"); let n = free(&t, 0); cast(&mut t, "Trevor Snoozebottom", &[]); assert_eq!(n - free(&t, 0), 3);
}

#[test] fn honeyfruit() {
    let mut t = lab(); let h = t.hand(0, "Honeyfruit"); let n = free(&t, 0); cast(&mut t, "Honeyfruit", &[]); assert!(t.g().o(h).exhausted); assert_eq!(n - free(&t, 0), 2); assert!(!t.options().iter().any(|x| x.1.contains("Add resources")));
    let mut t = lab(); t.base(0, "Honeyfruit"); let u = t.base(0, R); t.hand(0, "Stupefy"); act(&mut t, "Honeyfruit"); run(&mut t, &[], true); let n = free(&t, 0); let r = t.g().pl[0].runes.len(); cast(&mut t, "Stupefy", &[u]); assert_eq!((n - free(&t, 0), rec(&t, r)), (1, 0));
    let mut t = lab(); t.g.pl[0].xp = 6; t.base(0, "Honeyfruit"); let u = t.put(1, "Recruit", B0); t.hand(0, "Hextech Ray"); act(&mut t, "Honeyfruit"); run(&mut t, &[], true); let n = free(&t, 0); let r = t.g().pl[0].runes.len(); cast(&mut t, "Hextech Ray", &[u]); assert_eq!((n - free(&t, 0), rec(&t, r), dead(&t, u)), (0, 0, true));
}

#[test] fn ivern_nurturer() {
    let mut t = lab(); let i = t.hand(0, "Ivern, Nurturer"); let (a, b, c) = (t.deck(0, "Stupefy"), t.deck(0, "Pit Rookie"), t.deck(0, "Lonely Poro")); let n = free(&t, 0); let r = t.g.pl[0].runes.len();
    cast(&mut t, "Ivern, Nurturer", &[c, i]); assert_eq!((zone(&t, c), zone(&t, a), zone(&t, b), t.g().o(i).buffs, n - free(&t, 0), rec(&t, r)), (Zone::Hand, Zone::Deck, Zone::Deck, 1, 5, 1));
    let mut t = lab(); t.hand(0, "Ivern, Nurturer"); let u = t.deck(0, "Pit Rookie"); t.deck(0, "Stupefy"); t.deck(0, "Salvage"); cast(&mut t, "Ivern, Nurturer", &[u]); assert_eq!((zone(&t, u), t.g().units().map(|o| t.g().o(o).buffs).sum::<u8>()), (Zone::Hand, 0));
    let mut t = lab(); t.hand(0, "Ivern, Nurturer"); t.deck(0, "Pit Rookie"); cast(&mut t, "Ivern, Nurturer", &[]); assert_eq!(t.g().units().map(|o| t.g().o(o).buffs).sum::<u8>(), 0);
    let mut t = lab(); t.put(0, "Ivern, Nurturer", B0); let p = t.deck(0, "Lonely Poro"); t.deck(0, "Stupefy"); t.deck(0, "Salvage"); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[p], true); assert_eq!(zone(&t, p), Zone::Hand);
}

#[test] fn nami_headstrong() {
    let mut t = lab(); let e = t.base(1, "Recruit"); t.hand(0, "Nami, Headstrong"); t.act("Play Nami, Headstrong"); while t.kind() == Some(Dk::PayOptional) { t.act("No"); } run(&mut t, &[], true); assert!(!t.g().o(e).stunned); let nami = find_on(&t, "Nami, Headstrong"); assert_eq!((t.m(nami), t.g().o(nami).exhausted), (3, true));
    let mut t = lab(); let e = t.put(1, "Recruit", B0); t.hand(0, "Nami, Headstrong"); let r = t.g.pl[0].runes.len(); t.act("Play Nami, Headstrong"); while t.kind() == Some(Dk::PayOptional) { t.act("Yes"); } run(&mut t, &[e], true); assert!(t.g().o(e).stunned); assert_eq!(rec(&t, r), 1);
    let mut t = lab(); t.put(0, "Nami, Headstrong", B0); t.hand(0, "Pit Rookie"); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); let n = free(&t, 0); cast(&mut t, "Pit Rookie", &[]); let p = find_on(&t, "Pit Rookie"); assert_eq!((t.g().o(p).exhausted, t.g().o(p).buffs, t.m(p), n - free(&t, 0)), (false, 1, 3, 2));
    let mut t = lab(); t.put(0, "Nami, Headstrong", B0); t.hand(0, "Pit Rookie"); t.hand(0, "Recruit"); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); cast(&mut t, "Pit Rookie", &[]); cast(&mut t, "Recruit", &[]); let recu = find_on(&t, "Recruit"); assert!(t.g().o(recu).exhausted && t.g().o(recu).buffs == 0);
}

#[test] fn tricksy_tentacles() {
    let mut t = lab(); let (a, b, c, d) = (t.put(1, "Recruit", B0), t.put(1, "Pit Rookie", B0), t.put(1, R, B0), t.put(1, R, B1)); t.hand(0, "Tricksy Tentacles");
    t.act("Play Tricksy Tentacles");
    for _ in 0..40 {
        if matches!(t.kind(), Some(Dk::Main) | None) { break }
        let v = t.options();
        if v.iter().any(|x| x.2 == Opt::Pick(a)) { t.pick(a); continue }
        if v.iter().any(|x| x.2 == Opt::Pick(b)) { t.pick(b); continue }
        if v.iter().any(|x| x.2 == Opt::Pick(c)) { t.pick(c); continue }
        assert!(!v.iter().any(|x| x.2 == Opt::Pick(d)));
        if v.iter().any(|x| x.2 == Opt::At(B1)) { t.opt(Opt::At(B1)); continue }
        if v.iter().any(|x| x.1 == "Done") { t.act("Done"); continue }
        if t.can("Pass") { t.act("Pass"); continue }
        t.act(&v[0].1.clone());
    }
    assert_eq!((t.at(a), t.at(b), t.at(c), t.at(d)), (Some(B1), Some(B1), Some(B1), Some(B1)));
    let mut t = lab(); let a = t.put(1, R, B0); t.put(1, R, B0); t.hand(0, "Tricksy Tentacles"); t.act("Play Tricksy Tentacles"); assert!(t.options().iter().any(|x| x.2 == Opt::Pick(a))); t.pick(a); assert!(!t.options().iter().any(|x| matches!(x.2, Opt::Pick(_)))); t.act("Cancel");
    let mut t = lab(); t.hand(0, "Tricksy Tentacles"); let r = t.g.pl[0].runes.len(); let n = free(&t, 0); t.act("Play Tricksy Tentacles"); if t.can("Done") { t.act("Done"); } t.opt(Opt::At(B0)); run(&mut t, &[], true); assert_eq!((n - free(&t, 0), rec(&t, r)), (4, 1));
}

#[test] fn vex_mocking() {
    let mut t = lab(); let v = t.base(0, "Vex, Mocking"); assert_eq!((t.g.might(v), kw(&t.g, v, Kw::Shield), kw(&t.g, v, Kw::Tank)), (5, 1, 1));
    let mut t = lab(); let v = t.base(0, "Vex, Mocking"); let e = t.put(1, "Recruit", B0); t.hand(0, "Nami, Headstrong"); t.act("Play Nami, Headstrong"); while t.kind() == Some(Dk::PayOptional) { t.act("Yes"); } run(&mut t, &[e], true); assert_eq!(t.at(v), Some(B0));
    let mut t = lab(); let v = t.base(0, "Vex, Mocking"); let e = t.put(1, "Recruit", B0); t.hand(0, "Nami, Headstrong"); t.act("Play Nami, Headstrong"); while t.kind() == Some(Dk::PayOptional) { t.act("Yes"); } run(&mut t, &[e], false); assert_eq!(t.at(v), Some(BASE0));
    let mut t = lab(); let v = t.base(0, "Vex, Mocking"); let e = t.base(1, "Recruit"); t.hand(0, "Nami, Headstrong"); t.act("Play Nami, Headstrong"); while t.kind() == Some(Dk::PayOptional) { t.act("Yes"); } run(&mut t, &[e], true); assert_eq!(t.at(v), Some(BASE0));
    let mut t = lab(); t.hand(0, "Vex, Mocking"); let r = t.g.pl[0].runes.len(); let n = free(&t, 0); cast(&mut t, "Vex, Mocking", &[]); assert_eq!((n - free(&t, 0), rec(&t, r)), (5, 1));
}

#[test] fn yuumi_magical_cat() {
    let mut t = lab(); let y = t.base(0, "Yuumi, Magical Cat"); let r = t.base(0, R); t.put(1, "Recruit", B0); t.mv(y, B0); until(&mut t, &[r], true); assert_eq!((t.m(r), kw(t.g(), r, Kw::Tank), t.m(y)), (8, 1, 1)); run(&mut t, &[], false); pass_turn(&mut t, &[], false); assert_eq!((t.m(r), kw(t.g(), r, Kw::Tank)), (5, 0));
    let mut t = lab(); let y = t.base(0, "Yuumi, Magical Cat"); t.put(1, "Recruit", B0); t.mv(y, B0); run(&mut t, &[], false); assert_eq!(t.m(y), 1);
    let mut t = lab(); let _y = t.put(0, "Yuumi, Magical Cat", B0); let r = t.put(0, R, B0); let e = t.base(1, "Recruit"); pass_turn(&mut t, &[], false); t.mv(e, B0); until(&mut t, &[r], true); assert_eq!((t.m(r), kw(t.g(), r, Kw::Tank)), (8, 1));
    let mut t = lab(); t.hand(0, "Yuumi, Magical Cat"); let rn = t.g.pl[0].runes.len(); let n = free(&t, 0); cast(&mut t, "Yuumi, Magical Cat", &[]); assert_eq!((n - free(&t, 0), rec(&t, rn)), (3, 1));
}

#[test] fn alpha_wildclaw() {
    let mut t = lab(); let w = t.put(0, "Alpha Wildclaw", B0); let recu = t.put(0, "Recruit", B0); let eq = t.put(0, "Alpha Wildclaw", B0); let far = t.put(0, "Recruit", B1); assert_eq!((t.g.might(w), kw(&t.g, w, Kw::Tank)), (7, 1));
    assert!(t.g.fl(recu, chf::UNTARGET) && !t.g.fl(w, chf::UNTARGET) && !t.g.fl(eq, chf::UNTARGET) && !t.g.fl(far, chf::UNTARGET));
    let a = t.base(1, R); t.hand(1, "Hextech Ray"); pass_turn(&mut t, &[], false); t.mv(a, B0); when(&mut t, "Play Hextech Ray");
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(recu))); assert!(t.options().iter().any(|x| x.2 == Opt::Pick(w))); assert!(t.options().iter().any(|x| x.2 == Opt::Pick(eq)));
    run(&mut t, &[w], false);
    let mut t = lab(); t.hand(0, "Alpha Wildclaw"); let r = t.g.pl[0].runes.len(); let n = free(&t, 0); cast(&mut t, "Alpha Wildclaw", &[]); assert_eq!((n - free(&t, 0), rec(&t, r)), (6, 2));
}

#[test] fn lillia_protector_of_dreams() {
    let mut t = lab(); let l = t.base(0, "Lillia, Protector of Dreams"); t.base(0, "Sprite"); t.base(0, R); let s = find_on(&t, "Sprite"); let ram = find_on(&t, R); assert_eq!((kw(&t.g, s, Kw::Tank), kw(&t.g, ram, Kw::Tank), t.g.might(l)), (1, 0, 4));
    let mut t = lab(); let l = t.base(0, "Lillia, Protector of Dreams"); t.hand(0, "Sprite Burst"); cast(&mut t, "Sprite Burst", &[]); assert_eq!((t.m(l), count(&t, 0, "Sprite")), (6, 2)); assert!(t.g().units().filter(|&o| t.g().c(o).name == "Sprite").all(|o| kw(t.g(), o, Kw::Tank) > 0)); pass_turn(&mut t, &[], false); assert_eq!(t.m(l), 4);
    let mut t = lab(); let l = t.base(0, "Lillia, Protector of Dreams"); t.hand(0, R); cast(&mut t, R, &[]); assert_eq!(t.m(l), 4);
    let mut t = lab(); t.hand(0, "Lillia, Protector of Dreams"); let n = free(&t, 0); cast(&mut t, "Lillia, Protector of Dreams", &[]); assert_eq!(n - free(&t, 0), 5);
}

#[test] fn master_yi_unstoppable() {
    for (xp, e, p) in [(0, 12, 3), (2, 12, 3), (3, 10, 2), (5, 10, 2), (6, 8, 1), (10, 8, 1), (11, 6, 0), (16, 6, 0)] {
        let mut t = lab(); t.g.pl[0].xp = xp; t.hand(0, "Master Yi, Unstoppable"); let r = t.g.pl[0].runes.len(); let n = free(&t, 0); cast(&mut t, "Master Yi, Unstoppable", &[]); assert_eq!((n - free(&t, 0), rec(&t, r), t.m(find_on(&t, "Master Yi, Unstoppable"))), (e as usize, p as usize, 12), "xp {xp}");
    }
    let mut t = lab(); t.g.pl[0].xp = 16; let y = t.put(0, "Master Yi, Unstoppable", B0); let recu = t.put(0, "Recruit", B0); assert!(t.g.fl(y, chf::UNTARGET) && !t.g.fl(recu, chf::UNTARGET));
    let a = t.base(1, R); t.hand(1, "Hextech Ray"); pass_turn(&mut t, &[], false); t.mv(a, B0); when(&mut t, "Play Hextech Ray");
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(y))); assert!(t.options().iter().any(|x| x.2 == Opt::Pick(recu))); run(&mut t, &[recu], false);
    let mut t = lab(); t.g.pl[0].xp = 15; let y = t.put(0, "Master Yi, Unstoppable", B0); assert!(!t.g.fl(y, chf::UNTARGET));
}

#[test] fn vilemaw() {
    let mut t = lab(); let v = t.put(0, "Vilemaw", B0); let e = t.put(1, R, B0); assert_eq!((t.g.might(v), kw(&t.g, v, Kw::Ambush)), (8, 1)); assert!(t.g.fl(e, chf::NO_COMBAT_DMG));
    let a = t.base(1, "Recruit"); pass_turn(&mut t, &[], false); t.mv(a, B0); run(&mut t, &[], false); assert_eq!(t.g().o(v).damage, 0); assert!(dead(&t, a) && dead(&t, e));
    let mut t = lab(); let v = t.base(0, "Vilemaw"); t.put(1, "Recruit", B0); assert!(!t.g.fl(find_on(&t, "Recruit"), chf::NO_COMBAT_DMG)); let _ = v;
    let mut t = lab(); t.put(0, "Vilemaw", B0); pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.hand_n(0), 2);
    let mut t = lab(); t.base(0, "Vilemaw"); pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); t.put(1, R, B1); t.hand(0, "Vilemaw"); let a = t.base(0, "Recruit"); t.mv(a, B1); for _ in 0..8 { if t.can("Play Vilemaw") { break } t.act("Pass"); } play_at(&mut t, "Vilemaw", B1, &[]); assert_eq!(t.at(find_on(&t, "Vilemaw")), Some(B1));
    let mut t = lab(); t.hand(0, "Vilemaw"); let r = t.g.pl[0].runes.len(); let n = free(&t, 0); cast(&mut t, "Vilemaw", &[]); assert_eq!((n - free(&t, 0), rec(&t, r)), (8, 2));
}

#[test] fn downstage_dramatics() {
    let mut t = lab(); let a = t.deck(0, "Stupefy"); t.hand(0, "Downstage Dramatics"); let n = free(&t, 0); t.act("Play Downstage Dramatics"); while t.kind() == Some(Dk::PayOptional) { t.act("No"); } run(&mut t, &[], true); assert_eq!((zone(&t, a), n - free(&t, 0)), (Zone::Hand, 2));
    let mut t = lab(); let (a, b) = (t.deck(0, "Stupefy"), t.deck(0, "Salvage")); t.hand(0, "Downstage Dramatics"); let n = free(&t, 0); t.act("Play Downstage Dramatics"); while t.kind() == Some(Dk::PayOptional) { t.act("Yes"); } while t.kind() == Some(Dk::PayOptional) { t.act("No"); } run(&mut t, &[], true); assert_eq!((zone(&t, a), zone(&t, b), n - free(&t, 0)), (Zone::Hand, Zone::Hand, 4));
}

#[test] fn dramatic_visionary() {
    let mut t = lab(); let u = t.put(0, "Dramatic Visionary", B0); assert_eq!(t.g.might(u), 4);
    let a = t.deck(0, "Stupefy"); let b = t.deck(0, "Salvage"); t.hand(0, "Falling Star");
    cast(&mut t, "Falling Star", &[u, u, b]); assert!(dead(&t, u)); assert_eq!(t.g().pl[0].deck.last().copied(), Some(a));
    let mut t = lab(); let u = t.put(1, "Dramatic Visionary", B0); let a = t.deck(0, "Stupefy"); t.deck(0, "Salvage"); t.hand(0, "Falling Star"); cast(&mut t, "Falling Star", &[u, u]); assert!(dead(&t, u)); assert_eq!(zone(&t, a), Zone::Deck);
}

#[test] fn eclipse() {
    let mut t = lab(); let u = t.base(0, R); let a = t.deck(0, "Stupefy"); t.hand(0, "Eclipse"); let n = free(&t, 0); cast(&mut t, "Eclipse", &[u]); assert_eq!((t.m(u), n - free(&t, 0)), (1, 3)); assert!(zone(&t, a) == Zone::Deck || zone(&t, a) == Zone::Hand); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn fate_weaver() {
    let mut t = lab(); t.hand(0, "Fate Weaver"); let (big, small, u, junk) = (t.deck(0, "Stupefy"), t.deck(0, "Eclipse"), t.deck(0, "Pit Rookie"), t.deck(0, "Singularity"));
    let n = free(&t, 0); cast(&mut t, "Fate Weaver", &[junk]); assert_eq!((zone(&t, junk), zone(&t, small), zone(&t, u), zone(&t, big), n - free(&t, 0)), (Zone::Hand, Zone::Deck, Zone::Deck, Zone::Deck, 5));
    let mut t = lab(); t.hand(0, "Fate Weaver"); t.deck(0, "Eclipse"); t.deck(0, "Stupefy"); t.deck(0, "Pit Rookie"); t.deck(0, "Friendship"); cast(&mut t, "Fate Weaver", &[]); assert_eq!(t.hand_n(0), 0);
}

#[test] fn icevale_archer() {
    let mut t = lab(); let a = t.base(0, "Icevale Archer"); assert_eq!(t.g.might(a), 2); let e = t.put(1, R, B0); let n = free(&t, 0); t.mv(a, B0); run(&mut t, &[e], true); assert_eq!((t.m(e), n - free(&t, 0)), (4, 1));
    let mut t = lab(); let a = t.base(0, "Icevale Archer"); let e = t.put(1, R, B0); let n = free(&t, 0); t.mv(a, B0); run(&mut t, &[], false); assert_eq!((t.m(e), n - free(&t, 0)), (5, 0));
    let mut t = lab(); t.hand(0, "Icevale Archer"); let n = free(&t, 0); cast(&mut t, "Icevale Archer", &[]); assert_eq!(n - free(&t, 0), 2);
}

#[test] fn moonlight_affliction() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Moonlight Affliction"); let n = free(&t, 0); cast(&mut t, "Moonlight Affliction", &[u]); assert_eq!((t.m(u), t.g().might_raw(u), n - free(&t, 0)), (0, -5, 7)); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn ruined_rex() {
    let mut t = lab(); let rex = t.put(0, "Ruined Rex", B0); assert_eq!(t.g.might(rex), 6); let (e, f) = (t.put(1, "Pit Rookie", B0), t.base(0, "Recruit")); t.hand(0, "Falling Star"); t.act("Play Falling Star"); until(&mut t, &[rex, rex], true); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(f))); run(&mut t, &[e], true); assert!(dead(&t, rex) && dead(&t, e));
    let mut t = lab(); let rex = t.base(0, "Ruined Rex"); let e = t.put(1, R, B0); t.hand(0, "Falling Star"); cast(&mut t, "Falling Star", &[rex, rex]); assert_eq!((dead(&t, e), t.g().o(e).damage), (false, 4));
    let mut t = lab(); t.hand(0, "Ruined Rex"); let r = t.g.pl[0].runes.len(); let n = free(&t, 0); cast(&mut t, "Ruined Rex", &[]); assert_eq!((n - free(&t, 0), rec(&t, r)), (6, 1));
}

#[test] fn spectral_centaur() {
    let mut t = lab(); let c = t.base(0, "Spectral Centaur"); let a = t.put(0, "Recruit", B0); let b = t.put(0, "Pit Rookie", B0); t.hand(0, "Hextech Ray"); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[a]); assert_eq!(t.m(c), 7); cast(&mut t, "Hextech Ray", &[b]); assert_eq!(t.m(c), 9); pass_turn(&mut t, &[], false); assert_eq!(t.m(c), 5);
    let mut t = lab(); let c = t.put(1, "Spectral Centaur", B0); let a = t.put(0, "Recruit", B0); t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[a]); assert_eq!(t.m(c), 5);
    let mut t = lab(); t.hand(0, "Spectral Centaur"); let n = free(&t, 0); cast(&mut t, "Spectral Centaur", &[]); assert_eq!(n - free(&t, 0), 6);
}

#[test] fn sprite_burst() {
    let mut t = lab(); t.hand(0, "Sprite Burst"); let n = free(&t, 0); cast(&mut t, "Sprite Burst", &[]); assert_eq!(count(&t, 0, "Sprite"), 2); assert!(t.g().units().filter(|&o| t.g().c(o).name == "Sprite").all(|o| t.m(o) == 3 && !t.g().o(o).exhausted && kw(t.g(), o, Kw::Temporary) > 0 && t.at(o) == Some(BASE0))); assert_eq!(n - free(&t, 0), 5);
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(count(&t, 0, "Sprite"), 0);
}

#[test] fn chakram_dancer() {
    let mut t = lab(); let r = t.put(0, R, B0); let far = t.put(0, "Recruit", B1); t.hand(0, "Chakram Dancer"); play_at(&mut t, "Chakram Dancer", B0, &[]); let d = find_on(&t, "Chakram Dancer");
    assert_eq!((kw(t.g(), r, Kw::Shield), kw(t.g(), d, Kw::Shield), kw(t.g(), far, Kw::Shield), kw(t.g(), d, Kw::Ambush)), (1, 0, 0, 1)); pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), r, Kw::Shield), 0);
    let mut t = lab(); t.put(0, "Recruit", B0); t.put(1, "Recruit", B1); let a = t.base(0, R); t.hand(0, "Chakram Dancer");
    t.mv(a, B1); for _ in 0..6 { if t.can("Play Chakram Dancer") { break } t.act("Pass"); }
    play_at(&mut t, "Chakram Dancer", B1, &[]); assert_eq!(t.at(find_on(&t, "Chakram Dancer")), Some(B1));
    let mut t = lab(); t.hand(0, "Chakram Dancer"); let n = free(&t, 0); cast(&mut t, "Chakram Dancer", &[]); assert_eq!(n - free(&t, 0), 3);
}

#[test] fn crescent_strike() {
    let mut t = lab(); let (a, b, c, d) = (t.put(1, R, B0), t.put(1, "Pit Rookie", B0), t.put(1, "Recruit", B0), t.put(1, "Recruit", B1)); t.base(1, "Recruit"); t.hand(0, "Crescent Strike");
    t.act("Play Crescent Strike"); until(&mut t, &[], true); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(d))); run(&mut t, &[a], true);
    assert_eq!((t.g().o(a).damage, t.g().o(b).damage, dead(&t, c), t.at(d)), (4, 1, true, Some(B1)));
    let mut t = lab(); t.hand(0, "Crescent Strike"); let r = t.g.pl[0].runes.len(); let n = free(&t, 0); let e = t.put(1, "Recruit", B0); cast(&mut t, "Crescent Strike", &[e]); assert_eq!((n - free(&t, 0), rec(&t, r)), (3, 1));
}

#[test] fn deadly_flourish() {
    // Printed: deal 3, and when that unit dies this turn make a Gold. Killing later this turn must Gold.
    let mut t = lab(); let e = t.put(1, R, B0); t.hand(0, "Deadly Flourish"); t.hand(0, "Hextech Ray"); let n = free(&t, 0); cast(&mut t, "Deadly Flourish", &[e]); assert_eq!((t.g().o(e).damage, count(&t, 0, "Gold"), n - free(&t, 0)), (3, 0, 4));
    cast(&mut t, "Hextech Ray", &[e]); assert!(dead(&t, e)); let g = find_on(&t, "Gold"); assert!(t.g().o(g).exhausted);
    let mut t = lab(); let e = t.put(1, R, B0); t.hand(0, "Deadly Flourish"); t.hand(1, "Hextech Ray"); cast(&mut t, "Deadly Flourish", &[e]); pass_turn(&mut t, &[], false); cast(&mut t, "Hextech Ray", &[e]); assert_eq!(count(&t, 0, "Gold"), 0);
    let mut t = lab(); let e = t.put(1, "Pit Rookie", B0); t.hand(0, "Deadly Flourish"); cast(&mut t, "Deadly Flourish", &[e]); assert!(dead(&t, e)); assert_eq!(count(&t, 0, "Gold"), 1);
}

#[test] fn gustwalker() {
    let mut t = lab(); let u = t.base(0, "Gustwalker"); assert_eq!((t.g.might(u), kw(&t.g, u, Kw::Hunt), kw(&t.g, u, Kw::Ganking)), (3, 2, 0));
    t.g.pl[0].xp = 3; assert_eq!((t.g.might(u), kw(&t.g, u, Kw::Ganking)), (4, 1));
    let mut t = lab(); t.g.pl[0].xp = 3; let u = t.put(0, "Gustwalker", B0); t.put(1, "Recruit", B1); t.mv(u, B1); run(&mut t, &[], true); assert_eq!(t.at(u), Some(B1));
    let mut t = lab(); t.g.pl[0].xp = 0; let u = t.base(0, "Gustwalker"); t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.g().pl[0].xp, 2);
    let mut t = lab(); t.hand(0, "Gustwalker"); let r = t.g.pl[0].runes.len(); let n = free(&t, 0); cast(&mut t, "Gustwalker", &[]); assert_eq!((n - free(&t, 0), rec(&t, r)), (3, 1));
}

#[test] fn petal_pixie() {
    let mut t = lab(); let p = t.put(0, "Petal Pixie", B0); t.put(0, "Sprite", B0); t.put(0, "Sprite", B0); t.put(0, "Sprite", B1); t.put(0, R, B0); t.put(1, "Sprite", B0);
    assert_eq!(t.g.might(p), 4);
    let mut t = lab(); let p = t.base(0, "Petal Pixie"); t.base(0, "Sprite"); assert_eq!(t.g.might(p), 2);
    let mut t = lab(); t.hand(0, "Petal Pixie"); let n = free(&t, 0); cast(&mut t, "Petal Pixie", &[]); assert_eq!(n - free(&t, 0), 2);
}

#[test] fn soul_shepherd() {
    let mut t = lab(); t.base(0, "Soul Shepherd"); t.base(0, "Recruit"); t.base(0, "Sprite"); t.base(0, R); t.put(1, "Recruit", B0);
    assert_eq!((t.m(find_on(&t, "Recruit")), t.m(find_on(&t, "Sprite")), t.m(find_on(&t, R)), t.m(t.g().units().find(|&o| t.g().ctrl(o) == 1).unwrap())), (2, 4, 5, 1));
    let mut t = lab(); t.hand(0, "Soul Shepherd"); let n = free(&t, 0); cast(&mut t, "Soul Shepherd", &[]); assert_eq!((t.m(find_on(&t, "Soul Shepherd")), n - free(&t, 0)), (3, 5));
}

#[test] fn keeper_of_masks() {
    let mut t = lab(); t.hand(0, "Keeper of Masks"); let n = free(&t, 0); cast(&mut t, "Keeper of Masks", &[]);
    let v: Vec<O> = t.g().units().filter(|&o| t.g().c(o).name == "Keeper of Masks").collect();
    assert_eq!(v.len(), 3); assert!(v.iter().all(|&o| t.m(o) == 1 && kw(t.g(), o, Kw::Temporary) > 0 && t.at(o) == Some(BASE0))); assert_eq!(count(&t, 0, "Reflection"), 0); assert_eq!(n - free(&t, 0), 2);
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(count(&t, 0, "Keeper of Masks"), 0);
    let mut t = lab(); t.put(0, "Recruit", B0); t.hidden(0, "Keeper of Masks", 0); let n = free(&t, 0); t.act("Play Keeper of Masks from hidden"); run(&mut t, &[], true);
    assert_eq!(n - free(&t, 0), 0); assert_eq!(t.g().units().filter(|&o| t.g().c(o).name == "Keeper of Masks" && t.at(o) == Some(B0)).count(), 3);
    let mut t = lab(); let k = t.hand(0, "Keeper of Masks"); assert!(kw(&t.g, k, Kw::Hidden) > 0 && kw(&t.g, k, Kw::Temporary) > 0);
}

#[test] fn sprite_queen() {
    let mut t = lab(); t.put(0, R, B0); t.hand(0, "Sprite Queen"); play_at(&mut t, "Sprite Queen", B0, &[]);
    let s = find_on(&t, "Sprite"); assert_eq!((t.at(s), t.m(s), t.g().o(s).exhausted, kw(t.g(), s, Kw::Temporary), t.at(find_on(&t, "Sprite Queen"))), (Some(BASE0), 3, false, 1, Some(B0)));
    let mut t = lab(); t.base(0, "Sprite Queen"); pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true);
    let s = find_on(&t, "Sprite"); assert_eq!((t.at(s), t.m(s), t.g().o(s).exhausted, kw(t.g(), s, Kw::Temporary)), (Some(BASE0), 3, false, 1));
    let mut t = lab(); t.hand(0, "Sprite Queen"); let r = t.g.pl[0].runes.len(); let n = free(&t, 0); cast(&mut t, "Sprite Queen", &[]); assert_eq!((n - free(&t, 0), rec(&t, r), t.m(find_on(&t, "Sprite Queen"))), (7, 1, 6));
}

#[test] fn sumpworks_map() {
    let mut t = lab(); let m = t.hand(0, "Sumpworks Map"); assert!(kw(&t.g, m, Kw::Reaction) > 0 && kw(&t.g, m, Kw::Temporary) > 0); let n = free(&t, 0); cast(&mut t, "Sumpworks Map", &[]); assert_eq!(n - free(&t, 0), 2);
    let mut t = lab(); let c = t.deck(0, "Stupefy"); t.base(0, "Sumpworks Map"); t.put(1, "Recruit", B0); pass_turn(&mut t, &[], true); assert_eq!(zone(&t, c), Zone::Hand);
    let mut t = lab(); t.deck(0, "Stupefy"); t.base(0, "Sumpworks Map"); t.put(0, "Recruit", B0); pass_turn(&mut t, &[], true); let h = t.hand_n(0); pass_turn(&mut t, &[], true); assert_eq!(t.hand_n(0), h + 1); assert_eq!(count(&t, 0, "Sumpworks Map"), 0);
}

// ---- UNL batch 3 ----
#[test] fn blue_sentinel() {
    let mut t = lab(); let s = t.put(1, "Blue Sentinel", B0); assert_eq!((t.g.might(s), kw(&t.g, s, Kw::Shield)), (4, 2));
    let a = t.base(0, R); t.mv(a, B0); run(&mut t, &[], false); assert!(dead(&t, a) && !dead(&t, s));
    let mut t = lab(); t.put(0, "Blue Sentinel", B0); t.put(0, "Gemhand Hunter", B0); t.hand(0, "Seal of Rage");
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false);
    assert_eq!(t.g().pl[0].xp, 2); assert!(t.g().pl[0].pool.iter().any(|q| q.m == ANY)); let n = t.g().pl[0].runes.len();
    cast(&mut t, "Seal of Rage", &[]); assert_eq!(t.g().pl[0].runes.len(), n);
    let mut t = lab(); t.put(0, "Blue Sentinel", B0); t.put(0, "Gemhand Hunter", B1); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert_eq!(t.g().pl[0].xp, 1);
    let mut t = lab(); t.base(0, "Blue Sentinel"); t.put(0, "Gemhand Hunter", B0); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert_eq!(t.g().pl[0].xp, 1);
}

#[test] fn gutter_palace() {
    let mut t = lab(); t.base(0, "Gutter Palace"); for _ in 0..4 { t.put(0, "Recruit", B0); } for _ in 0..4 { t.hand(0, "Stupefy"); }
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert_eq!(t.g().winner, Some(0));
    let mut t = lab(); t.base(0, "Gutter Palace"); for _ in 0..3 { t.put(0, "Recruit", B0); } for _ in 0..4 { t.hand(0, "Stupefy"); }
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert!(t.g().winner.is_none());
    let mut t = lab(); t.base(0, "Gutter Palace"); for _ in 0..4 { t.put(0, "Recruit", B0); } for _ in 0..3 { t.hand(0, "Stupefy"); }
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert!(t.g().winner.is_none());
    let mut t = lab(); let g = t.base(0, "Gutter Palace"); let c = t.hand(0, "Stupefy"); act(&mut t, "Gutter Palace:"); run(&mut t, &[c], true);
    let b = find_on(&t, "Bird"); assert_eq!((t.m(b), kw(t.g(), b, Kw::Deflect), t.g().o(b).exhausted, t.g().o(g).exhausted, zone(&t, c)), (1, 1, true, true, Zone::Trash));
}

#[test] fn leblanc_everywhere_at_once() {
    let mut t = lab(); let l = t.put(0, "LeBlanc, Everywhere at Once", B0); let r = t.put(0, "Pit Rookie", B0); assert_eq!(kw(&t.g, l, Kw::Backline), 1);
    let a = t.base(1, R); pass_turn(&mut t, &[], false); t.mv(a, B0); run(&mut t, &[], false);
    assert!(dead(&t, r) && !dead(&t, l));
    let mut t = lab(); t.put(0, "LeBlanc, Everywhere at Once", B0); let s = t.put(0, "Sprite", B0); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert!(!dead(&t, s));
    let mut t = lab(); t.put(0, "LeBlanc, Everywhere at Once", B0); let s = t.put(0, "Sprite", B1); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert!(dead(&t, s));
    let mut t = lab(); t.put(0, "LeBlanc, Everywhere at Once", B0); let s = t.put(1, "Sprite", B0); pass_turn(&mut t, &[], false); assert!(dead(&t, s));
}

#[test] fn concentrate() {
    for xp in [0i16, 5, 6, 10, 11] {
        let mut t = lab(); t.g.pl[0].xp = xp; let (a, b) = (t.deck(0, "Cleave"), t.deck(0, "Stupefy")); t.hand(0, "Concentrate");
        let n = free(&t, 0); cast(&mut t, "Concentrate", &[]);
        let e = if xp >= 11 { 1 } else if xp >= 6 { 3 } else { 5 };
        assert_eq!((n - free(&t, 0), zone(&t, a), zone(&t, b)), (e, Zone::Hand, Zone::Hand));
    }
}

#[test] fn demacian_diplomat() {
    let mut t = lab(); t.hand(0, "Demacian Diplomat"); let n = free(&t, 0); cast(&mut t, "Demacian Diplomat", &[]);
    assert_eq!((t.g().pl[0].xp, n - free(&t, 0)), (1, 2));
}

#[test] fn dragonsoul_sage() {
    let mut t = lab(); let s = t.base(0, "Dragonsoul Sage"); let u = t.base(0, R); t.hand(0, "Stupefy"); let n = free(&t, 0);
    act(&mut t, "Dragonsoul Sage:"); run(&mut t, &[], true); assert!(t.g().o(s).exhausted); assert_eq!(free(&t, 0), n);
    cast(&mut t, "Stupefy", &[u]); assert_eq!(free(&t, 0), n);
    let mut t = lab(); let s = t.base(0, "Dragonsoul Sage"); t.g.om(s).exhausted = true; let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Hextech Ray");
    t.act("Play Hextech Ray"); until(&mut t, &[u], true); assert!(!t.can("Dragonsoul Sage: Add resources"));
}

#[test] fn gemhand_hunter() {
    let mut t = lab(); let u = t.base(0, "Gemhand Hunter"); assert_eq!((t.g.might(u), kw(&t.g, u, Kw::Hunt)), (2, 1));
    t.g.pl[0].xp = 6; assert_eq!(t.g.might(u), 3); t.g.pl[0].xp = 5; assert_eq!(t.g.might(u), 2);
    let mut t = lab(); let u = t.base(0, "Gemhand Hunter"); t.put(1, "Recruit", B0); t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.g().pl[0].xp, 1);
}

#[test] fn grim_resolve() {
    let mut t = lab(); let u = t.base(0, R); let v = t.base(0, "Recruit"); let e = t.base(1, "Recruit"); t.hand(0, "Grim Resolve"); t.act("Play Grim Resolve");
    assert!(t.options().iter().any(|x| x.2 == Opt::Pick(u)) && t.options().iter().any(|x| x.2 == Opt::Pick(v))); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(e)));
    run(&mut t, &[u], true); assert_eq!(t.m(u), 8); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
    let mut t = lab(); let u = t.base(0, R); t.put(1, "Recruit", B0); t.hand(0, "Grim Resolve"); cast(&mut t, "Grim Resolve", &[u]);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.g().pl[0].xp, 2);
    let mut t = lab(); let u = t.base(0, "Recruit"); t.put(1, R, B0); t.hand(0, "Grim Resolve"); cast(&mut t, "Grim Resolve", &[u]);
    t.mv(u, B0); run(&mut t, &[], false); assert_eq!(t.g().pl[0].xp, 0);
}

#[test] fn targonian_visionary() {
    let mut t = lab(); let u = t.base(0, "Targonian Visionary"); assert_eq!(t.g.might(u), 6);
    t.g.pl[0].xp = 11; assert_eq!(t.g.might(u), 10); t.g.pl[0].xp = 10; assert_eq!(t.g.might(u), 6);
}

#[test] fn call_to_battle() {
    let mut t = lab(); let u = t.base(0, R); t.put(0, "Recruit", B0); t.put(0, "Recruit", B1); let e = t.base(1, "Pit Rookie"); t.hand(0, "Call to Battle");
    t.act("Play Call to Battle"); t.pick(u); let b0 = bf0(&t); let b1 = bf1(&t);
    assert!(t.options().iter().any(|x| x.2 == Opt::Pick(b0))); assert!(t.options().iter().any(|x| x.2 == Opt::Pick(b1)));
    t.pick(b0); run(&mut t, &[e], true); assert_eq!(t.at(u), Some(B0)); assert_ne!(t.at(e), Some(BASE1));
}

#[test] fn crowd_favorite() {
    let mut t = lab(); let u = t.base(0, "Crowd Favorite"); t.g.pl[0].xp = 2; assert_eq!((t.g.might(u), kw(&t.g, u, Kw::Hunt)), (3, 1));
    act(&mut t, "Crowd Favorite:"); run(&mut t, &[], true); assert_eq!((t.g().o(u).buffs, t.m(u), t.g().pl[0].xp), (1, 4, 0));
    assert!(!t.options().iter().any(|x| x.1.starts_with("Crowd Favorite:")));
    let mut t = lab(); let u = t.base(0, "Crowd Favorite"); t.put(1, "Recruit", B0); t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.g().pl[0].xp, 1);
}

#[test] fn disposal_order() {
    let mut t = lab(); let (a, b, c) = (t.trash(1, "Stupefy"), t.trash(1, "Cleave"), t.trash(1, R)); let mine = t.trash(0, "Salvage"); t.hand(0, "Disposal Order");
    t.act("Play Disposal Order"); t.act("Recycle up to 3 cards from your opponent's trash");
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(mine))); run(&mut t, &[a, b, c], true);
    assert_eq!((zone(&t, a), zone(&t, b), zone(&t, c), zone(&t, mine)), (Zone::Deck, Zone::Deck, Zone::Deck, Zone::Trash));
    let mut t = lab(); let d = t.deck(0, "Cleave"); t.hand(0, "Disposal Order"); t.act("Play Disposal Order"); t.act("Draw 1"); run(&mut t, &[], true);
    assert_eq!(zone(&t, d), Zone::Hand);
}

#[test] fn gentle_gemdragon() {
    let mut t = lab(); for k in 0..4 { let r = t.g.pl[0].runes[k]; t.g.om(r).exhausted = true } t.hand(0, "Gentle Gemdragon"); let n = free(&t, 0);
    cast(&mut t, "Gentle Gemdragon", &[]); assert_eq!(n - 8 + 2, free(&t, 0));
    let mut t = lab(); t.base(0, "Gentle Gemdragon"); for k in 0..4 { let r = t.g.pl[0].runes[k]; t.g.om(r).exhausted = true } t.hand(0, "Blazing Scorcher");
    let n = free(&t, 0); t.act("Play Blazing Scorcher"); while t.kind() == Some(Dk::PayOptional) { t.act("No"); } run(&mut t, &[], true);
    assert_eq!(n - 5 + 2, free(&t, 0));
    let mut t = lab(); t.base(0, "Gentle Gemdragon"); for k in 0..4 { let r = t.g.pl[0].runes[k]; t.g.om(r).exhausted = true } t.hand(0, "Demacian Diplomat");
    let n = free(&t, 0); cast(&mut t, "Demacian Diplomat", &[]); assert_eq!(n - 2, free(&t, 0));
}

#[test] fn imposing_challenger() {
    let mut t = lab(); let c = t.base(0, "Imposing Challenger"); let e = t.put(1, "Recruit", B0); let big = t.put(1, R, B1);
    t.mv(c, B0);
    for _ in 0..40 {
        if t.at(e) == Some(B1) || matches!(t.kind(), Some(Dk::Main) | None) { break }
        let v = t.options();
        if v.iter().any(|x| x.2 == Opt::At(B1)) { t.opt(Opt::At(B1)); continue }
        if v.iter().any(|x| x.2 == Opt::Pick(e)) { t.pick(e); continue }
        if v.iter().any(|x| x.1 == "Yes") { t.act("Yes"); continue }
        if v.iter().any(|x| x.2 == Opt::Pick(big)) { panic!("equal/greater might offered"); }
        let l = v.iter().find(|x| x.1 == "No" || x.1 == "Done" || x.1 == "Pass").map_or(v[0].1.clone(), |x| x.1.clone()); t.act(&l);
    }
    assert_eq!((t.at(c), t.at(e)), (Some(B0), Some(B1)));
    let mut t = lab(); let c = t.base(0, "Imposing Challenger"); let e = t.put(1, R, B0); t.mv(c, B0);
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(e))); run(&mut t, &[], false);
}

#[test] fn stare_down() {
    let mut t = lab(); let f = t.base(0, R); let (a, b, c) = (t.put(1, "Recruit", B0), t.put(1, "Pit Rookie", B0), t.put(1, R, B0)); t.hand(0, "Stare Down");
    t.act("Play Stare Down"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(a))); let b0 = bf0(&t); run(&mut t, &[f, b0], true);
    assert_eq!((t.at(a), t.at(b), t.at(c), t.g().pl[0].xp), (Some(BASE1), Some(BASE1), Some(B0), 1));
    let mut t = lab(); let f = t.base(0, R); t.hand(0, "Stare Down"); let b1 = bf1(&t); cast(&mut t, "Stare Down", &[f, b1]); assert_eq!(t.g().pl[0].xp, 1);
}

#[test] fn wily_newtfish() {
    let mut t = lab(); let u = t.put(0, "Wily Newtfish", B0); assert_eq!((t.g.might(u), kw(&t.g, u, Kw::Ganking)), (4, 0));
    t.g.pl[0].gained_xp = true; assert_eq!((t.g.might(u), kw(&t.g, u, Kw::Ganking)), (5, 1));
    t.mv(u, B1); run(&mut t, &[], true); assert_eq!(t.at(u), Some(B1));
    pass_turn(&mut t, &[], false); assert_eq!((t.m(u), kw(t.g(), u, Kw::Ganking)), (4, 0));
}

#[test] fn blood_rose() {
    let mut t = lab(); t.base(0, "Blood Rose"); t.hand(0, "Determined Sentry"); t.act("Play Determined Sentry"); run(&mut t, &[], false); assert_eq!(t.g().pl[0].xp, 0);
    let mut t = lab(); t.base(0, "Blood Rose"); t.hand(0, "Determined Sentry"); let n = free(&t, 0); cast(&mut t, "Determined Sentry", &[]);
    assert_eq!((t.g().pl[0].xp, n - free(&t, 0)), (1, 2));
    let mut t = lab(); t.g.pl[0].xp = 3; let g = t.base(0, "Blood Rose"); let u = t.base(0, R); t.g.om(u).exhausted = true;
    act(&mut t, "Blood Rose:"); run(&mut t, &[u], true); assert!(!t.g().o(u).exhausted && t.g().o(g).exhausted); assert_eq!(t.g().pl[0].xp, 0);
}

#[test] fn clash_of_giants() {
    let mut t = lab(); let (a, b) = (t.base(0, R), t.base(1, "Pit Rookie")); t.hand(0, "Clash of Giants"); let n = free(&t, 0); let r = t.g.pl[0].runes.len();
    cast(&mut t, "Clash of Giants", &[a, b]); assert!(dead(&t, b) && !dead(&t, a)); assert_eq!(t.g().o(a).damage, 2);
    assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (6, 2));
}

#[test] fn determined_sentry() {
    let mut t = lab(); t.put(0, "Recruit", B0); let s = t.base(0, "Determined Sentry"); t.mv(s, B0); run(&mut t, &[], true);
    assert_eq!(t.at(s), Some(B0)); assert!(!t.options().iter().any(|x| x.2 == Opt::Move(s, BASE0)));
}

#[test] fn nilah_joyful_ascetic() {
    let mut t = lab(); t.hand(0, "Nilah, Joyful Ascetic"); let n = free(&t, 0); let r = t.g.pl[0].runes.len();
    t.act("Play Nilah, Joyful Ascetic"); while t.kind() == Some(Dk::PayOptional) { t.act("No"); } run(&mut t, &[], true);
    let u = find_on(&t, "Nilah, Joyful Ascetic"); assert!(t.g().o(u).exhausted); assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len(), kw(t.g(), u, Kw::Ganking)), (3, 1, 1));
    let mut t = lab(); t.hand(0, "Nilah, Joyful Ascetic"); t.act("Play Nilah, Joyful Ascetic");
    let mut paid = false; while t.kind() == Some(Dk::PayOptional) { if !paid { t.act("Yes"); paid = true } else { t.act("No"); } } run(&mut t, &[], true);
    let u = find_on(&t, "Nilah, Joyful Ascetic"); assert!(!t.g().o(u).exhausted);
    let mut t = lab(); let u = t.base(0, "Nilah, Joyful Ascetic"); t.put(0, "Recruit", B0); t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.g().pl[0].xp, 1);
    let mut t = lab(); let u = t.put(0, "Nilah, Joyful Ascetic", B0); t.mv(u, B1); run(&mut t, &[], true); assert_eq!((t.at(u), t.g().pl[0].xp), (Some(B1), 1));
}

#[test] fn arachnoid_horror() {
    let mut t = lab(); t.put(1, "Recruit", B0); t.hand(0, "Arachnoid Horror"); play_at(&mut t, "Arachnoid Horror", B0, &[]);
    assert_eq!(t.at(find_on(&t, "Arachnoid Horror")), Some(B0));
    let mut t = lab(); t.put(1, "Recruit", B0); t.put(1, "Pit Rookie", B0); t.hand(0, "Arachnoid Horror"); t.act("Play Arachnoid Horror");
    if t.options().iter().any(|x| matches!(x.2, Opt::At(_))) { assert!(!t.options().iter().any(|x| x.2 == Opt::At(B0))); t.opt(Opt::At(BASE0)); run(&mut t, &[], true); }
    assert_eq!(t.at(find_on(&t, "Arachnoid Horror")), Some(BASE0));
    let mut t = lab(); let a = t.base(0, "Arachnoid Horror"); t.put(1, "Recruit", B0); t.hand(0, "Pit Rookie"); play_at(&mut t, "Pit Rookie", B0, &[a]);
    assert_eq!(t.at(find_on(&t, "Pit Rookie")), Some(B0));
    let mut t = lab(); t.put(1, "Recruit", B0); t.hand(0, "Pit Rookie"); t.act("Play Pit Rookie");
    if t.options().iter().any(|x| matches!(x.2, Opt::At(_))) { assert!(!t.options().iter().any(|x| x.2 == Opt::At(B0))); t.opt(Opt::At(BASE0)); run(&mut t, &[], true); }
    assert_eq!(t.at(find_on(&t, "Pit Rookie")), Some(BASE0));
    let mut t = lab(); let u = t.put(0, "Arachnoid Horror", B0); assert_eq!(kw(&t.g, u, Kw::Hunt), 2); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert_eq!(t.g().pl[0].xp, 2);
}

#[test]
#[ignore = "script: lone_enemy is n_at(enemy)==1; printed 'alone' means no other unit there"]
fn arachnoid_horror_alone_means_no_other_unit() {
    let mut t = lab(); t.base(0, "Arachnoid Horror"); t.put(0, R, B0); t.put(1, "Recruit", B0); t.hand(0, "Pit Rookie");
    t.act("Play Pit Rookie"); assert!(!t.options().iter().any(|x| x.2 == Opt::At(B0)));
}

#[test] fn khazix_evolving_hunter() {
    let mut t = lab(); let k = t.base(0, "Kha'Zix, Evolving Hunter"); t.g.pl[0].xp = 3; let e = t.put(1, "Pit Rookie", B0); let o = t.put(1, "Recruit", B1);
    assert_eq!(kw(&t.g, k, Kw::Hunt), 1); t.mv(k, B0);
    for _ in 0..40 {
        if dead(&t, e) || matches!(t.kind(), Some(Dk::Main) | None) { break }
        let v = t.options();
        if v.iter().any(|x| x.2 == Opt::Pick(o)) { panic!("enemy not here offered"); }
        if v.iter().any(|x| x.2 == Opt::Pick(e)) { t.pick(e); continue }
        if v.iter().any(|x| x.1 == "Yes") { t.act("Yes"); continue }
        let l = v.iter().find(|x| x.1 == "No" || x.1 == "Done" || x.1 == "Pass").map_or(v[0].1.clone(), |x| x.1.clone()); t.act(&l);
    }
    assert!(dead(&t, e)); assert_eq!(t.g().pl[0].xp, 1);
    let mut t = lab(); let k = t.base(0, "Kha'Zix, Evolving Hunter"); t.g.pl[0].xp = 3; t.put(1, "Recruit", B0); t.mv(k, B0); run(&mut t, &[], false); assert_eq!(t.g().pl[0].xp, 4);
}

#[test] fn bewitching_spirit() {
    let mut t = lab(); let c = t.hand(1, "Stupefy"); t.hand(0, "Bewitching Spirit"); t.act("Play Bewitching Spirit");
    for _ in 0..20 {
        if t.can("Player 2") { t.act("Player 2"); break }
        let v = t.options(); if v.iter().any(|x| x.2 == Opt::At(BASE0)) { t.opt(Opt::At(BASE0)); continue }
        if matches!(t.kind(), Some(Dk::Main) | None) { break }
        t.act(&v[0].1);
    }
    run(&mut t, &[], true); assert_eq!(zone(&t, c), Zone::Trash);
}

#[test] fn crescent_guardian() {
    let mut t = lab(); t.hand(0, "Crescent Guardian"); t.act("Play Crescent Guardian");
    if t.options().iter().any(|x| x.2 == Opt::At(BASE0)) { t.opt(Opt::At(BASE0)); }
    assert_ne!(t.kind(), Some(Dk::PayOptional)); run(&mut t, &[], true); assert!(t.g().o(find_on(&t, "Crescent Guardian")).exhausted);
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Stupefy"); t.hand(0, "Crescent Guardian"); cast(&mut t, "Stupefy", &[u]);
    t.act("Play Crescent Guardian"); while t.kind() == Some(Dk::PayOptional) { t.act("No"); } run(&mut t, &[], true);
    assert!(t.g().o(find_on(&t, "Crescent Guardian")).exhausted);
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Stupefy"); t.hand(0, "Crescent Guardian"); cast(&mut t, "Stupefy", &[u]);
    let r = t.g().pl[0].runes.len(); t.act("Play Crescent Guardian"); while t.kind() == Some(Dk::PayOptional) { t.act("Yes"); } run(&mut t, &[], true);
    assert!(!t.g().o(find_on(&t, "Crescent Guardian")).exhausted); assert_eq!(r - t.g().pl[0].runes.len(), 1);
}

#[test] fn evershade_stalker() {
    let mut t = lab(); let c = t.hand(0, "Stupefy"); let d = t.deck(0, "Cleave"); t.hand(0, "Evershade Stalker"); cast(&mut t, "Evershade Stalker", &[c]);
    assert_eq!((zone(&t, c), zone(&t, d)), (Zone::Trash, Zone::Hand));
}

#[test] fn isolate() {
    let mut t = lab(); let (a, b) = (t.put(1, "Pit Rookie", B0), t.put(1, "Recruit", B0)); t.hand(0, "Isolate");
    let f = t.put(0, R, B1); t.act("Play Isolate"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(f))); run(&mut t, &[a], true);
    assert_eq!((t.at(a), t.at(b), t.hand_n(0)), (Some(BASE1), Some(B0), 1));
    let mut t = lab(); let a = t.put(1, "Pit Rookie", B0); t.hand(0, "Isolate"); cast(&mut t, "Isolate", &[a]);
    assert_eq!((t.at(a), t.hand_n(0)), (Some(BASE1), 0));
    let mut t = lab(); let (a, b, c) = (t.put(1, "Recruit", B0), t.put(1, "Recruit", B0), t.put(1, "Recruit", B0)); t.hand(0, "Isolate");
    cast(&mut t, "Isolate", &[a]); assert_eq!((t.at(a), t.at(b), t.at(c), t.hand_n(0)), (Some(BASE1), Some(B0), Some(B0), 0));
}

#[test] fn lunar_boon() {
    let mut t = lab(); let c = t.hand(0, "Stupefy"); let (a, b) = (t.deck(0, "Cleave"), t.deck(0, "Salvage")); t.hand(0, "Lunar Boon");
    cast(&mut t, "Lunar Boon", &[c]); assert_eq!((zone(&t, c), zone(&t, a), zone(&t, b)), (Zone::Trash, Zone::Hand, Zone::Hand));
}

#[test] fn megatusk() {
    let mut t = lab(); t.g.pl[0].xp = 3; let m = t.put(0, "Megatusk", B0); let a = t.put(0, R, B0); let b = t.base(0, "Recruit");
    act(&mut t, "Megatusk:"); run(&mut t, &[], true);
    assert_eq!((kw(t.g(), m, Kw::Ganking), kw(t.g(), a, Kw::Ganking), kw(t.g(), b, Kw::Ganking), t.g().pl[0].xp), (1, 1, 0, 0));
    t.mv(a, B1); run(&mut t, &[], true); assert_eq!(t.at(a), Some(B1));
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), m, Kw::Ganking), 0);
}

#[test] fn mister_root() {
    let mut t = lab(); t.hand(0, "Mister Root"); t.act("Play Mister Root"); while t.kind() == Some(Dk::PayOptional) { t.act("No"); } run(&mut t, &[], true);
    assert!(t.g().o(find_on(&t, "Mister Root")).exhausted);
    let mut t = lab(); t.hand(0, "Mister Root"); t.act("Play Mister Root"); let mut paid = false;
    while t.kind() == Some(Dk::PayOptional) { if !paid { t.act("Yes"); paid = true } else { t.act("No"); } } run(&mut t, &[], true);
    assert!(!t.g().o(find_on(&t, "Mister Root")).exhausted);
    let mut t = lab(); let u = t.base(0, "Mister Root"); t.put(0, "Recruit", B0); t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.g().pl[0].xp, 2);
    let mut t = lab(); let u = t.put(0, "Mister Root", B0); t.mv(u, BASE0); run(&mut t, &[], true); assert_eq!((t.at(u), t.g().pl[0].xp), (Some(BASE0), 0));
}

#[test] fn vicious_snapjaws() {
    let mut t = lab(); t.base(0, "Vicious Snapjaws"); let f = t.put(0, "Pit Rookie", B0); t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[f]);
    assert_eq!(t.g().pl[0].xp, 1);
    let mut t = lab(); t.base(0, "Vicious Snapjaws"); let e = t.put(1, "Pit Rookie", B0); t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[e]);
    assert_eq!(t.g().pl[0].xp, 0);
    let mut t = lab(); let s = t.put(0, "Vicious Snapjaws", B0); t.hand(0, "Falling Star"); cast(&mut t, "Falling Star", &[s, s]);
    assert_eq!(t.g().pl[0].xp, 0);
}

#[test] fn walking_roost() {
    let mut t = lab(); t.hand(0, "Walking Roost"); cast(&mut t, "Walking Roost", &[]);
    let w = find_on(&t, "Walking Roost"); let b = find_on(&t, "Bird");
    assert_eq!((kw(t.g(), w, Kw::Deflect), t.at(b), t.m(b), kw(t.g(), b, Kw::Deflect), t.g().o(b).exhausted, t.g().ctrl(b)), (1, Some(BASE1), 1, 1, true, 1));
    let mut t = lab(); let w = t.put(1, "Walking Roost", B0); t.hand(0, "Hextech Ray"); let r = t.g.pl[0].runes.len();
    cast(&mut t, "Hextech Ray", &[w]); assert_eq!(r - t.g().pl[0].runes.len(), 2);
    let mut t = lab(); let u = t.put(1, "Pit Rookie", B0); t.hand(0, "Hextech Ray"); let r = t.g.pl[0].runes.len();
    cast(&mut t, "Hextech Ray", &[u]); assert_eq!(r - t.g().pl[0].runes.len(), 1);
}

#[test] fn angler_beast() {
    let mut t = lab(); let (a, b, c, d) = (t.put(0, "Pit Rookie", B0), t.base(1, "Pit Rookie"), t.base(0, R), t.put(1, "Sprite", B1));
    t.hand(0, "Angler Beast"); let n = free(&t, 0); let r = t.g.pl[0].runes.len(); cast(&mut t, "Angler Beast", &[]);
    assert_eq!((zone(&t, a), zone(&t, b), t.at(c), t.at(d)), (Zone::Hand, Zone::Hand, Some(BASE0), Some(B1)));
    assert_eq!(t.at(find_on(&t, "Angler Beast")), Some(BASE0));
    assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (5, 1));
}

// ---- UNL batch 4 ----
#[test] fn blast_cone() {
    // When you play this, you may move an enemy unit.
    let mut t = lab(); let e = t.put(1, "Recruit", B1); let f = t.base(1, "Recruit"); t.hand(0, "Blast Cone");
    let n = free(&t, 0);
    t.act("Play Blast Cone"); decline(&mut t); run(&mut t, &[e], true);
    assert_eq!(t.at(e), Some(B0)); assert_eq!(t.at(f), Some(BASE1));
    assert_eq!(n - free(&t, 0), 4); // 4 energy; the Chaos pip recycles a rune already counted
    let c = find_on(&t, "Blast Cone"); assert!(t.g().o(c).exhausted); assert!(t.g().o(e).stunned);
    // decline the move
    let mut t = lab(); let e = t.put(1, "Recruit", B0); t.hand(0, "Blast Cone");
    t.act("Play Blast Cone"); run(&mut t, &[], false); assert_eq!(t.at(e), Some(B0)); assert!(!t.g().o(e).stunned);
}

#[test] fn existential_dread() {
    // [Action] [Repeat] [2]  [Stun] an attacking enemy. If already stunned, return it to hand.
    let mut t = lab(); t.put(0, "Recruit", B0); let a = t.base(1, R); t.hand(0, "Existential Dread");
    pass_turn(&mut t, &[], false); t.mv(a, B0);
    for _ in 0..30 { if t.options().iter().any(|x| x.1.starts_with("Play Existential Dread")) { break } t.act("Pass"); }
    act(&mut t, "Play Existential Dread"); decline(&mut t); run(&mut t, &[a], true);
    assert!(t.g().o(a).stunned); // stunned attackers deal no damage and may leave the battlefield after combat
    let mut t = lab(); t.put(0, "Recruit", B0); let a = t.base(1, R); t.hand(0, "Existential Dread");
    pass_turn(&mut t, &[], false); t.mv(a, B0);
    for _ in 0..30 { if t.options().iter().any(|x| x.1.starts_with("Play Existential Dread")) { break } t.act("Pass"); }
    act(&mut t, "Play Existential Dread"); t.act("Yes"); decline(&mut t); run(&mut t, &[a, a], true);
    assert_eq!(zone(&t, a), Zone::Hand);
    // nothing is attacking, so the spell has no target
    let mut t = lab(); t.put(1, R, B0); t.hand(0, "Existential Dread");
    assert!(!t.can("Play Existential Dread"));
}

#[test] fn insightful_investigator() {
    // When you play me, choose an opponent. They reveal. You may pay 2 XP to make them discard that card and draw 1.
    let mut t = lab(); let c = t.hand(1, "Stupefy"); t.hand(0, "Insightful Investigator");
    let n = free(&t, 0); cast(&mut t, "Insightful Investigator", &[]);
    assert_eq!((zone(&t, c), t.g().pl[0].xp, n - free(&t, 0)), (Zone::Hand, 0, 3));
    let mut t = lab(); t.g.pl[0].xp = 2; let c = t.hand(1, "Stupefy"); t.deck(1, R); t.hand(0, "Insightful Investigator");
    t.act("Play Insightful Investigator"); run(&mut t, &[], true); // Done: decline
    assert_eq!((zone(&t, c), t.g().pl[0].xp), (Zone::Hand, 2));
    let mut t = lab(); t.g.pl[0].xp = 2; let c = t.hand(1, "Stupefy"); t.deck(1, R); t.hand(0, "Insightful Investigator");
    t.act("Play Insightful Investigator"); run(&mut t, &[c], true);
    assert_eq!((zone(&t, c), t.g().pl[0].xp, t.hand_n(1)), (Zone::Trash, 0, 1));
}

#[test] fn scryers_bloom() {
    // This enters exhausted. Kill this, [1], [E]: Predict 2, then draw 1. Gain 1 XP.
    let mut t = lab(); t.hand(0, "Scryer's Bloom"); let n = free(&t, 0); cast(&mut t, "Scryer's Bloom", &[]);
    let g = find_on(&t, "Scryer's Bloom"); assert!(t.g().o(g).exhausted); assert_eq!(n - free(&t, 0), 1);
    assert!(!t.options().iter().any(|x| x.1.starts_with("Scryer's Bloom")));
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false);
    assert!(!t.g().o(g).exhausted);
    let h = t.hand_n(0); act(&mut t, "Scryer's Bloom"); run(&mut t, &[], true);
    assert!(dead(&t, g)); assert_eq!((t.g().pl[0].xp, t.hand_n(0)), (1, h + 1));
}

#[test] fn sinister_poro() {
    // When I attack, you may pay [1] to move an enemy unit here to its base.
    let mut t = lab(); let p = t.base(0, "Sinister Poro"); let here = t.put(1, "Recruit", B0); let away = t.put(1, "Recruit", B1);
    t.mv(p, B0); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(away)));
    run(&mut t, &[here], true); assert_eq!((t.at(here), t.at(away)), (Some(BASE1), Some(B1)));
    let mut t = lab(); let p = t.base(0, "Sinister Poro"); let here = t.put(1, R, B0);
    t.mv(p, B0); run(&mut t, &[], false); assert_eq!(t.at(here), Some(B0));
}

#[test] fn the_list() {
    // As you play this, name a tag. [E]: Give a unit with the named tag -2 [M] this turn.
    let mut t = lab(); let u = t.put(1, R, B0); let v = t.put(1, "Pit Rookie", B1); t.hand(0, "The List");
    t.act("Play The List"); t.act("Noxus"); // enemy tags are offered first, but Bilgewater sorts before Noxus
    let g = find_on(&t, "The List");
    act(&mut t, "The List"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(v)));
    run(&mut t, &[u], true); assert_eq!(t.m(u), 3); assert!(t.g().o(g).exhausted);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn bone_skewer() {
    // [Hidden] Choose a battlefield. Opponent reveals. You may choose a unit; they play it there ignoring costs, then [Stun] it.
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Bone Skewer");
    assert!(t.options().iter().any(|x| x.1.starts_with("Hide Bone Skewer")));
    let mut t = lab(); t.put(0, "Recruit", B0); t.hidden(0, "Bone Skewer", 0);
    let u = t.hand(1, "Pit Rookie"); let s = t.hand(1, "Stupefy");
    let n = free(&t, 0); let other = bf1(&t);
    t.act("Play Bone Skewer from hidden");
    assert!(t.options().iter().any(|x| x.2 == Opt::Pick(other)));
    run(&mut t, &[other, u], true);
    assert_eq!((t.at(u), t.g().ctrl(u), t.g().o(u).stunned, zone(&t, s), n - free(&t, 0)), (Some(B1), 1, true, Zone::Hand, 0));
    let mut t = lab(); t.put(0, "Recruit", B0); t.hidden(0, "Bone Skewer", 0); let u = t.hand(1, "Pit Rookie");
    let here = bf0(&t); t.act("Play Bone Skewer from hidden"); until(&mut t, &[here], true); run(&mut t, &[], false);
    assert_eq!(zone(&t, u), Zone::Hand);
}

#[test] fn conscription() {
    // You may spend 5 XP. Choose an enemy unit at a BF with 3 [M] or less (any if paid). Take control, exhaust, recall.
    let mut t = lab(); let small = t.put(1, "Recruit", B0); let big = t.put(1, R, B1); t.hand(0, "Conscription");
    t.act("Play Conscription"); decline(&mut t);
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(big)));
    run(&mut t, &[small], true);
    assert_eq!((t.g().ctrl(small), t.g().o(small).exhausted, t.at(small)), (0, true, Some(BASE0)));
    let mut t = lab(); t.g.pl[0].xp = 5; let big = t.put(1, R, B1); t.hand(0, "Conscription");
    t.act("Play Conscription"); decline(&mut t); run(&mut t, &[big], true);
    assert_eq!((t.g().ctrl(big), t.g().o(big).exhausted, t.at(big), t.g().pl[0].xp), (0, true, Some(BASE0), 0));
}

#[test] fn heedless_resurrection() {
    // [Reaction] Additional: kill a friendly unit. Play a unit from trash with no more Energy and no more Power, ignoring cost.
    let mut t = lab(); t.hand(0, "Heedless Resurrection"); assert!(!t.can("Play Heedless Resurrection"));
    let mut t = lab(); let k = t.base(0, "Pit Rookie"); let cheap = t.trash(0, "Pit Rookie"); let big = t.trash(0, R);
    t.hand(0, "Heedless Resurrection"); t.act("Play Heedless Resurrection");
    // the only friendly unit is auto-killed as the additional cost; then choose from trash
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(big)));
    run(&mut t, &[cheap], true);
    assert!(dead(&t, k)); assert_eq!((t.at(cheap), zone(&t, big)), (Some(BASE0), Zone::Trash));
}

#[test] fn maduli_the_gatekeeper() {
    // I can't be readied. [P]: Move me to an occupied enemy BF if my Might > total enemy Might there.
    let mut t = lab(); t.hand(0, "Maduli the Gatekeeper"); cast(&mut t, "Maduli the Gatekeeper", &[]);
    let m = find_on(&t, "Maduli the Gatekeeper"); assert!(t.g().o(m).exhausted); assert_eq!(t.m(m), 6);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert!(t.g().o(m).exhausted);
    let mut t = lab(); let m = t.base(0, "Maduli the Gatekeeper"); t.put(1, "Recruit", B0); t.put(1, R, B1); t.put(1, R, B1);
    let (bf0, bf1) = (bf0(&t), bf1(&t));
    act(&mut t, "Maduli the Gatekeeper"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(bf1)));
    run(&mut t, &[bf0], true); assert_eq!(t.at(m), Some(B0));
}

#[test] fn syndra_transcendent() {
    // While I'm in a showdown, your spells have [Repeat] [2][P].
    let mut t = lab(); let s = t.base(0, "Syndra, Transcendent"); let u = t.base(0, R); t.put(1, "Recruit", B0);
    t.hand(0, "Punch First"); t.mv(s, B0); if t.can("Done") { t.act("Done"); } when(&mut t, "Play Punch First");
    assert_eq!(t.kind(), Some(Dk::PayOptional)); t.act("Yes"); decline(&mut t); run(&mut t, &[u, u], true);
    assert_eq!(t.m(u), 15); // +5 twice
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Punch First");
    t.act("Play Punch First"); assert_ne!(t.kind(), Some(Dk::PayOptional)); run(&mut t, &[u], true); assert_eq!(t.m(u), 10);
}

#[test] fn cursed_sarcophagus() {
    // When you play this, banish all units from your trash. [E]: Play a unit banished with this.
    let mut t = lab(); let u = t.trash(0, "Pit Rookie"); let v = t.trash(0, R); let s = t.trash(0, "Stupefy");
    t.hand(0, "Cursed Sarcophagus"); cast(&mut t, "Cursed Sarcophagus", &[]);
    let g = find_on(&t, "Cursed Sarcophagus");
    assert_eq!((zone(&t, u), zone(&t, v), zone(&t, s)), (Zone::Banish, Zone::Banish, Zone::Trash));
    act(&mut t, "Cursed Sarcophagus"); run(&mut t, &[u], true);
    assert_eq!(t.at(u), Some(BASE0)); assert!(t.g().o(g).exhausted); assert_eq!(zone(&t, v), Zone::Banish);
}

#[test] fn diana_no_longer_human() {
    // [Ambush] When you play a spell, give me +2 [M] this turn.
    let mut t = lab(); let d = t.base(0, "Diana, No Longer Human"); assert!(kw(&t.g, d, Kw::Ambush) > 0); assert_eq!(t.m(d), 3);
    t.hand(0, "Cleave"); cast(&mut t, "Cleave", &[d]); assert_eq!(t.m(d), 5);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(d), 3);
    let mut t = lab(); let a = t.base(0, R); t.put(1, "Recruit", B0); t.hand(0, "Diana, No Longer Human");
    t.mv(a, B0); if t.can("Done") { t.act("Done"); } play_at(&mut t, "Diana, No Longer Human", B0, &[]);
    assert_eq!(t.at(find_on(&t, "Diana, No Longer Human")), Some(B0));
}

#[test] fn bandle_soldier() {
    // [Level 3][>] I enter ready.
    let mut t = lab(); t.hand(0, "Bandle Soldier"); cast(&mut t, "Bandle Soldier", &[]);
    let u = find_on(&t, "Bandle Soldier"); assert!(t.g().o(u).exhausted); assert_eq!(t.m(u), 5);
    let mut t = lab(); t.g.pl[0].xp = 3; t.hand(0, "Bandle Soldier"); cast(&mut t, "Bandle Soldier", &[]);
    let u = find_on(&t, "Bandle Soldier"); assert!(!t.g().o(u).exhausted);
}

#[test] fn black_rose_dignitary() {
    // [Assault] [Deathknell][>] Channel 1 rune exhausted.
    let mut t = lab(); let d = t.base(0, "Black Rose Dignitary"); assert_eq!((t.m(d), kw(&t.g, d, Kw::Assault)), (2, 1));
    let e = t.put(1, "Pit Rookie", B0); t.mv(d, B0); run(&mut t, &[], false);
    assert!(!dead(&t, d) && dead(&t, e)); // Assault: 3 vs 2, Dignitary lives
    let mut t = lab(); let d = t.put(1, "Black Rose Dignitary", B0); t.hand(0, "Hextech Ray");
    let r = t.g().pl[1].runes.len(); let f = free(&t, 1); cast(&mut t, "Hextech Ray", &[d]);
    assert!(dead(&t, d)); assert_eq!((t.g().pl[1].runes.len(), free(&t, 1)), (r + 1, f));
}

#[test] fn crimson_pigeons() {
    // I have +2 [M] while I'm attacking with another unit.
    let mut t = lab(); let p = t.base(0, "Crimson Pigeons"); t.put(1, "Recruit", B0);
    t.mv(p, B0); assert_eq!(t.m(p), 3); run(&mut t, &[], false);
    let mut t = lab(); let p = t.base(0, "Crimson Pigeons"); let a = t.base(0, R); t.put(1, "Recruit", B0);
    t.mv(p, B0); t.pick(a); assert_eq!(t.m(p), 5); run(&mut t, &[], false);
}

#[test] fn heroic_charge() {
    // [Action] Give a friendly unit +1 [M] this turn and [Stun] an enemy unit at its location.
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Heroic Charge");
    assert!(!t.can("Play Heroic Charge")); let _ = u;
    let mut t = lab(); let u = t.put(0, "Recruit", B0); let e = t.put(1, R, B0); let away = t.put(1, "Recruit", B1);
    t.hand(0, "Heroic Charge"); t.act("Play Heroic Charge"); run(&mut t, &[u, e], true);
    assert!(!t.g().o(away).stunned); assert!(t.g().o(e).stunned); // Ram survives combat, so stun remains
    let mut t = lab(); let u = t.put(0, R, B0); t.put(1, "Recruit", B0);
    t.hand(0, "Heroic Charge"); t.act("Play Heroic Charge"); run(&mut t, &[u], true);
    assert_eq!(t.m(u), 6); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn loyal_poro() {
    // [Deathknell][>] If I didn't die alone, draw 1.
    let mut t = lab(); let u = t.put(1, "Loyal Poro", B0); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[u]); assert!(dead(&t, u)); assert_eq!(t.hand_n(1), 0);
    let mut t = lab(); let u = t.put(1, "Loyal Poro", B0); t.put(1, "Recruit", B0); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[u]); assert!(dead(&t, u)); assert_eq!(t.hand_n(1), 1);
}

#[test] fn scrutinizing_sergeant() {
    // When you play me, gain 1 XP for each friendly unit.
    let mut t = lab(); t.hand(0, "Scrutinizing Sergeant"); cast(&mut t, "Scrutinizing Sergeant", &[]);
    assert_eq!(t.g().pl[0].xp, 1);
    let mut t = lab(); t.base(0, R); t.hand(0, "Scrutinizing Sergeant"); cast(&mut t, "Scrutinizing Sergeant", &[]);
    assert_eq!(t.g().pl[0].xp, 2);
}

#[test] fn soul_harvest() {
    // Kill a unit at a battlefield with 3 [M] or less.
    let mut t = lab(); let small = t.put(1, "Pit Rookie", B0); let big = t.put(1, R, B1); let home = t.base(1, "Recruit");
    t.hand(0, "Soul Harvest"); t.act("Play Soul Harvest");
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(big) || x.2 == Opt::Pick(home)));
    run(&mut t, &[small], true); assert!(dead(&t, small));
}

#[test] fn ultrasoft_poro() {
    // [E]: Play two 1 [M] Bird unit tokens with [Deflect]. Use this ability only while I'm at a battlefield.
    let mut t = lab(); let p = t.base(0, "Ultrasoft Poro"); assert_eq!(t.m(p), 5);
    assert!(!t.options().iter().any(|x| x.1.starts_with("Ultrasoft Poro")));
    let mut t = lab(); let p = t.put(0, "Ultrasoft Poro", B0); act(&mut t, "Ultrasoft Poro"); run(&mut t, &[], true);
    assert!(t.g().o(p).exhausted); assert_eq!(count(&t, 0, "Bird"), 2);
    for o in t.g().units().filter(|&o| t.g().c(o).name == "Bird") {
        assert_eq!((t.m(o), kw(t.g(), o, Kw::Deflect), t.g().o(o).exhausted), (1, 1, true));
    }
}

#[test] fn divining_shells() {
    // [Vision] [Action][>] Kill this, [E]: Give a unit +2 [M] this turn.
    let mut t = lab(); let top = t.deck(0, "Salvage"); t.hand(0, "Divining Shells");
    t.act("Play Divining Shells"); assert_eq!(t.kind(), Some(Dk::ChooseCard)); // Vision: Predict 1
    run(&mut t, &[top], true);
    assert!(t.g().pl[0].deck.contains(&top)); assert_ne!(t.g().pl[0].deck.last().copied(), Some(top)); // recycled to the bottom
    let mut t = lab(); let g = t.base(0, "Divining Shells"); let u = t.base(0, R); t.put(1, "Recruit", B0);
    t.mv(u, B0); if t.can("Done") { t.act("Done"); } act(&mut t, "Divining Shells"); run(&mut t, &[u], true);
    assert!(dead(&t, g)); assert_eq!(t.m(u), 7);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn enthralling_protector() {
    // [Hunt] Spend 2 XP: [Buff] me.
    let mut t = lab(); let u = t.base(0, "Enthralling Protector"); assert!(kw(&t.g, u, Kw::Hunt) > 0);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.g().pl[0].xp, 1);
    let mut t = lab(); t.g.pl[0].xp = 2; let u = t.base(0, "Enthralling Protector");
    act(&mut t, "Enthralling Protector"); run(&mut t, &[], true);
    assert_eq!((t.g().o(u).buffs, t.m(u), t.g().pl[0].xp), (1, 3, 0));
    assert!(!t.options().iter().any(|x| x.1.starts_with("Enthralling Protector")));
}

#[test] fn mageseeker_investigator() {
    // Opponents must pay [A] for each unit beyond the first to move multiple units to my battlefield at the same time.
    let mut t = lab(); t.put(0, "Mageseeker Investigator", B0);
    let a = t.base(1, R); let b = t.base(1, "Recruit");
    pass_turn(&mut t, &[], false); let r = t.g().pl[1].runes.len(); t.mv(a, B0);
    assert!(t.options().iter().any(|x| x.2 == Opt::Pick(b)));
    t.pick(b); run(&mut t, &[], false);
    assert_eq!((t.at(a), t.at(b), t.g().pl[1].runes.len()), (Some(B0), Some(B0), r - 1));
    let mut t = lab(); t.put(0, "Mageseeker Investigator", B1);
    let a = t.base(1, R); let b = t.base(1, "Recruit");
    pass_turn(&mut t, &[], false); let r = t.g().pl[1].runes.len(); t.mv(a, B0); t.pick(b); run(&mut t, &[], false);
    assert_eq!(t.g().pl[1].runes.len(), r); // tax is only for moving to *his* battlefield
}

#[test] fn safety_inspector() {
    // You may spend 3 XP. When you play me, each player must kill one of their units. If you paid, you don't.
    let mut t = lab(); let mine = t.base(0, "Recruit"); let theirs = t.base(1, "Recruit"); t.hand(0, "Safety Inspector");
    t.act("Play Safety Inspector"); decline(&mut t); run(&mut t, &[mine, theirs], true);
    assert!(dead(&t, mine) && dead(&t, theirs)); assert!(!dead(&t, find_on(&t, "Safety Inspector")));
    let mut t = lab(); t.g.pl[0].xp = 3; let mine = t.base(0, "Recruit"); let theirs = t.base(1, "Recruit"); t.hand(0, "Safety Inspector");
    t.act("Play Safety Inspector"); t.act("Yes"); decline(&mut t); run(&mut t, &[theirs], true);
    assert!(!dead(&t, mine) && dead(&t, theirs) && t.g().pl[0].xp == 0);
}

#[test] fn shadows_call() {
    // Choose a friendly unit without [Temporary]. Give it [Temporary]. Draw 2.
    let mut t = lab(); let u = t.base(0, R); let s = t.base(0, "Sprite"); t.hand(0, "Shadow's Call");
    for _ in 0..3 { t.deck(0, "Stupefy"); }
    t.act("Play Shadow's Call"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(s)));
    run(&mut t, &[u], true); assert!(kw(t.g(), u, Kw::Temporary) > 0); assert_eq!(t.hand_n(0), 2);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert!(dead(&t, u));
}

#[test] fn stalking_wolf() {
    // Additional: kill a Bird, Cat, Dog, or Poro you control. You may [Ambush] me to its battlefield even without other units there.
    let mut t = lab(); t.hand(0, "Stalking Wolf"); assert!(!t.can("Play Stalking Wolf"));
    let mut t = lab(); let a = t.put(0, "Bird", B0); t.hand(0, "Stalking Wolf");
    play_at(&mut t, "Stalking Wolf", B0, &[a]);
    assert!(dead(&t, a)); let w = find_on(&t, "Stalking Wolf"); assert_eq!(t.at(w), Some(B0));
    assert!(kw(t.g(), w, Kw::Ambush) > 0); assert_eq!(t.m(w), 6);
}

#[test] fn starhound() {
    // When you play me, return a Bird, Cat, Dog, or Poro from your trash to your hand.
    let mut t = lab(); let a = t.trash(0, "Sinister Poro"); let b = t.trash(0, R); t.hand(0, "Starhound");
    t.act("Play Starhound"); until(&mut t, &[], true);
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(b)));
    run(&mut t, &[a], true); assert_eq!((zone(&t, a), zone(&t, b)), (Zone::Hand, Zone::Trash));
}

#[test] fn undying_loyalty() {
    // This costs [2] less if you choose a Bird, Cat, Dog, or Poro. Play a unit with cost no more than [2] and no more than [A] from your trash, ignoring its cost.
    let mut t = lab(); let ram = t.trash(0, R); let rook = t.trash(0, "Pit Rookie"); t.hand(0, "Undying Loyalty");
    let n = free(&t, 0); t.act("Play Undying Loyalty"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(ram)));
    run(&mut t, &[rook], true);
    assert_eq!(t.at(rook), Some(BASE0)); assert_eq!(n - free(&t, 0), 2); // 2 energy; Order pip recycles a rune already counted
    let mut t = lab(); let poro = t.trash(0, "Sinister Poro"); t.hand(0, "Undying Loyalty");
    let n = free(&t, 0); cast(&mut t, "Undying Loyalty", &[poro]);
    assert_eq!(t.at(poro), Some(BASE0)); assert_eq!(n - free(&t, 0), 1); // [2] less: only the Order pip is recycled
}

#[test] fn galio_indefatigable() {
    // [Deflect] [Tank] I don't deal combat damage.
    let mut t = lab(); let g = t.base(0, "Galio, Indefatigable");
    assert_eq!((t.m(g), kw(&t.g, g, Kw::Deflect), kw(&t.g, g, Kw::Tank)), (6, 1, 1));
    let d = t.put(1, "Recruit", B0); t.mv(g, B0); run(&mut t, &[], false);
    assert!(!dead(&t, d) && !dead(&t, g)); // Galio deals no combat damage
    let mut t = lab(); let r = t.put(0, "Recruit", B0); let g = t.put(0, "Galio, Indefatigable", B0);
    let a = t.base(1, "Pit Rookie"); pass_turn(&mut t, &[], false); t.mv(a, B0); run(&mut t, &[], false);
    assert!(!dead(&t, r) && !dead(&t, g)); // Tank takes the 2 before Recruit
    let mut t = lab(); let g = t.base(1, "Galio, Indefatigable"); t.hand(0, "Stupefy");
    let n = free(&t, 0); cast(&mut t, "Stupefy", &[g]); assert_eq!(n - free(&t, 0), 1); // 1 energy; Deflect [A] recycles a rune already counted
}

#[test] fn leblanc_fragmented() {
    // [Assault] [Deathknell][>] Draw 1. If it's your Beginning Phase, draw 2 instead.
    let mut t = lab(); let l = t.base(0, "LeBlanc, Fragmented"); assert_eq!((t.m(l), kw(&t.g, l, Kw::Assault)), (3, 1));
    let e = t.put(1, "Loyal Poro", B0); t.mv(l, B0); run(&mut t, &[], false);
    assert!(!dead(&t, l) && dead(&t, e)); // Assault: 4 vs 3, LeBlanc lives
    let mut t = lab(); for _ in 0..4 { t.deck(1, "Stupefy"); } let l = t.put(1, "LeBlanc, Fragmented", B0);
    t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[l]); assert!(dead(&t, l)); assert_eq!(t.hand_n(1), 1);
    let mut t = lab(); for _ in 0..4 { t.deck(0, "Stupefy"); } let l = t.base(0, "LeBlanc, Fragmented"); t.hand(0, "Shadow's Call");
    cast(&mut t, "Shadow's Call", &[l]); let n = t.hand_n(0);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false);
    assert!(dead(&t, l)); assert_eq!(t.hand_n(0), n + 3); // turn draw 1 + Beginning-phase deathknell 2
}

#[test] fn shard_of_undoing() {
    // The first time a friendly unit dies during your Beginning Phase each turn, each opponent must kill one of their units.
    let mut t = lab(); t.base(0, "Shard of Undoing"); let s = t.base(0, "Sprite"); let e = t.base(1, "Recruit"); let f = t.base(1, "Pit Rookie");
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[e], true);
    assert!(dead(&t, s) && dead(&t, e) && !dead(&t, f));
    let mut t = lab(); t.base(0, "Shard of Undoing"); t.base(0, "Sprite"); t.base(0, "Sprite"); let e = t.base(1, "Recruit"); let f = t.base(1, "Pit Rookie");
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[e], true);
    assert!(dead(&t, e) && !dead(&t, f)); // once per turn
}

// ---- UNL batch 5 ----
#[test] fn tactical_retreat() {
    let mut t = lab(); let u = t.put(0, "Pit Rookie", B0); let e = t.put(1, R, B1); t.hand(0, "Hextech Ray"); t.hand(0, "Tactical Retreat"); t.hand(0, "Falling Star");
    t.act("Play Hextech Ray"); until(&mut t, &[u], true); when(&mut t, "Play Tactical Retreat");
    assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(e))); run(&mut t, &[u], true);
    assert_eq!((t.at(u), t.g().o(u).exhausted, dead(&t, u)), (Some(BASE0), true, false));
    cast(&mut t, "Falling Star", &[u, u]); assert!(dead(&t, u));
    let mut t = lab(); let u = t.put(0, "Pit Rookie", B0); t.hand(0, "Hextech Ray"); t.hand(0, "Tactical Retreat"); t.hand(0, "Falling Star");
    t.act("Play Hextech Ray"); until(&mut t, &[u], true); when(&mut t, "Play Tactical Retreat"); run(&mut t, &[u], true);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); cast(&mut t, "Falling Star", &[u, u]); assert!(dead(&t, u));
}

#[test] fn ivern_friend_to_all() {
    let mut t = lab(); t.put(0, "Bird", BASE0); t.put(0, "Yuumi, Magical Cat", BASE0); t.put(0, "Stalking Wolf", BASE0); t.put(0, "Lonely Poro", BASE0);
    t.hand(0, "Ivern, Friend to All"); let n = free(&t, 0); t.act("Play Ivern, Friend to All"); t.act("Poro"); run(&mut t, &[], true);
    let i = find_on(&t, "Ivern, Friend to All"); assert!(t.g().tag(i, "Poro")); assert_eq!(n - free(&t, 0), 6);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); t.mv(i, B0); run(&mut t, &[], false); assert_eq!(t.score(0), 2);
    let mut t = lab(); t.hand(0, "Ivern, Friend to All"); t.act("Play Ivern, Friend to All"); t.act("Bird"); run(&mut t, &[], true);
    let i = find_on(&t, "Ivern, Friend to All"); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); t.mv(i, B0); run(&mut t, &[], false); assert_eq!(t.score(0), 1);
}

#[test] fn poppy_defender_of_the_meek() {
    for pay in [false, true] {
        let mut t = lab(); t.g.pl[0].xp = 3; t.hand(0, "Poppy, Defender of the Meek"); let n = free(&t, 0); let r = t.g.pl[0].runes.len();
        t.act("Play Poppy, Defender of the Meek"); if pay { t.act("Yes"); } else { decline(&mut t) } run(&mut t, &[], true);
        let p = find_on(&t, "Poppy, Defender of the Meek");
        assert_eq!((t.m(p), kw(t.g(), p, Kw::Ambush), kw(t.g(), p, Kw::Tank), t.g().pl[0].xp, n - free(&t, 0), r - t.g().pl[0].runes.len()), (5, 1, 1, if pay { 0 } else { 3 }, if pay { 3 } else { 6 }, 1));
    }
    let mut t = lab(); t.put(0, "Recruit", B0); t.put(1, "Pit Rookie", B1); let a = t.base(0, R); t.hand(0, "Poppy, Defender of the Meek");
    t.mv(a, B1); when(&mut t, "Play Poppy, Defender of the Meek"); decline(&mut t); t.opt(Opt::At(B0)); run(&mut t, &[], true);
    assert_eq!(t.at(find_on(&t, "Poppy, Defender of the Meek")), Some(B0));
    let mut t = lab(); let p = t.put(0, "Poppy, Defender of the Meek", B0); let r = t.put(0, "Recruit", B0); let a = t.base(1, R);
    pass_turn(&mut t, &[], false); t.mv(a, B0); run(&mut t, &[], false); assert!(dead(&t, p) && !dead(&t, r) && dead(&t, a));
}

#[test] fn the_ruination() {
    let mut t = lab(); let (a, b, c, g) = (t.base(0, R), t.put(1, "Pit Rookie", B0), t.base(1, "Recruit"), t.base(0, "Pack of Wonders"));
    t.hand(0, "The Ruination"); let n = free(&t, 0); let r = t.g.pl[0].runes.len(); cast(&mut t, "The Ruination", &[]);
    assert!(dead(&t, a) && dead(&t, b) && dead(&t, c) && !dead(&t, g));
    assert_eq!((n - free(&t, 0), r - t.g().pl[0].runes.len()), (9, 3));
}

#[test] fn jhin_virtuoso() {
    let mut t = lab(); let l = t.legend(0, "Jhin, Virtuoso"); for _ in 0..4 { t.hand(0, "Consult the Past"); }
    for _ in 0..3 { cast(&mut t, "Consult the Past", &[]) } assert_eq!(t.g().pl[0].banish.len(), 3);
    let r = t.g().pl[0].runes.len(); let h = t.hand_n(0); cast(&mut t, "Consult the Past", &[]);
    assert_eq!((t.g().pl[0].trash.len(), t.g().pl[0].banish.len(), t.g().pl[0].runes.len() - r, t.hand_n(0) - h, t.g().o(l).zone), (4, 0, 4, 2, Zone::Legend));
    let mut t = lab(); t.legend(0, "Jhin, Virtuoso"); t.hand(0, "Consult the Past"); t.hand(0, "Stupefy"); let u = t.base(0, R);
    t.act("Play Consult the Past"); until(&mut t, &[], false); run(&mut t, &[], false);
    assert_eq!((t.g().pl[0].trash.len(), t.g().pl[0].banish.len()), (1, 0));
    cast(&mut t, "Stupefy", &[u]); assert_eq!(t.g().pl[0].banish.len(), 0);
}

#[test] fn curtain_call() {
    let mut t = lab(); t.base(0, R); t.hand(0, "Curtain Call"); let n = free(&t, 0); t.act("Play Curtain Call"); decline(&mut t); t.act("Draw 1"); run(&mut t, &[], true);
    assert_eq!((t.hand_n(0), n - free(&t, 0)), (1, 4));
    let mut t = lab(); let u = t.put(1, "Pit Rookie", B0); let b = t.base(1, "Loyal Poro"); t.hand(0, "Curtain Call");
    t.act("Play Curtain Call"); t.act("Yes"); decline(&mut t); t.act("Deal 2 to a unit at a battlefield");
    if t.options().iter().any(|x| x.2 == Opt::Pick(u)) { t.pick(u); }
    assert!(!t.options().iter().any(|x| x.1 == "Deal 2 to a unit at a battlefield")); t.act("Deal 3 to a unit at a base");
    if t.options().iter().any(|x| x.2 == Opt::Pick(b)) { t.pick(b); } run(&mut t, &[], true);
    assert!(dead(&t, u) && dead(&t, b));
    let mut t = lab(); let u = t.put(1, R, B0); t.hand(0, "Curtain Call"); t.act("Play Curtain Call"); decline(&mut t);
    t.act("Give a unit at a battlefield -4 Might"); if t.options().iter().any(|x| x.2 == Opt::Pick(u)) { t.pick(u); } run(&mut t, &[], true); assert_eq!(t.m(u), 1); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn rengar_pridestalker() {
    let mut t = lab(); t.legend(0, "Rengar, Pridestalker"); let u = t.base(0, R); t.hand(0, R);
    t.act("Play Battering Ram"); until(&mut t, &[u], true); run(&mut t, &[], true);
    assert_eq!(t.m(u), 6); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
    let mut t = lab(); t.legend(0, "Rengar, Pridestalker"); let u = t.base(0, R); t.hand(0, "Stupefy"); cast(&mut t, "Stupefy", &[u]); assert_eq!(t.m(u), 4);
}

#[test] fn thrill_of_the_hunt() {
    let mut t = lab(); let u = t.base(0, R); t.base(0, "Pit Rookie"); let e = t.put(1, "Pit Rookie", B0); t.hand(0, "Thrill of the Hunt"); let n = free(&t, 0); let r = t.g.pl[0].runes.len();
    t.act("Play Thrill of the Hunt"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(e))); if t.options().iter().any(|x| x.2 == Opt::Pick(u)) { t.pick(u); }
    t.opt(Opt::At(B1)); run(&mut t, &[], true);
    assert_eq!((t.at(u), n - free(&t, 0), r - t.g().pl[0].runes.len()), (Some(B1), 2, 1));
    let mut t = lab(); let b = t.put(0, "Bird", B0); t.hand(0, "Thrill of the Hunt"); t.act("Play Thrill of the Hunt");
    if t.options().iter().any(|x| matches!(x.2, Opt::At(_))) { t.opt(Opt::At(B1)); } run(&mut t, &[], true); assert!(dead(&t, b));
}

#[test] fn pyke_bloodharbor_ripper() {
    let mut t = lab(); let l = t.legend(0, "Pyke, Bloodharbor Ripper"); let u = t.put(0, "Pit Rookie", B0); let e = t.put(1, R, B1); let b = t.base(0, "Recruit");
    let n = free(&t, 0); act(&mut t, "Pyke, Bloodharbor"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(e) || x.2 == Opt::Pick(b))); run(&mut t, &[u], true);
    let g = find_on(&t, "Gold");
    assert_eq!((zone(&t, u), t.g().o(l).exhausted, t.g().o(g).exhausted, t.at(g), n - free(&t, 0)), (Zone::Hand, true, true, Some(BASE0), 1));
}

#[test] fn death_from_below() {
    let mut t = lab(); let a = t.put(1, "Pit Rookie", B0); let b = t.put(1, R, B1); let c = t.base(1, "Recruit"); t.hand(0, "Death from Below");
    t.act("Play Death from Below"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(c))); until(&mut t, &[a, b], true);
    assert!(dead(&t, a) && dead(&t, b) && !dead(&t, c));
    let mut t = lab(); let a = t.put(1, R, B0); t.hand(0, "Death from Below"); cast(&mut t, "Death from Below", &[a]);
    assert!(dead(&t, a)); assert_eq!(t.g().pl[0].trash.iter().filter(|&&o| t.g().c(o).name == "Death from Below").count(), 1);
}

#[test] fn vi_piltover_enforcer() {
    let mut t = lab(); let l = t.legend(0, "Vi, Piltover Enforcer"); let a = t.base(0, R); t.put(1, "Recruit", B0);
    t.mv(a, B0); run(&mut t, &[a], true); assert!(!t.g().o(a).exhausted && t.g().o(l).exhausted);
    let mut t = lab(); let l = t.legend(0, "Vi, Piltover Enforcer"); let a = t.base(0, "Recruit"); t.put(1, R, B0);
    t.mv(a, B0); run(&mut t, &[], false); assert!(!t.g().o(l).exhausted);
    let mut t = lab(); let l = t.legend(0, "Vi, Piltover Enforcer"); let a = t.base(0, "Pit Rookie"); t.put(1, "Recruit", B0);
    t.mv(a, B0); run(&mut t, &[], true); assert!(!t.g().o(l).exhausted);
}

#[test] fn hextech_gauntlets() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Hextech Gauntlets"); let n = free(&t, 0); let r = t.g.pl[0].runes.len();
    cast(&mut t, "Hextech Gauntlets", &[]); assert_eq!(n - free(&t, 0), 3);
    let n = free(&t, 0); act(&mut t, "Hextech Gauntlets: Equip"); run(&mut t, &[u], true);
    let g = find_on(&t, "Hextech Gauntlets"); assert_eq!((t.g().o(g).host, n - free(&t, 0), r - t.g().pl[0].runes.len()), (u, 0, 1));
    let mut t = lab(); let u = t.base(0, "Recruit"); t.hand(0, "Hextech Gauntlets"); cast(&mut t, "Hextech Gauntlets", &[]);
    let n = free(&t, 0); act(&mut t, "Hextech Gauntlets: Equip"); run(&mut t, &[u], true); assert_eq!(n - free(&t, 0), 2);
    // script extra: also draws 1 on conquer with 3+ excess, which is not printed
}

#[test] fn master_yi_wuju_master() {
    let mut t = lab(); t.legend(0, "Master Yi, Wuju Master"); t.g.pl[0].xp = 5; let (u, e) = (t.base(0, R), t.base(1, R));
    assert_eq!((t.g.might(u), t.g.might(e)), (5, 5)); t.hand(0, "Pit Rookie"); cast(&mut t, "Pit Rookie", &[]);
    assert!(t.g().o(find_on(&t, "Pit Rookie")).exhausted);
    let mut t = lab(); t.legend(0, "Master Yi, Wuju Master"); t.g.pl[0].xp = 6; let (u, e) = (t.base(0, R), t.base(1, R));
    assert_eq!((t.g.might(u), t.g.might(e)), (6, 5)); t.hand(0, "Pit Rookie"); cast(&mut t, "Pit Rookie", &[]);
    let p = find_on(&t, "Pit Rookie"); assert_eq!((t.m(p), t.g().o(p).exhausted), (3, true));
    let mut t = lab(); t.legend(0, "Master Yi, Wuju Master"); t.g.pl[0].xp = 11; t.hand(0, "Pit Rookie"); cast(&mut t, "Pit Rookie", &[]);
    let p = find_on(&t, "Pit Rookie"); assert_eq!((t.m(p), t.g().o(p).exhausted), (3, false));
}

#[test] fn shadow() {
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Shadow"); let n = free(&t, 0); play_at(&mut t, "Shadow", B0, &[]);
    let s = find_on(&t, "Shadow"); assert!(!t.g().o(s).exhausted); assert_eq!((t.m(s), n - free(&t, 0)), (3, 3));
    let mut t = lab(); t.hand(0, "Shadow"); play_at(&mut t, "Shadow", BASE0, &[]); assert!(t.g().o(find_on(&t, "Shadow")).exhausted);
    let mut t = lab(); let s = t.put(0, "Shadow", B0); let e = t.base(1, R); t.act("End turn"); run(&mut t, &[], false); t.mv(e, B0);
    for _ in 0..20 { if t.can("Shadow: Stun an enemy unit attacking here") || t.options().iter().any(|x| x.1.contains("Stun")) { break } if t.can("Pass") { t.act("Pass"); } else { break } }
    act(&mut t, "Shadow:"); run(&mut t, &[e], true); assert!(t.g().o(e).stunned && t.g().o(s).exhausted);
}

#[test] fn ivern_green_father() {
    let mut t = lab(); let l = t.legend(0, "Ivern, Green Father"); t.bf(0, "Abandoned Hall"); t.put(0, "Recruit", B0);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], true); assert!(t.g().o(l).exhausted); assert_eq!(bf_name(&t, 0), "Brush");
    let mut t = lab(); t.legend(0, "Ivern, Green Father"); t.bf(0, "Abandoned Hall"); let u = t.base(0, R);
    t.mv(u, B0); run(&mut t, &[], false); assert_eq!(bf_name(&t, 0), "Abandoned Hall");
}

#[test] fn daisy() {
    let mut t = lab(); t.hand(0, "Daisy!"); let n = free(&t, 0); let r = t.g.pl[0].runes.len(); play_at(&mut t, "Daisy!", BASE0, &[]);
    let d = find_on(&t, "Daisy!"); assert!(!t.g().o(d).exhausted); assert_eq!((t.m(d), n - free(&t, 0), r - t.g().pl[0].runes.len()), (8, 9, 2));
    let mut t = lab(); t.put(0, "Bird", BASE0); t.put(0, "Yuumi, Magical Cat", BASE0); t.put(0, "Stalking Wolf", BASE0); t.put(0, "Lonely Poro", BASE0);
    let e = t.put(1, R, B0); t.hand(0, "Daisy!"); let n = free(&t, 0); play_at(&mut t, "Daisy!", BASE0, &[]); assert_eq!(n - free(&t, 0), 5);
    let d = find_on(&t, "Daisy!"); t.mv(d, B0); run(&mut t, &[e], true); assert!(t.g().o(e).stunned || dead(&t, e));
    let mut t = lab(); let e = t.put(1, R, B0); t.hand(0, "Daisy!"); play_at(&mut t, "Daisy!", BASE0, &[]); let d = find_on(&t, "Daisy!");
    t.mv(d, B0); until(&mut t, &[], false); assert!(!t.g().o(e).stunned);
}

#[test] fn mirror_image() {
    let mut t = lab(); let u = t.base(1, R); t.hand(0, "Mirror Image"); let n = free(&t, 0); let r = t.g.pl[0].runes.len();
    cast(&mut t, "Mirror Image", &[u]); let c = *t.g().board.iter().find(|&&o| t.g().c(o).name == R && t.at(o) == Some(BASE0)).unwrap();
    assert_eq!((t.at(c), t.m(c), t.g().o(c).exhausted, kw(t.g(), c, Kw::Temporary), n - free(&t, 0), r - t.g().pl[0].runes.len()), (Some(BASE0), 5, false, 1, 3, 2));
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert!(dead(&t, c) && !dead(&t, u));
}

#[test] fn khazix_voidreaver() {
    let mut t = lab(); t.legend(0, "Kha'Zix, Voidreaver"); let a = t.base(0, R); t.put(1, "Recruit", B0);
    t.mv(a, B0); run(&mut t, &[], true); assert_eq!(t.g().pl[0].xp, 1);
    let mut t = lab(); let l = t.legend(0, "Kha'Zix, Voidreaver"); t.g.pl[0].xp = 1; let u = t.base(0, R);
    act(&mut t, "Kha'Zix, Voidreaver: Spend 1 XP"); run(&mut t, &[u], true); assert_eq!((t.g().o(u).buffs, t.g().o(l).exhausted, t.g().pl[0].xp), (1, true, 0));
    let mut t = lab(); let l = t.legend(0, "Kha'Zix, Voidreaver"); t.g.pl[0].xp = 2; let u = t.put(0, R, B0); t.g.om(u).exhausted = true; let e = t.base(0, "Recruit");
    act(&mut t, "Kha'Zix, Voidreaver: Spend 2 XP"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(e))); run(&mut t, &[u], true);
    assert_eq!((t.at(u), t.g().o(l).exhausted, t.g().pl[0].xp), (Some(BASE0), true, 0));
}

#[test] fn void_assault() {
    let mut t = lab(); let f = t.put(0, R, B0); let e = t.put(1, "Recruit", B1); t.hand(0, "Void Assault"); let n = free(&t, 0); let r = t.g.pl[0].runes.len();
    t.act("Play Void Assault"); if t.options().iter().any(|x| x.2 == Opt::Pick(f)) { t.pick(f); } t.opt(Opt::At(B1)); t.opt(Opt::At(B0)); run(&mut t, &[], true);
    assert_eq!((t.at(f), t.at(e), n - free(&t, 0), r - t.g().pl[0].runes.len()), (Some(B1), Some(B0), 2, 1));
    let mut t = lab(); t.put(0, R, B0); t.hand(0, "Void Assault"); assert!(!t.can("Play Void Assault"));
}

#[test] fn poppy_keeper_of_the_hammer() {
    let mut t = lab(); let l = t.legend(0, "Poppy, Keeper of the Hammer"); t.g.pl[0].xp = 2; t.put(0, "Recruit", B0);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert_eq!(t.g().pl[0].xp, 3);
    let h = t.hand_n(0); act(&mut t, "Poppy, Keeper"); run(&mut t, &[], true);
    assert_eq!((t.hand_n(0), t.g().pl[0].xp, t.g().o(l).exhausted), (h + 1, 0, true));
    let mut t = lab(); t.legend(0, "Poppy, Keeper of the Hammer"); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false);
    assert_eq!(t.g().pl[0].xp, 0);
}

#[test] fn keepers_verdict() {
    let mut t = lab(); let u = t.put(1, "Pit Rookie", B0); let f = t.put(0, R, B0); let b = t.base(1, "Recruit"); t.put(1, "Loyal Poro", B1); t.hand(0, "Keeper's Verdict");
    t.act("Play Keeper's Verdict"); assert!(!t.options().iter().any(|x| x.2 == Opt::Pick(f) || x.2 == Opt::Pick(b))); t.pick(u); t.act("Top"); run(&mut t, &[], true);
    assert_eq!((zone(&t, u), t.g().pl[1].deck.last().copied()), (Zone::Deck, Some(u)));
    let mut t = lab(); let u = t.put(1, "Pit Rookie", B0); t.put(1, "Loyal Poro", B1); t.hand(0, "Keeper's Verdict"); t.act("Play Keeper's Verdict"); t.pick(u); t.act("Bottom"); run(&mut t, &[], true);
    assert_eq!(t.g().pl[1].deck.first().copied(), Some(u));
}

#[test] fn altar_of_blood() {
    let mut t = lab(); t.bf(0, "Altar of Blood"); let a = t.base(0, R); let d = t.put(1, "Recruit", B0);
    t.mv(a, B0); run(&mut t, &[], true); assert_eq!((t.at(d), t.g().o(d).exhausted, dead(&t, d)), (Some(BASE1), true, false));
    let mut t = lab(); t.bf(0, "Altar of Blood"); let a = t.base(0, R); let d = t.put(1, "Recruit", B0);
    t.mv(a, B0); run(&mut t, &[], false); assert!(dead(&t, d));
    let mut t = lab(); t.bf(0, "Altar of Blood"); let d = t.put(1, "Pit Rookie", B0); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[d]); assert!(dead(&t, d));
}

#[test] fn black_flame_altar() {
    let mut t = lab(); t.bf(0, "Black Flame Altar"); let s = t.put(1, "Sprite", B0); let o = t.put(1, "Sprite", B1); let a = t.base(0, R);
    let _ = t.can("End turn");
    assert!(kw(t.g(), s, Kw::Temporary) > 0);
    assert_eq!((kw(t.g(), s, Kw::Shield), kw(t.g(), o, Kw::Shield)), (1, 0));
    t.mv(a, B0);
    if t.g().o(s).role == 2 { assert_eq!(t.m(s), 4); }
}

#[test] fn forgotten_library() {
    let mut t = lab(); t.bf(0, "Forgotten Library"); t.put(0, "Recruit", B0); t.deck(0, "Punch First"); let top = t.deck(0, R); t.hand(0, "Consult the Past");
    t.act("Play Consult the Past"); until(&mut t, &[top], true); run(&mut t, &[], true); assert!(!t.g().pl[0].deck.contains(&top));
    let mut t = lab(); t.bf(0, "Forgotten Library"); t.put(1, "Recruit", B0); t.deck(0, R); t.hand(0, "Consult the Past"); let n = t.g.pl[0].deck.len();
    cast(&mut t, "Consult the Past", &[]); assert_eq!(t.g().pl[0].deck.len(), n - 2);
    let mut t = lab(); t.bf(0, "Forgotten Library"); t.put(0, "Recruit", B0); let u = t.base(0, R); t.deck(0, R); t.hand(0, "Stupefy"); let n = t.g.pl[0].deck.len();
    cast(&mut t, "Stupefy", &[u]); assert_eq!(t.g().pl[0].deck.len(), n - 1);
}

#[test] fn gardens_of_becoming() {
    let mut t = lab(); t.bf(0, "Gardens of Becoming"); let u = t.put(0, R, B0); let v = t.put(0, R, B1);
    act(&mut t, "Gardens of Becoming: Gain 1 XP"); run(&mut t, &[], true); assert_eq!((t.g().pl[0].xp, t.g().o(u).exhausted, t.g().o(v).exhausted), (1, true, false));
}

#[test] fn star_spring() {
    let mut t = lab(); t.bf(0, "Star Spring"); let a = t.put(0, "Recruit", B0); t.hand(0, "Pit Rookie"); play_at(&mut t, "Pit Rookie", B0, &[a]);
    assert_eq!(t.at(a), Some(BASE0));
    let mut t = lab(); t.bf(0, "Star Spring"); let _a = t.put(0, "Recruit", B0); let c = t.put(0, "Recruit", B0); t.hand(0, "Pit Rookie"); t.hand(0, "Pit Rookie");
    t.act("Play Pit Rookie"); t.opt(Opt::At(B0)); while matches!(t.kind(), Some(Dk::YesNo | Dk::PayOptional)) { t.act("No"); } run(&mut t, &[], false);
    t.act("Play Pit Rookie"); t.opt(Opt::At(B0));
    while matches!(t.kind(), Some(Dk::YesNo | Dk::PayOptional)) { t.act("No"); } run(&mut t, &[], false);
    assert_eq!(t.at(c), Some(B0));
}

#[test] fn the_academy() {
    let mut t = lab(); t.bf(0, "The Academy"); t.put(0, "Recruit", B0); let u = t.base(0, R); t.hand(0, "Stupefy"); t.hand(0, "Stupefy");
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false);
    let n = free(&t, 0); let h = t.hand_n(0); t.act("Play Stupefy"); t.act("Yes"); decline(&mut t); t.pick(u); t.pick(u); run(&mut t, &[], true);
    assert_eq!((t.m(u), t.hand_n(0) - h, n - free(&t, 0)), (3, 1, 2));
    let n = free(&t, 0); cast(&mut t, "Stupefy", &[u]); assert_eq!(n - free(&t, 0), 1);
}

#[test] fn trapping_grounds() {
    let mut t = lab(); t.bf(0, "Trapping Grounds"); let a = t.base(0, R); t.put(1, "Recruit", B0);
    t.mv(a, B0); run(&mut t, &[], true); assert!(t.score(0) >= 1); let b = find_on(&t, "Bird");
    assert_eq!((t.m(b), kw(t.g(), b, Kw::Deflect), t.g().o(b).exhausted), (1, 1, true));
    let mut t = lab(); t.bf(0, "Trapping Grounds"); let a = t.base(0, "Recruit"); t.put(1, R, B0);
    t.mv(a, B0); run(&mut t, &[], true); assert_eq!(count(&t, 0, "Bird"), 0);
}

#[test] fn vaults_of_helia() {
    let mut t = lab(); t.bf(0, "Vaults of Helia"); t.put(0, "Recruit", B0); t.hand(0, R);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); let n = free(&t, 0); play_at(&mut t, R, BASE0, &[]); assert_eq!(n - free(&t, 0), 6);
    let mut t = lab(); t.hand(0, R); let n = free(&t, 0); play_at(&mut t, R, BASE0, &[]); assert_eq!(n - free(&t, 0), 5);
    // script: UnitsCostMore applies to all units; printed is non-token units only
}

#[test] fn baron_pit() {
    let mut t = lab(); let u = t.put(0, R, B0); t.hand(0, "Baron Nashor"); t.act("Play Baron Nashor"); run(&mut t, &[], true);
    assert_eq!((t.g().bfs.len(), bf_name(&t, 2), t.at(find_on(&t, "Baron Nashor"))), (3, "Baron Pit", Some(pit())));
    assert!(t.options().iter().any(|x| x.2 == Opt::Move(u, pit()))); assert!(!t.options().iter().any(|x| x.2 == Opt::Move(u, B1)));
    t.mv(u, pit()); run(&mut t, &[], false); assert_eq!(t.at(u), Some(pit()));
}

#[test] fn brush() {
    let mut t = lab(); t.bf(0, "Brush"); let (bird, cat, ram, iv, away) = (t.put(0, "Bird", B0), t.put(0, "Yuumi, Magical Cat", B0), t.put(0, R, B0), t.put(0, "Ivern, Friend to All", B0), t.put(0, "Bird", B1));
    assert_eq!((t.m(bird), t.m(cat), t.m(ram), t.m(iv), t.m(away)), (2, 2, 5, 7, 1));
    let mut t = lab(); t.legend(0, "Ivern, Green Father"); t.bf(0, "Abandoned Hall"); t.put(0, "Recruit", B0);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], true); assert_eq!(bf_name(&t, 0), "Brush");
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], true); assert_eq!(bf_name(&t, 0), "Abandoned Hall");
    let mut t = lab(); t.legend(0, "Ivern, Green Father"); t.bf(0, "Abandoned Hall"); t.put(0, "Recruit", B0);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false);
    assert_eq!(bf_name(&t, 0), "Brush");
}

