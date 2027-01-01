//! Radiance cards, each checked against its printed text.
use riftbound_engine::{db::*, g::*, lab::*};
mod common;
use common::*;
const R: &str = "Battering Ram"; // 5 Might on the board

fn offered(t: &mut Lab, o: O) -> bool { t.options().iter().any(|x| x.2 == Opt::Pick(o)) }
fn bomb_at(t: &Lab) -> O { find_on(t, "Bomb") }
fn prio(t: &mut Lab) { while matches!(t.kind(), Some(Dk::Priority | Dk::Focus)) { t.act("Pass"); } }
fn mode(t: &mut Lab, s: &str) { act(t, s); }

#[test] fn amateur_demolitionist() {
    let mut t = lab(); t.hand(0, "Amateur Demolitionist"); cast(&mut t, "Amateur Demolitionist", &[]);
    let b = bomb_at(&t); assert!(matches!(t.at(b), Some(Loc::Bf(_)))); assert_eq!(t.g().c(b).name, "Bomb");
}

#[test] fn banner_of_conquest() {
    let mut t = lab(); let (u, v, w) = (t.put(0, R, B0), t.put(0, R, B1), t.base(1, R));
    t.put(0, "Banner of Conquest", B0);
    let _ = t.options();
    assert_eq!((kw(t.g(), u, Kw::Assault), kw(t.g(), v, Kw::Assault), kw(t.g(), w, Kw::Assault)), (1, 0, 0));
}

#[test] fn brawl() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Brawl"); cast(&mut t, "Brawl", &[u]);
    assert_eq!((kw(t.g(), u, Kw::Assault), t.m(u)), (5, 5));
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), u, Kw::Assault), 0);
}

#[test] fn scorched_earth() {
    let mut t = lab(); let (a, b, c) = (t.put(1, "Recruit", B0), t.put(1, R, B0), t.put(1, "Recruit", B1));
    t.hand(0, "Scorched Earth"); t.act("Play Scorched Earth"); prio(&mut t);
    t.pick(a); assert!(offered(&mut t, b) && !offered(&mut t, c));
    run(&mut t, &[], true); assert!(dead(&t, a) && !dead(&t, b) && !dead(&t, c));
}

fn named_owned(t: &Lab, p: P, n: &str) -> usize {
    t.g().objs.iter().enumerate().filter(|&(i, o)| o.owner as P == p && t.g().c(i as O).name == n).count()
}

#[test] fn rally_for_war() {
    let mut t = lab(); t.put(1, "Recruit", B0); t.g.bfs[0].ctrl = 1;
    t.hand(0, "Rally for War"); cast(&mut t, "Rally for War", &[]);
    assert_eq!(named_owned(&t, 0, "Recruit"), 3);
    let mut t = lab(); t.put(1, "Recruit", B0); t.put(1, "Recruit", B1);
    t.g.bfs[0].ctrl = 1; t.g.bfs[1].ctrl = 1;
    t.hand(0, "Rally for War"); t.act("Play Rally for War");
    let (bf0, bf1) = (t.g().bfs[0].o, t.g().bfs[1].o);
    assert!(offered(&mut t, bf0) && offered(&mut t, bf1));
}

#[test] fn war_scout() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "War Scout");
    t.act("Play War Scout"); run(&mut t, &[u], false);
    let s = find_on(&t, "War Scout"); assert!(t.g().o(s).exhausted); assert_eq!((t.m(u), t.m(s)), (7, 2));
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn antagonistic_apparatus() {
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Antagonistic Apparatus"); play_at(&mut t, "Antagonistic Apparatus", B0, &[]);
    let a = find_on(&t, "Antagonistic Apparatus"); let m = find_on(&t, "Mech");
    assert!(!t.g().o(a).exhausted && !t.g().o(m).exhausted); assert_eq!((t.at(a), t.at(m), t.m(m), t.m(a)), (Some(B0), Some(B0), 3, 3));
}

#[test] fn forbidden_technique() {
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).exhausted = true;
    t.hand(0, "Forbidden Technique"); cast(&mut t, "Forbidden Technique", &[u]);
    assert!(!t.g().o(u).exhausted);
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).exhausted = true;
    let f = t.trash(0, "Forbidden Technique"); t.hand(0, "Wrath of the Freljord");
    t.act("Play Wrath of the Freljord"); run(&mut t, &[u], true);
    assert!(!t.g().o(u).exhausted); assert_eq!(zone(&t, f), Zone::Banish);
    let mut t = lab(); t.trash(0, "Forbidden Technique"); t.hand(0, R);
    cast(&mut t, R, &[]); assert_eq!(t.g().pl[0].trash.len(), 1);
}

#[test] fn incorrigible_construct() {
    let mut t = lab(); let mech = t.base(0, "Mech"); t.hand(0, "Incorrigible Construct");
    t.act("Play Incorrigible Construct"); run(&mut t, &[mech], true);
    assert!(!t.g().o(find_on(&t, "Incorrigible Construct")).exhausted);
    let mut t = lab(); t.hand(0, "Incorrigible Construct");
    t.act("Play Incorrigible Construct"); run(&mut t, &[], false);
    assert!(t.g().o(find_on(&t, "Incorrigible Construct")).exhausted);
}

#[test] fn runeblade_anvil() {
    let mut t = lab(); let top = t.deck(0, "Stupefy"); let u = t.base(0, R); t.hand(0, "Runeblade Anvil");
    cast(&mut t, "Runeblade Anvil", &[]); assert_eq!(zone(&t, top), Zone::Banish);
    t.act("Play Stupefy"); run(&mut t, &[u], true); assert_eq!(t.m(u), 4);
    act(&mut t, "Runeblade Anvil: Kill this"); run(&mut t, &[], true); assert!(t.g().board.iter().all(|&o| t.g().c(o).name != "Runeblade Anvil"));
}

#[test] fn lost_to_the_sands() {
    let mut t = lab(); let (u, g, b) = (t.put(1, R, B0), t.base(1, "Pack of Wonders"), t.base(1, R));
    t.hand(0, "Lost to the Sands"); t.act("Play Lost to the Sands"); prio(&mut t); mode(&mut t, "Deal 4"); run(&mut t, &[u], true);
    assert_eq!(t.g().o(u).damage, 4); assert_eq!(t.g().o(b).damage, 0); let _ = g;
    let mut t = lab(); let (u, g, b) = (t.put(1, R, B0), t.base(1, "Pack of Wonders"), t.base(1, R));
    t.hand(0, "Lost to the Sands"); t.act("Play Lost to the Sands"); prio(&mut t); mode(&mut t, "Kill a gear");
    if offered(&mut t, g) { assert!(!offered(&mut t, u) && !offered(&mut t, b)); t.pick(g); }
    run(&mut t, &[g], true); assert!(dead(&t, g) && !dead(&t, u) && !dead(&t, b));
}

#[test] fn shimmering_swimmer() {
    let mut t = lab(); let (f, e) = (t.base(0, "Recruit"), t.put(1, R, B0)); t.hand(0, "Shimmering Swimmer");
    t.act("Play Shimmering Swimmer"); run(&mut t, &[f, e], true);
    assert!(dead(&t, f)); assert_eq!(t.g().o(e).damage, 2);
    let mut t = lab(); let e = t.put(1, R, B0); t.hand(0, "Shimmering Swimmer");
    t.act("Play Shimmering Swimmer"); run(&mut t, &[], false);
    assert_eq!(t.g().o(e).damage, 0); assert!(!dead(&t, e));
}

#[test] fn akali_brash() {
    let mut t = lab(); let a = t.base(0, "Akali, Brash");
    t.mv(a, B0); run(&mut t, &[], true);
    assert!(t.g().pl[0].pool.iter().any(|p| p.e > 0 || p.m > 0));
    let mut t = lab(); let a = t.put(0, "Akali, Brash", B0); t.g.om(a).moves = 1; let top = t.deck(0, "Stupefy");
    t.mv(a, BASE0); run(&mut t, &[], true);
    assert_eq!(zone(&t, top), Zone::Banish);
}

#[test] fn coalesced_energy() {
    let mut t = lab(); t.hand(0, "Coalesced Energy"); cast(&mut t, "Coalesced Energy", &[]);
    let left = t.g().pl[0].rdeck.len(); pass_turn(&mut t, &[], false);
    let want = 4.min(left); assert_eq!(t.g().pl[0].runes.len(), want); assert_eq!(free(&t, 0), 0);
}

#[test] fn detonation_amplifier() {
    let mut t = lab(); let u = t.base(0, "Recruit"); t.hand(0, "Detonation Amplifier");
    t.act("Play Detonation Amplifier"); run(&mut t, &[], false);
    assert!(!dead(&t, u)); assert_eq!(t.hand_n(0), 0);
    let mut t = lab(); let u = t.base(0, "Recruit"); t.hand(0, "Detonation Amplifier");
    t.act("Play Detonation Amplifier"); run(&mut t, &[u], true);
    assert!(dead(&t, u)); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); t.put(0, "Detonation Amplifier", B0); t.put(0, "Bomb", B0); let e = t.put(1, R, B0);
    t.g.bfs[0].ctrl = 0; let bomb = find_on(&t, "Bomb");
    t.hand(0, "Salvage"); cast(&mut t, "Salvage", &[bomb, e]);
    assert_eq!(t.g().o(e).damage, 4);
}

#[test] fn drakehound_packmaster() {
    let mut t = lab(); let c = t.deck(1, R); t.hand(0, "Drakehound Packmaster");
    cast(&mut t, "Drakehound Packmaster", &[]);
    assert_eq!(t.g().ctrl(c), 0); assert!(t.at(c).is_some()); assert!(!t.g().pl[1].deck.contains(&c));
}

#[test] fn firebrand_raider() {
    let mut t = lab(); let (f, e) = (t.base(0, R), t.base(1, R)); t.g.om(f).exhausted = true; t.g.om(e).exhausted = true;
    t.hand(0, "Firebrand Raider"); t.hand(0, "Recruit"); t.act("Play Firebrand Raider"); run(&mut t, &[], false);
    let r = find_on(&t, "Firebrand Raider"); assert!(!t.g().o(r).exhausted && t.g().o(f).exhausted && !t.g().o(e).exhausted);
    cast(&mut t, "Recruit", &[]); assert!(!t.g().o(find_on(&t, "Recruit")).exhausted);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert!(t.g().o(f).exhausted);
}

#[test] fn mordekaiser_twice_slain() {
    let mut t = lab(); let m = t.put(0, "Mordekaiser, Twice Slain", B0); let f = t.base(0, "Recruit");
    assert_eq!(kw(&t.g, m, Kw::Assault), 3);
    t.hand(0, "Falling Star"); t.hand(0, "Falling Star");
    cast(&mut t, "Falling Star", &[m, m, f]);
    assert!(!dead(&t, m) && dead(&t, f)); assert_eq!(t.at(m), Some(BASE0)); assert!(t.g().o(m).exhausted); assert_eq!(t.g().o(m).damage, 0);
    cast(&mut t, "Falling Star", &[m, m]); assert!(dead(&t, m));
}

#[test] fn whirling_twirligig() {
    let mut t = lab(); t.base(0, "Whirling Twirligig");
    act(&mut t, "Whirling Twirligig: Play an exhausted Gold"); run(&mut t, &[], true);
    let g = find_on(&t, "Gold"); assert!(t.g().o(g).exhausted); assert_eq!(t.at(g), Some(BASE0));
    let mut t = lab(); t.base(0, "Whirling Twirligig"); let g = t.base(0, "Gold");
    act(&mut t, "Whirling Twirligig: Kill a gear"); run(&mut t, &[g], true);
    let r = find_on(&t, "Recruit"); assert_eq!(t.m(r), 1); assert!(t.g().o(r).exhausted); assert!(dead(&t, g));
    let mut t = lab(); t.base(0, "Whirling Twirligig"); let u = t.base(0, R);
    act(&mut t, "Whirling Twirligig: Kill a unit"); run(&mut t, &[u], true);
    let m = find_on(&t, "Mech"); assert_eq!(t.m(m), 3); assert!(dead(&t, u));
}

#[test] fn ziggs_short_fused() {
    let mut t = lab(); t.hand(0, "Ziggs, Short-Fused"); cast(&mut t, "Ziggs, Short-Fused", &[]);
    assert!(matches!(t.at(bomb_at(&t)), Some(Loc::Bf(_))));
    let mut t = lab(); t.base(0, "Ziggs, Short-Fused"); t.put(0, "Bomb", B0); let e = t.put(1, R, B0);
    let bomb = find_on(&t, "Bomb"); t.hand(0, "Salvage"); cast(&mut t, "Salvage", &[bomb, e]);
    assert_eq!(t.g().o(e).damage, 3); // Bomb deathknell 2 + 1 bonus from Ziggs
}

#[test] fn blossoming_dreamroot() {
    let mut t = lab(); let u = t.base(0, R); t.put(1, "Recruit", B0); t.hand(0, "Blossoming Dreamroot"); play_at(&mut t, "Blossoming Dreamroot", B0, &[]);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); let u = t.base(0, R); t.put(1, "Recruit", B0); t.hand(0, "Blossoming Dreamroot"); play_at(&mut t, "Blossoming Dreamroot", B1, &[]);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 0);
}

#[test] fn consult_the_heavens() {
    let mut t = lab(); let u = t.base(0, R); let a = t.deck(0, "Stupefy"); t.hand(0, "Consult the Heavens");
    cast(&mut t, "Consult the Heavens", &[u, a]);
    assert_eq!(kw(t.g(), u, Kw::Shield), 2); assert_eq!(zone(&t, a), Zone::Deck); assert_ne!(t.g().pl[0].deck.last(), Some(&a));
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), u, Kw::Shield), 0);
}

#[test] fn entrenched_boar() {
    let mut t = lab(); t.hand(0, "Entrenched Boar"); t.act("Play Entrenched Boar"); run(&mut t, &[], true);
    let b = find_on(&t, "Entrenched Boar"); assert!(!t.g().o(b).exhausted);
    assert!(!t.options().iter().any(|x| matches!(x.2, Opt::Move(o, _) if o == b)));
    let mut t = lab(); t.hand(0, "Entrenched Boar"); t.act("Play Entrenched Boar"); run(&mut t, &[], false);
    let b = find_on(&t, "Entrenched Boar"); assert!(t.g().o(b).exhausted);
}

#[test] fn iridescent_avian() {
    let mut t = lab(); let a = t.base(0, R); t.base(0, "Iridescent Avian");
    act(&mut t, "Iridescent Avian"); run(&mut t, &[a], true); assert_eq!(t.g().o(a).buffs, 1); assert_eq!(t.m(a), 6);
    let mut t = lab(); let b = t.base(0, "Recruit"); t.g.buff(b); t.base(0, "Iridescent Avian");
    act(&mut t, "Iridescent Avian"); run(&mut t, &[b], true); assert_eq!((t.g().o(b).buffs, t.m(b)), (1, 4));
}

#[test] fn ki_burst() {
    let mut t = lab(); let (f, e, g) = (t.base(0, R), t.base(1, R), t.base(0, "Gold"));
    t.hand(0, "Ki Burst"); t.act("Play Ki Burst"); prio(&mut t);
    assert!(offered(&mut t, f) && !offered(&mut t, g) && offered(&mut t, e));
    run(&mut t, &[e, f], true);
    assert!(t.g().o(f).exhausted && t.g().o(e).stunned);
}

#[test] fn sanctum_conservator() {
    let mut t = lab(); let c = t.base(0, "Sanctum Conservator"); t.g.om(c).exhausted = true;
    t.hand(0, R); t.hand(0, "Wrath of the Freljord");
    cast(&mut t, R, &[]); assert!(t.g().o(c).exhausted);
    cast(&mut t, "Wrath of the Freljord", &[]); assert!(!t.g().o(c).exhausted);
}

#[test] fn stoic_ferryman() {
    let mut t = lab(); let f = t.base(0, "Stoic Ferryman"); assert_eq!(kw(&t.g, f, Kw::Shield), 3);
    let mut t = lab(); let oth = t.put(0, R, B0);
    t.hand(0, "Stoic Ferryman"); play_at(&mut t, "Stoic Ferryman", B0, &[oth]);
    assert_eq!(t.at(oth), Some(BASE0)); assert_eq!(t.at(find_on(&t, "Stoic Ferryman")), Some(B0));
    let mut t = lab(); t.put(0, R, B0); t.hand(0, "Stoic Ferryman");
    t.act("Play Stoic Ferryman"); let v = t.options();
    if v.iter().any(|x| x.2 == Opt::At(B0)) { t.opt(Opt::At(B0)); }
    run(&mut t, &[], false); assert_eq!(t.at(find_on(&t, R)), Some(B0));
}

#[test] fn command_attack() {
    let mut t = lab(); let g = t.base(0, "Banner of Conquest"); t.hand(0, "Command: Attack");
    t.act("Play Command: Attack"); prio(&mut t); mode(&mut t, "Move a gear"); run(&mut t, &[g], true);
    assert!(matches!(t.at(g), Some(Loc::Bf(_))));
    let mut t = lab(); let gear = t.deck(0, "Pack of Wonders"); t.deck(0, R); t.deck(0, "Stupefy");
    t.hand(0, "Command: Attack"); t.act("Play Command: Attack"); prio(&mut t); run(&mut t, &[gear], true);
    assert_eq!(zone(&t, gear), Zone::Hand);
}

#[test] fn invigorating_bloom() {
    let mut t = lab(); let (big, small) = (t.base(0, R), t.base(0, "Recruit")); t.hand(0, "Invigorating Bloom");
    cast(&mut t, "Invigorating Bloom", &[big]); assert_eq!(t.m(big), 8);
    act(&mut t, "Invigorating Bloom"); run(&mut t, &[big], true);
    assert!(t.g().o(big).exhausted); assert_eq!(t.hand_n(0), 1);
    assert!(!t.options().iter().any(|x| x.1.contains("Mighty")));
    let _ = small; pass_turn(&mut t, &[], false); assert_eq!(t.m(big), 5);
}

#[test] fn storm_raptor() {
    let mut t = lab(); t.put(0, "Storm Raptor", B0); let (here, away) = (t.put(1, "Recruit", B0), t.put(1, "Recruit", B1));
    t.g.om(here).stunned = true; t.g.om(away).stunned = true;
    t.hand(0, "Hextech Ray"); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[here]); assert_eq!(t.hand_n(0), 2); // spent 1, drew 1
    cast(&mut t, "Hextech Ray", &[away]); assert_eq!(t.hand_n(0), 1);
}

#[test] fn watchful_curator() {
    let mut t = lab(); t.base(0, "Watchful Curator"); let (mine, theirs) = (t.base(0, "Pack of Wonders"), t.base(1, "Pack of Wonders"));
    assert_eq!((kw(t.g(), mine, Kw::Deflect), kw(t.g(), theirs, Kw::Deflect)), (1, 0));
}
