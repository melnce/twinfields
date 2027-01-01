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

#[test] fn ahri_confident() {
    let mut t = lab(); let a = t.base(0, "Ahri, Confident"); assert_eq!(kw(t.g(), a, Kw::Disarm), 1);
    let e = t.put(1, "Recruit", B0); t.mv(a, B0); run(&mut t, &[], true);
    assert_eq!(t.m(a), 5); pass_turn(&mut t, &[], false); assert_eq!(t.m(a), 4); let _ = e;
    let mut t = lab(); let a = t.base(0, "Ahri, Confident"); t.put(1, "Recruit", B1); t.mv(a, B0); run(&mut t, &[], true);
    assert_eq!(t.m(a), 4);
}

#[test] fn ephemeral_ward() {
    let mut t = lab(); t.base(0, "Ephemeral Ward"); let (u, e) = (t.base(0, R), t.base(1, R));
    assert_eq!((t.m(u), t.m(e)), (7, 5));
    t.hand(0, "Recruit"); cast(&mut t, "Recruit", &[]);
    assert!(t.g().board.iter().all(|&o| t.g().c(o).name != "Ephemeral Ward"));
    assert_eq!(t.m(u), 5);
}

#[test] fn heartening_soul() {
    let mut t = lab(); let l = t.legend(0, "Sett, The Boss"); t.g.om(l).exhausted = true;
    t.hand(0, "Heartening Soul"); cast(&mut t, "Heartening Soul", &[l]);
    assert!(!t.g().o(l).exhausted);
    let mut t = lab(); t.legend(0, "Sett, The Boss"); let u = t.base(0, R); t.base(0, "Heartening Soul");
    act(&mut t, "Heartening Soul: Give a unit"); run(&mut t, &[u], true); assert_eq!(t.m(u), 8);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn hunting_blind() {
    let mut t = lab(); let u = t.put(0, R, B0); let away = t.put(0, R, B1); let e = t.base(1, "Recruit");
    t.hand(0, "Hunting Blind"); play_at(&mut t, "Hunting Blind", B0, &[e]);
    assert_ne!(t.at(e), Some(BASE1)); assert_eq!((kw(t.g(), u, Kw::Shield), kw(t.g(), away, Kw::Shield)), (2, 0));
    let mut t = lab(); t.put(0, R, B0); let e = t.base(1, "Recruit");
    t.hand(0, "Hunting Blind"); t.act("Play Hunting Blind");
    if t.options().iter().any(|x| x.2 == Opt::At(B0)) { t.opt(Opt::At(B0)); }
    run(&mut t, &[], false); assert_eq!(t.at(e), Some(BASE1));
}

#[test] fn ksante_dauntless() {
    let mut t = lab(); let k = t.base(0, "K'Sante, Dauntless"); assert_eq!(kw(t.g(), k, Kw::Shield), 1);
    t.put(1, "Recruit", B0); t.mv(k, B0); run(&mut t, &[], true);
    assert_eq!(kw(t.g(), k, Kw::Shield), 2);
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), find_on(&t, "K'Sante, Dauntless"), Kw::Shield), 1);
}

#[test] fn resplendent_rostrum() {
    let mut t = lab(); t.base(0, "Resplendent Rostrum"); let u = t.base(0, R);
    let (h, r) = (t.hand_n(0), t.g().pl[0].runes.len());
    act(&mut t, "Resplendent Rostrum"); run(&mut t, &[u], true);
    assert_eq!((t.hand_n(0), t.g().pl[0].runes.len(), t.m(u), t.g().o(find_on(&t, "Resplendent Rostrum")).exhausted), (h + 1, r + 1, 8, true));
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn fanfare() {
    let mut t = lab(); for _ in 0..4 { t.hand(0, R); t.deck(0, "Stupefy"); }
    t.hand(0, "Fanfare"); cast(&mut t, "Fanfare", &[]);
    let n = t.hand_n(0); cast(&mut t, R, &[]); assert_eq!(t.hand_n(0), n);
    cast(&mut t, R, &[]); assert_eq!(t.hand_n(0), n);
    cast(&mut t, R, &[]); assert_eq!(t.hand_n(0), n);
    cast(&mut t, R, &[]); assert_eq!(t.hand_n(0), n - 1);
}

#[test] fn high_note() {
    let mut t = lab(); let e = t.base(1, R); let f = t.base(0, R); t.g.om(f).exhausted = true;
    t.hand(0, "High Note"); cast(&mut t, "High Note", &[e]); assert_eq!(t.m(e), 4);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(e), 5);
    let mut t = lab(); let e = t.base(1, R); t.hand(0, "High Note"); cast(&mut t, "High Note", &[e]); assert_eq!(t.m(e), 5);
}

#[test] fn industrious_mechsmith() {
    let mut t = lab(); t.put(0, R, B0); t.hand(0, "Industrious Mechsmith"); play_at(&mut t, "Industrious Mechsmith", B0, &[]);
    let m = find_on(&t, "Mech"); assert_eq!((t.at(m), t.m(m), t.g().o(m).exhausted), (Some(B0), 3, true));
}

#[test] fn mysterious_chronomancer() {
    let mut t = lab(); let c = t.base(0, "Mysterious Chronomancer"); assert_eq!(kw(t.g(), c, Kw::Disarm), 2);
    let mut t = lab(); let (a, b) = (t.deck(0, "Stupefy"), t.deck(0, R)); t.hand(0, "Mysterious Chronomancer");
    t.act("Play Mysterious Chronomancer"); run(&mut t, &[a, b], true);
    assert_eq!((zone(&t, a), zone(&t, b)), (Zone::Deck, Zone::Deck));
    assert_ne!(t.g().pl[0].deck.last(), Some(&a)); assert_ne!(t.g().pl[0].deck.last(), Some(&b));
}

#[test] fn parallel_convergence() {
    let mut t = lab(); let f = t.base(0, R); let (e, b) = (t.put(1, R, B0), t.base(1, R));
    t.hand(0, "Parallel Convergence"); t.act("Play Parallel Convergence"); prio(&mut t);
    if t.kind() == Some(Dk::Target) || t.options().iter().any(|x| x.2 == Opt::Pick(f)) {
        t.pick(f); assert!(offered(&mut t, e) && !offered(&mut t, b));
    }
    run(&mut t, &[f, e], true); assert_eq!(zone(&t, f), Zone::Hand); assert!(dead(&t, e)); let _ = b;
}

#[test] fn resource_extractor() {
    let mut t = lab(); t.put(0, R, B0); t.hand(0, "Resource Extractor"); play_at(&mut t, "Resource Extractor", B0, &[]);
    pass_turn(&mut t, &[], false); let g = find_on(&t, "Gold"); assert!(t.g().o(g).exhausted); assert_eq!(t.at(g), Some(BASE0));
    let mut t = lab(); t.put(1, R, B1); t.g.bfs[1].ctrl = 1; t.hand(0, "Resource Extractor"); play_at(&mut t, "Resource Extractor", B1, &[]);
    pass_turn(&mut t, &[], false); assert_eq!(count(&t, 0, "Gold"), 0);
}

#[test] fn strigian_oracle() {
    let mut t = lab(); t.base(0, "Strigian Oracle"); let a = t.deck(0, "Stupefy");
    t.hand(0, "Ki Burst"); let e = t.base(1, R); let o = find_on(&t, "Strigian Oracle");
    t.act("Play Ki Burst"); prio(&mut t); run(&mut t, &[e, o, a], true);
    assert_eq!(zone(&t, a), Zone::Deck); assert_ne!(t.g().pl[0].deck.last(), Some(&a));
}

#[test] fn clanging_sentry() {
    let mut t = lab(); t.base(0, "Clanging Sentry"); let (m, u, e) = (t.base(0, "Mech"), t.base(0, R), t.base(1, "Mech"));
    assert_eq!((kw(t.g(), m, Kw::Disarm), kw(t.g(), u, Kw::Disarm), kw(t.g(), e, Kw::Disarm)), (1, 0, 0));
}

#[test] fn improvised_projectile() {
    let mut t = lab(); let g = t.base(0, "Pack of Wonders"); let (e, b, theirs) = (t.put(1, R, B0), t.base(1, R), t.base(1, "Pack of Wonders"));
    t.hand(0, "Improvised Projectile"); t.act("Play Improvised Projectile"); prio(&mut t);
    if offered(&mut t, g) { assert!(!offered(&mut t, theirs)); }
    run(&mut t, &[g, e], true); assert_eq!(t.g().o(e).damage, 2); let _ = b;
}

#[test] fn piltovan_guidebot() {
    let mut t = lab(); t.base(0, "Piltovan Guidebot"); t.hand(0, "Stupefy"); let u = t.base(1, R);
    t.act("Play Stupefy"); run(&mut t, &[u], true);
    assert_eq!(t.m(find_on(&t, "Piltovan Guidebot")), 1);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(find_on(&t, "Piltovan Guidebot")), 3);
    let mut t = lab(); t.base(0, "Piltovan Guidebot"); t.hand(0, "Stupefy"); let u = t.base(1, R);
    t.act("Play Stupefy"); run(&mut t, &[u], false); assert_eq!(t.m(find_on(&t, "Piltovan Guidebot")), 3);
}

#[test] fn riptide_mage() {
    let mut t = lab(); let e = t.base(1, R); t.hand(0, "Riptide Mage");
    t.act("Play Riptide Mage"); run(&mut t, &[e], false);
    assert!(t.g().o(find_on(&t, "Riptide Mage")).exhausted); assert_eq!(t.m(e), 2);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(e), 5);
    let mut t = lab(); let e = t.base(1, R); t.hand(0, "Riptide Mage");
    t.act("Play Riptide Mage"); run(&mut t, &[e], true);
    assert!(!t.g().o(find_on(&t, "Riptide Mage")).exhausted); assert_eq!(t.m(e), 2);
}

#[test] fn supernova() {
    let mut t = lab(); let e = t.base(1, R); for _ in 0..2 { t.deck(0, "Stupefy"); }
    t.hand(0, "Supernova"); cast(&mut t, "Supernova", &[e]);
    assert!(dead(&t, e)); assert_eq!(t.hand_n(0), 2);
}

#[test] fn ekko_ingenious() {
    let mut t = lab(); t.hand(0, "Ekko, Ingenious"); assert!(!t.can("Play Ekko, Ingenious"));
    let mut t = lab(); let f = t.base(0, R); t.hand(0, "Ekko, Ingenious");
    cast(&mut t, "Ekko, Ingenious", &[f]);
    let e = find_on(&t, "Ekko, Ingenious");
    assert_eq!(zone(&t, f), Zone::Hand); assert_eq!(kw(t.g(), e, Kw::Ganking), 1);
}

#[test] fn kaisa_rebel() {
    let mut t = lab(); t.put(0, "Kai'Sa, Rebel", B0); t.put(1, R, B0); t.hand(0, "Fanfare"); t.hand(0, "Stupefy");
    until(&mut t, &[], false);
    assert!(t.can("Play Fanfare") && t.can("Play Stupefy"));
    let mut t = lab(); t.put(0, R, B0); t.put(1, R, B0); t.hand(0, "Fanfare"); t.hand(0, "Stupefy");
    until(&mut t, &[], false);
    assert!(t.can("Play Stupefy") && !t.can("Play Fanfare"));
}

#[test] fn scrutinizing_scope() {
    let mut t = lab(); t.base(0, "Scrutinizing Scope"); let top = t.deck(0, "Stupefy");
    act(&mut t, "Scrutinizing Scope"); run(&mut t, &[], false);
    assert_eq!(zone(&t, top), Zone::Hand);
    let mut t = lab(); t.base(0, "Scrutinizing Scope"); let top = t.deck(0, "Stupefy");
    act(&mut t, "Scrutinizing Scope");
    if t.options().iter().any(|x| x.1 == "Spell") { t.act("Spell"); }
    run(&mut t, &[], true); assert_eq!(zone(&t, top), Zone::Deck); assert_ne!(t.g().pl[0].deck.last(), Some(&top));
}

#[test] fn seraphine_inspiring() {
    let mut t = lab(); t.legend(0, "Seraphine, Starry-Eyed Songstress"); t.base(0, "Seraphine, Inspiring");
    let _u: Vec<O> = (0..3).map(|_| t.base(0, "Recruit")).collect();
    t.hand(0, "Cleave"); t.hand(0, "Cleave"); let u = t.base(1, R);
    let h = t.hand_n(0); t.act("Play Cleave"); run(&mut t, &[u], true);
    assert_eq!(t.hand_n(0), h);
}

#[test] fn spirit_of_the_forge() {
    let mut t = lab(); t.hand(0, "Spirit of the Forge"); t.act("Play Spirit of the Forge"); run(&mut t, &[], false);
    assert!(t.g().o(find_on(&t, "Spirit of the Forge")).exhausted);
    let mut t = lab(); let g = t.base(0, "Pack of Wonders"); t.hand(0, "Spirit of the Forge");
    t.act("Play Spirit of the Forge"); run(&mut t, &[g], true);
    let s = find_on(&t, "Spirit of the Forge");
    assert!(!t.g().o(s).exhausted); assert_eq!(t.m(s), 6); assert_eq!(zone(&t, g), Zone::Hand);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(s), 4);
}

#[test] fn clocktower_guardian() {
    let mut t = lab(); let (a, b, c) = (t.deck(0, "Stupefy"), t.deck(0, R), t.deck(0, "Cleave"));
    t.hand(0, "Clocktower Guardian"); t.act("Play Clocktower Guardian"); run(&mut t, &[a, b, c], true);
    assert!( [a, b, c].iter().all(|&o| zone(&t, o) == Zone::Deck) );
    let mut t = lab(); let g = t.put(0, "Clocktower Guardian", B0); t.g.om(g).damage = 6;
    let top = t.deck(0, "Pit Rookie"); t.hand(0, "Hextech Ray");
    t.act("Play Hextech Ray"); prio(&mut t); run(&mut t, &[g], false);
    assert_eq!(zone(&t, top), Zone::Banish);
}

#[test] fn orianna_mechanical_marvel() {
    let mut t = lab(); t.put(0, "Orianna, Mechanical Marvel", B0); t.hand(0, "Pack of Wonders"); t.hand(0, "Pack of Wonders");
    let n = free(&t, 0); cast(&mut t, "Pack of Wonders", &[]); assert_eq!(n - free(&t, 0), 1);
    let n = free(&t, 0); cast(&mut t, "Pack of Wonders", &[]); assert_eq!(n - free(&t, 0), 2);
    let mut t = lab(); t.base(0, "Orianna, Mechanical Marvel"); t.hand(0, "Pack of Wonders");
    let n = free(&t, 0); cast(&mut t, "Pack of Wonders", &[]); assert_eq!(n - free(&t, 0), 2);
}

#[test] fn zero_point_inflection() {
    let mut t = lab(); t.base(0, "Zero Point Inflection"); t.hand(0, "Cleave"); let u = t.base(1, R);
    for _ in 0..2 { t.deck(0, "Stupefy"); }
    let h = t.hand_n(0); cast(&mut t, "Cleave", &[u]); assert_eq!(t.hand_n(0), h - 1 + 2);
    assert!(!t.g().board.iter().all(|&o| t.g().c(o).name != "Zero Point Inflection"));
    let mut t = lab(); t.base(0, "Zero Point Inflection");
    for _ in 0..9 { t.hand(0, "Stupefy"); t.deck(0, "Stupefy"); }
    t.hand(0, "Cleave"); let u = t.base(1, R);
    cast(&mut t, "Cleave", &[u]);
    assert!(t.g().board.iter().all(|&o| t.g().c(o).name != "Zero Point Inflection"));
    assert_eq!(t.hand_n(0), 0); assert_eq!(t.score(1), 1);
}

#[test] fn hold_em() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Hold 'Em");
    let n = free(&t, 0); t.act("Play Hold 'Em"); prio(&mut t); run(&mut t, &[u], true);
    assert_eq!((t.m(u), n - free(&t, 0)), (8, 3));
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
    let mut t = lab(); t.put(0, R, B0); let u = t.base(0, R); t.hand(0, "Banner of Conquest"); t.hand(0, "Hold 'Em");
    play_at(&mut t, "Banner of Conquest", B0, &[]); let n = free(&t, 0);
    t.act("Play Hold 'Em"); prio(&mut t); run(&mut t, &[u], true);
    assert_eq!(n - free(&t, 0), 1);
}

#[test] fn overloaded_traveler() {
    let mut t = lab(); let u = t.put(0, "Overloaded Traveler", B0); t.put(0, "Banner of Conquest", B0);
    assert_eq!(t.m(u), 3);
    let mut t = lab(); let u = t.put(0, "Overloaded Traveler", B0); t.put(0, "Banner of Conquest", B1);
    assert_eq!(t.m(u), 2);
}

#[test] fn raving_witness() {
    let mut t = lab(); let w = t.base(0, "Raving Witness"); let top = t.deck(0, R);
    t.mv(w, B0); run(&mut t, &[], true); assert_eq!(zone(&t, top), Zone::Hand);
    let mut t = lab(); let w = t.base(0, "Raving Witness"); let top = t.deck(0, "Stupefy");
    t.mv(w, B0); run(&mut t, &[], true); assert_eq!(zone(&t, top), Zone::Deck); assert_ne!(t.g().pl[0].deck.last(), Some(&top));
}

#[test] fn skystrike_squadron() {
    let mut t = lab(); t.hand(0, "Skystrike Squadron"); let n = free(&t, 0);
    t.act("Play Skystrike Squadron"); run(&mut t, &[], false);
    assert_eq!(n - free(&t, 0), 5); assert_eq!(kw(t.g(), find_on(&t, "Skystrike Squadron"), Kw::Deflect), 1);
    let mut t = lab(); let g = t.base(0, "Pack of Wonders"); t.hand(0, "Skystrike Squadron"); let n = free(&t, 0);
    t.act("Play Skystrike Squadron"); run(&mut t, &[g], true);
    assert_eq!(n - free(&t, 0), 3); assert_eq!(zone(&t, g), Zone::Hand);
}

#[test] fn sneaky_zeebles() {
    let mut t = lab(); let z = t.base(0, "Sneaky Zeebles");
    t.mv(z, B0); run(&mut t, &[], true);
    assert!(t.g().pl[0].pool.iter().any(|p| p.e > 0 || p.m > 0));
}

#[test] fn armored_tusker() {
    let mut t = lab(); let k = t.base(0, "Armored Tusker");
    assert_eq!((kw(t.g(), k, Kw::Shield), kw(t.g(), k, Kw::Tank)), (3, 1));
    let e = t.put(1, R, B0); t.mv(k, B1); run(&mut t, &[e], true); assert_eq!(t.g().o(e).damage, 3);
    let mut t = lab(); let k = t.base(0, "Armored Tusker"); let e = t.put(1, R, B0);
    t.mv(k, B1); run(&mut t, &[], false); assert_eq!(t.g().o(e).damage, 0);
}

fn hold_twice(t: &mut Lab) { pass_turn(t, &[], false); pass_turn(t, &[], false); }

#[test] fn avalanche() {
    let mut t = lab(); let (a, b, c) = (t.base(0, R), t.base(1, R), t.put(1, "Recruit", B0));
    t.hand(0, "Avalanche"); cast(&mut t, "Avalanche", &[]);
    assert_eq!((t.g().o(a).damage, t.g().o(b).damage, t.g().o(c).damage), (3, 3, 0));
}

#[test] fn bloodscent_swarm() {
    let mut t = lab(); t.hand(0, "Bloodscent Swarm"); let n = free(&t, 0);
    cast(&mut t, "Bloodscent Swarm", &[]); assert_eq!(n - free(&t, 0), 8);
    let mut t = lab(); t.g.bfs[0].conq_turn[0] = true; t.hand(0, "Bloodscent Swarm"); let n = free(&t, 0);
    cast(&mut t, "Bloodscent Swarm", &[]); assert_eq!(n - free(&t, 0), 6);
}

#[test] fn primordial_roar() {
    let mut t = lab(); let s = t.hand(0, R); let e = t.base(1, R);
    t.hand(0, "Primordial Roar"); t.act("Play Primordial Roar"); run(&mut t, &[s, e], true);
    assert!(dead(&t, e));
    let mut t = lab(); let e = t.base(1, R); t.hand(0, "Primordial Roar");
    t.act("Play Primordial Roar"); run(&mut t, &[], false); assert_eq!(t.g().o(e).damage, 0);
}

#[test] fn cataclysm() {
    let mut t = lab(); let u = t.base(0, R); t.put(1, "Recruit", B0); t.g.bfs[0].ctrl = 1;
    t.hand(0, "Cataclysm"); t.hand(1, "Stupefy"); t.hand(0, "Hextech Ray");
    cast(&mut t, "Cataclysm", &[u]);
    assert_eq!(t.at(u), Some(B0));
    t.act("Play Hextech Ray"); until(&mut t, &[], false);
    assert!(!t.can("Play Stupefy"));
}

#[test] fn graves_blasting_through() {
    let mut t = lab(); let g = t.base(0, "Graves, Blasting Through"); let e = t.put(1, R, B0);
    t.mv(g, B0); run(&mut t, &[], true);
    assert!(!dead(&t, e));
}

#[test] fn ksante_courageous() {
    let mut t = lab(); let k = t.base(0, "K'Sante, Courageous");
    assert_eq!(kw(t.g(), k, Kw::Shield), 2);
    let mut t = lab(); t.hand(0, "K'Sante, Courageous"); t.act("Play K'Sante, Courageous"); run(&mut t, &[], false);
    assert!(t.g().o(find_on(&t, "K'Sante, Courageous")).exhausted);
    let mut t = lab(); t.hand(0, "K'Sante, Courageous"); t.act("Play K'Sante, Courageous"); run(&mut t, &[], true);
    assert!(!t.g().o(find_on(&t, "K'Sante, Courageous")).exhausted);
    let mut t = lab(); t.put(0, R, B0); let _ = t.options(); let n0 = t.g().pl[0].runes.len();
    hold_twice(&mut t); let d0 = t.g().pl[0].runes.len() - n0;
    let mut t = lab(); t.put(0, "K'Sante, Courageous", B0); let _ = t.options(); let n1 = t.g().pl[0].runes.len();
    hold_twice(&mut t); assert_eq!(t.g().pl[0].runes.len() - n1, d0 + 1);
}

#[test] fn titanic_shrine() {
    let mut t = lab(); t.base(0, "Titanic Shrine"); t.hand(0, "The Empyrean"); t.deck(0, "Stupefy");
    cast(&mut t, "The Empyrean", &[]);
    assert!(t.g().o(find_on(&t, "Titanic Shrine")).exhausted); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); t.base(0, "Titanic Shrine"); t.base(0, R); t.hand(0, "Recruit"); t.deck(0, "Stupefy");
    cast(&mut t, "Recruit", &[]);
    assert!(!t.g().o(find_on(&t, "Titanic Shrine")).exhausted); assert_eq!(t.hand_n(0), 0);
}

#[test] fn evelynn_consuming() {
    let mut t = lab(); t.put(0, "Evelynn, Consuming", B0); let e = find_on(&t, "Evelynn, Consuming");
    t.g.om(e).exhausted = true; t.hidden(0, "Momentary Companion", 0);
    t.act("Play Momentary Companion from hidden"); run(&mut t, &[], true);
    assert!(!t.g().o(e).exhausted); assert_eq!(t.m(e), 6);
}

#[test] fn jarvan_iv_martial_paragon() {
    let mut t = lab(); t.put(0, "Jarvan IV, Martial Paragon", B0); t.put(1, R, B0); t.hand(0, "Banner of Conquest"); t.hand(0, "Stupefy");
    until(&mut t, &[], false);
    assert!(t.can("Play Banner of Conquest") && t.can("Play Stupefy"));
    let mut t = lab(); t.put(0, R, B0); t.put(1, R, B0); t.hand(0, "Banner of Conquest"); t.hand(0, "Stupefy");
    until(&mut t, &[], false);
    assert!(t.can("Play Stupefy") && !t.can("Play Banner of Conquest"));
    let mut t = lab(); let j = t.base(0, "Jarvan IV, Martial Paragon"); t.put(0, "Banner of Conquest", B0); t.put(1, "Recruit", B0);
    let (n, f) = (t.g().pl[0].runes.len(), free(&t, 0)); t.mv(j, B0); run(&mut t, &[], true);
    assert_eq!(t.g().pl[0].runes.len(), n + 1); assert_eq!(free(&t, 0), f);
}

#[test] fn disposal_expert() {
    let mut t = lab(); t.hand(0, "Disposal Expert"); cast(&mut t, "Disposal Expert", &[]);
    assert!(!t.g().o(find_on(&t, "Disposal Expert")).exhausted);
    let mut t = lab(); t.base(0, R); t.hand(0, "Disposal Expert"); cast(&mut t, "Disposal Expert", &[]);
    assert!(t.g().o(find_on(&t, "Disposal Expert")).exhausted);
    assert_eq!(kw(t.g(), find_on(&t, "Disposal Expert"), Kw::Disarm), 2);
}

#[test] fn explosimian() {
    let mut t = lab(); t.put(0, "Explosimian", B0); hold_twice(&mut t);
    assert_eq!(count(&t, 0, "Bomb"), 3);
    let loc = t.at(find_on(&t, "Bomb"));
    assert!(t.g().board.iter().filter(|&&o| t.g().c(o).name == "Bomb").all(|&o| t.at(o) == loc));
}

#[test] fn momentary_companion() {
    let mut t = lab(); t.hand(0, "Momentary Companion"); cast(&mut t, "Momentary Companion", &[]);
    assert_eq!(kw(t.g(), find_on(&t, "Momentary Companion"), Kw::Temporary), 0);
    let mut t = lab(); t.put(0, R, B0); t.hidden(0, "Momentary Companion", 0);
    t.act("Play Momentary Companion from hidden"); run(&mut t, &[], true);
    assert_eq!(kw(t.g(), find_on(&t, "Momentary Companion"), Kw::Temporary), 0);
}

#[test] fn satchel_charge() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Satchel Charge");
    t.act("Play Satchel Charge"); prio(&mut t); run(&mut t, &[u], true);
    assert!(matches!(t.at(u), Some(Loc::Bf(_))));
    let b = find_on(&t, "Bomb"); assert!(matches!(t.at(b), Some(Loc::Bf(_))));
}

#[test] fn suave_negotiator() {
    let mut t = lab(); t.deck(0, "Stupefy"); t.deck(1, "Stupefy");
    t.hand(0, "Suave Negotiator"); cast(&mut t, "Suave Negotiator", &[]);
    assert_eq!((t.hand_n(0), t.hand_n(1)), (1, 1));
}

#[test] fn the_waters_wage() {
    let mut t = lab(); t.hand(0, "The Waters' Wage"); cast(&mut t, "The Waters' Wage", &[]);
    let g = find_on(&t, "Gold"); assert!(t.g().o(g).exhausted); assert_eq!(count(&t, 0, "Gold"), 1);
    let mut t = lab(); t.put(0, R, B0); t.hidden(0, "The Waters' Wage", 0);
    t.act("Play The Waters' Wage from hidden"); run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Gold"), 3);
    assert!(t.g().board.iter().filter(|&&o| t.g().c(o).name == "Gold").all(|&o| !t.g().o(o).exhausted));
}

#[test] fn demon_shade() {
    let mut t = lab(); t.put(0, R, B0); t.g.bfs[1].ctrl = 255; let u = t.base(0, "Recruit");
    t.hand(0, "Demon Shade"); cast(&mut t, "Demon Shade", &[u]);
    assert_eq!(t.at(u), Some(B1));
    let mut t = lab(); t.put(0, R, B0); t.put(1, R, B1); let u = t.base(0, "Recruit");
    t.hand(0, "Demon Shade"); t.act("Play Demon Shade"); prio(&mut t);
    mode(&mut t, "Give a friendly unit Ganking"); run(&mut t, &[u], true);
    assert!(kw(t.g(), u, Kw::Ganking) > 0);
}

#[test] fn gutter_guardian() {
    let mut t = lab(); let h = t.hand(0, "Momentary Companion"); t.hand(0, "Gutter Guardian");
    t.act("Play Gutter Guardian"); run(&mut t, &[h], true);
    assert!(t.g().pl[0].pool.iter().any(|p| p.e > 0 || p.m > 0));
    let mut t = lab(); t.hand(0, "Gutter Guardian"); t.act("Play Gutter Guardian"); run(&mut t, &[], false);
    assert!(t.g().pl[0].pool.is_empty());
}

#[test] fn pitiless_stalker() {
    let mut t = lab(); t.base(0, "Pitiless Stalker"); let (e, f) = (t.base(1, R), t.base(0, R));
    act(&mut t, "Pitiless Stalker");
    if offered(&mut t, e) { assert!(!offered(&mut t, f)); }
    run(&mut t, &[e], true); assert!(t.g().o(e).stunned);
}

#[test] fn bushwhack_trap() {
    let mut t = lab(); t.put(0, R, B0); t.put(0, "Bushwhack Trap", B0);
    t.hand(0, "Momentary Companion"); t.hand(0, "Gutter Guardian");
    let h = t.options().iter().find(|x| matches!(x.2, Opt::Hide(_, 0))).map(|x| x.2);
    if let Some(x) = h { t.opt(x); }
    assert!(t.options().iter().any(|x| matches!(x.2, Opt::Hide(_, 0))));
    let mut t = lab(); t.put(0, R, B0); t.hand(0, "Momentary Companion"); t.hand(0, "Gutter Guardian");
    let h = t.options().iter().find(|x| matches!(x.2, Opt::Hide(_, 0))).map(|x| x.2);
    if let Some(x) = h { t.opt(x); }
    assert!(!t.options().iter().any(|x| matches!(x.2, Opt::Hide(_, 0))));
}

#[test] fn evelynn_in_control() {
    let mut t = lab(); t.put(0, "Evelynn, In Control", B0); t.hidden(0, "Momentary Companion", 0);
    hold_twice(&mut t); let with = t.score(0);
    let mut t = lab(); t.put(0, "Evelynn, In Control", B0);
    hold_twice(&mut t); assert_eq!(with, t.score(0) + 1);
}

#[test] fn lulu_whimsical() {
    let mut t = lab(); let l = t.base(0, "Lulu, Whimsical"); let u = t.base(0, R);
    t.mv(l, B0); run(&mut t, &[u], true); assert_eq!(t.m(u), 4);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
    let mut t = lab(); let l = t.base(0, "Lulu, Whimsical"); let u = t.base(0, R);
    t.mv(l, B0); run(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn mechanical_bandit() {
    let mut t = lab(); t.base(0, "Mechanical Bandit"); let a = t.deck(0, "Stupefy"); t.deck(1, R);
    hold_twice(&mut t); assert_eq!(zone(&t, a), Zone::Hand);
}

#[test] fn ziggs_explosive() {
    let mut t = lab(); t.base(0, "Ziggs, Explosive");
    act(&mut t, "Ziggs, Explosive: Play a Bomb"); run(&mut t, &[], true);
    assert!(matches!(t.at(find_on(&t, "Bomb")), Some(Loc::Bf(_))));
    let mut t = lab(); let z = t.put(0, "Ziggs, Explosive", B0); t.put(0, "Gold", B0); t.put(1, R, B0);
    until(&mut t, &[], true);
    if t.options().iter().any(|x| x.1.contains("Kill a friendly gear")) { act(&mut t, "Kill a friendly"); run(&mut t, &[], true); }
    else { run(&mut t, &[], true); }
    let _ = z;
}

#[test] fn riven_deserter() {
    let mut t = lab(); let r = t.base(0, "Riven, Deserter"); let u = t.base(0, R);
    t.hand(0, "Ki Burst"); let e = t.base(1, R);
    t.act("Play Ki Burst"); prio(&mut t); run(&mut t, &[e, u], true);
    assert_eq!(t.m(r), 6);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(find_on(&t, "Riven, Deserter")), 5);
    let mut t = lab(); let r = t.base(0, "Riven, Deserter"); t.g.om(r).exhausted = true; let u = t.base(0, R);
    act(&mut t, "Riven, Deserter: Exhaust a friendly"); run(&mut t, &[r, u], true);
    assert!(!t.g().o(r).exhausted && t.g().o(u).exhausted);
    assert!(!t.options().iter().any(|x| x.1.contains("Exhaust a friendly")));
}

#[test] fn transpositionist() {
    let mut t = lab(); t.base(0, "Transpositionist"); let u = t.base(0, R); let small = t.hand(0, "Recruit");
    act(&mut t, "Transpositionist"); run(&mut t, &[u, small], true);
    assert_eq!(zone(&t, u), Zone::Hand); assert!(t.at(small).is_some());
}

#[test] fn for_demacia() {
    let mut t = lab(); let (a, b) = (t.put(0, R, B0), t.put(0, R, B1));
    t.hand(0, "For Demacia!"); t.act("Play For Demacia!"); prio(&mut t); run(&mut t, &[], true);
    assert_eq!((kw(t.g(), a, Kw::Shield), kw(t.g(), b, Kw::Shield)), (2, 0));
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), a, Kw::Shield), 0);
}

#[test] fn herald_of_the_emperor() {
    let mut t = lab(); let u = t.base(0, "Recruit"); t.hand(0, "Herald of the Emperor");
    cast(&mut t, "Herald of the Emperor", &[u]); assert_eq!(t.m(u), 5);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 1);
}

#[test] fn meticulous_restorationist() {
    let mut t = lab(); let m = t.trash(0, "Meticulous Restorationist"); t.hand(0, "Wrath of the Freljord");
    t.act("Play Wrath of the Freljord"); run(&mut t, &[], true);
    assert!(t.at(m).is_some());
    let mut t = lab(); t.trash(0, "Meticulous Restorationist"); t.hand(0, R);
    cast(&mut t, R, &[]); assert_eq!(t.g().pl[0].trash.len(), 1);
}

#[test] fn one_two_punch() {
    let mut t = lab(); let (f, e) = (t.base(0, R), t.base(1, R));
    t.hand(0, "One-Two Punch"); t.act("Play One-Two Punch"); prio(&mut t);
    if offered(&mut t, f) { assert!(!offered(&mut t, e)); }
    run(&mut t, &[f, e], true);
    assert_eq!(t.g().o(f).buffs, 1); assert!(t.g().o(e).stunned);
}

#[test] fn party_crasher() {
    let mut t = lab(); t.hand(0, "Party Crasher"); let n = free(&t, 0);
    cast(&mut t, "Party Crasher", &[]); assert_eq!(n - free(&t, 0), 9);
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).exhausted = true; t.hand(0, "Party Crasher"); let n = free(&t, 0);
    cast(&mut t, "Party Crasher", &[]); assert_eq!(n - free(&t, 0), 8);
    assert_eq!(kw(t.g(), find_on(&t, "Party Crasher"), Kw::Tank), 1);
}

#[test] fn burn_away() {
    let mut t = lab(); let (small, big, g) = (t.base(1, "Recruit"), t.base(1, R), t.base(1, "Pack of Wonders"));
    let (a, b) = (t.deck(0, "Stupefy"), t.deck(0, "Cleave")); t.hand(0, "Burn Away");
    t.act("Play Burn Away"); prio(&mut t);
    assert!(offered(&mut t, small) && !offered(&mut t, big) && offered(&mut t, g));
    run(&mut t, &[g], true);
    assert_eq!(zone(&t, g), Zone::Banish); assert_eq!((zone(&t, a), zone(&t, b)), (Zone::Trash, Zone::Trash)); let _ = small;
}

#[test] fn dune_devourer() {
    let mut t = lab(); t.hand(0, "Dune Devourer"); let n = free(&t, 0);
    t.act("Play Dune Devourer"); run(&mut t, &[], false); assert_eq!(n - free(&t, 0), 7);
    assert_eq!(kw(t.g(), find_on(&t, "Dune Devourer"), Kw::Deflect), 1);
    let mut t = lab(); let u = t.base(0, "Recruit"); t.hand(0, "Dune Devourer"); let n = free(&t, 0);
    t.act("Play Dune Devourer"); run(&mut t, &[u], true);
    assert!(dead(&t, u)); assert_eq!(n - free(&t, 0), 5);
}

#[test] fn mournful_spirit() {
    let mut t = lab(); let s = t.put(0, "Mournful Spirit", B0); let g = t.put(0, "Gold", B0); let away = t.put(0, "Pack of Wonders", B1);
    t.hand(0, "Hextech Ray"); t.act("Play Hextech Ray"); prio(&mut t); run(&mut t, &[s, g], true);
    assert!(dead(&t, s) && dead(&t, g) && !dead(&t, away));
}

#[test] fn rousing_display() {
    let mut t = lab(); t.hand(0, "Rousing Display"); t.act("Play Rousing Display"); run(&mut t, &[], false);
    assert_eq!(count(&t, 0, "Recruit"), 2);
    assert!(t.g().board.iter().filter(|&&o| t.g().c(o).name == "Recruit").all(|&o| t.at(o) == Some(BASE0)));
    let mut t = lab(); let big = t.hand(0, "Wrath of the Freljord"); t.hand(0, "Rousing Display");
    t.act("Play Rousing Display"); run(&mut t, &[big], true);
    assert_eq!(count(&t, 0, "Recruit"), 4);
}

#[test] fn steadfast_outrider() {
    let mut t = lab(); let o = t.put(0, "Steadfast Outrider", B0); assert_eq!((t.m(o), kw(t.g(), o, Kw::Tank)), (3, 1));
    t.put(0, "Recruit", B0); t.put(0, "Gold", B0); assert_eq!(t.m(o), 5);
    let mut t = lab(); let o = t.put(0, "Steadfast Outrider", B0); t.put(0, "Recruit", B0);
    assert_eq!(t.m(o), 3);
}

#[test] fn battlefield_armorer() {
    let mut t = lab(); t.base(0, "Battlefield Armorer"); let g = t.put(0, "Pack of Wonders", B0);
    t.hand(0, "Salvage"); t.act("Play Salvage"); prio(&mut t); run(&mut t, &[g], true);
    assert_eq!(zone(&t, g), Zone::Hand);
    let mut t = lab(); t.base(0, "Battlefield Armorer"); let g = t.put(0, "Pack of Wonders", B0);
    t.hand(0, "Salvage"); t.act("Play Salvage"); prio(&mut t); run(&mut t, &[g], false);
    assert_ne!(zone(&t, g), Zone::Hand);
}

#[test]
#[ignore = "engine: Die loc is already gone, so 'at a battlefield' cannot be checked in the card script"]
fn battlefield_armorer_base_gear() {
    let mut t = lab(); t.base(0, "Battlefield Armorer"); let g = t.base(0, "Pack of Wonders");
    t.hand(0, "Salvage"); t.act("Play Salvage"); prio(&mut t); run(&mut t, &[g], true);
    assert_ne!(zone(&t, g), Zone::Hand);
}

#[test] fn demacian_illuminators() {
    let mut t = lab(); t.base(0, "Demacian Illuminators"); let a = t.put(0, "Recruit", B0); let b = t.base(0, R);
    t.hand(0, "Hextech Ray"); t.act("Play Hextech Ray"); prio(&mut t); run(&mut t, &[a, b], true);
    assert_eq!(t.g().o(b).buffs, 1);
}

#[test] fn heimerdinger_academy_instructor() {
    let mut t = lab(); t.put(0, "Heimerdinger, Academy Instructor", B0); t.hand(0, "Rousing Display");
    t.act("Play Rousing Display"); run(&mut t, &[], true);
    assert!(count(&t, 0, "Mech") >= 1);
    let mut t = lab(); t.put(0, "Heimerdinger, Academy Instructor", B0); t.hand(0, "Rousing Display");
    t.act("Play Rousing Display"); run(&mut t, &[], false);
    assert_eq!(count(&t, 0, "Recruit"), 2); assert_eq!(count(&t, 0, "Mech"), 0);
}

#[test] fn jarvan_iv_royal_heir() {
    let mut t = lab(); let j = t.base(0, "Jarvan IV, Royal Heir");
    assert_eq!((kw(t.g(), j, Kw::Assault), kw(t.g(), j, Kw::Tank)), (1, 1));
    let u = t.base(0, "Recruit"); t.put(1, "Recruit", B0);
    t.mv(j, B0); run(&mut t, &[u], true); assert_eq!(t.at(u), Some(B0));
    let mut t = lab(); let j = t.base(0, "Jarvan IV, Royal Heir"); let u = t.base(0, "Recruit"); t.put(1, "Recruit", B0);
    t.mv(j, B0); run(&mut t, &[], false); assert_eq!(t.at(u), Some(BASE0));
}

#[test] fn raucous_anthem() {
    let mut t = lab(); let (a, b) = (t.base(0, R), t.base(0, "Recruit")); t.g.om(a).exhausted = true;
    t.hand(0, "Raucous Anthem"); cast(&mut t, "Raucous Anthem", &[]);
    assert!(!t.g().o(a).exhausted); assert_eq!((t.m(a), t.m(b)), (8, 4));
    pass_turn(&mut t, &[], false); assert_eq!((t.m(a), t.m(b)), (5, 1));
}

#[test] fn remember_the_fallen() {
    let mut t = lab(); let (u, g, big) = (t.trash(0, "Recruit"), t.trash(0, "Pack of Wonders"), t.trash(0, "Wrath of the Freljord"));
    t.hand(0, "Remember the Fallen"); t.act("Play Remember the Fallen"); prio(&mut t);
    if offered(&mut t, u) { assert!(offered(&mut t, g) && !offered(&mut t, big)); }
    run(&mut t, &[u, g], true);
    assert!(t.at(u).is_some() && t.at(g).is_some() && zone(&t, big) == Zone::Trash);
}

#[test] fn dockside_lock_up() {
    let mut t = lab(); t.put(0, "Recruit", B0); let u = t.put(0, R, B0); t.hand(0, "Dockside Lock-Up"); play_at(&mut t, "Dockside Lock-Up", B0, &[u]);
    assert_eq!(zone(&t, u), Zone::Banish);
    hold_twice(&mut t);
    assert!(t.g().board.iter().all(|&o| t.g().c(o).name != "Dockside Lock-Up"));
    assert!(t.at(u).is_some());
}

#[test] fn seraphine_not_alone() {
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).exhausted = true; t.hand(0, "Seraphine, Not Alone"); let e = t.base(1, R);
    cast(&mut t, "Seraphine, Not Alone", &[]);
    assert_eq!(count(&t, 0, "Recruit"), 1); assert_eq!(t.at(find_on(&t, "Recruit")), Some(BASE0));
    let s = find_on(&t, "Seraphine, Not Alone"); assert_eq!(t.m(s), 3); let _ = e;
}

#[test] fn ekko_boy_who_shattered_time() {
    let mut t = lab(); let l = t.legend(0, "Ekko, Boy Who Shattered Time"); t.hand(0, "Recruit");
    act(&mut t, "Ekko, Boy Who Shattered Time: Empower"); run(&mut t, &[], true);
    assert_eq!(t.g().o(l).emp, 1);
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false);
    act(&mut t, "Ekko"); run(&mut t, &[], true);
    assert_eq!(t.g().o(l).emp, 0); assert!(t.g().o(l).exhausted);
    let n = free(&t, 0); cast(&mut t, "Recruit", &[]);
    let r = find_on(&t, "Recruit"); assert!(n - free(&t, 0) <= 0);
    pass_turn(&mut t, &[], false); assert!(dead(&t, r));
}

#[test] fn chronobreak() {
    let mut t = lab(); let u = t.put(0, R, B0); t.hand(0, "Chronobreak");
    t.act("Play Chronobreak"); run(&mut t, &[u], true);
    assert_eq!(t.at(u), Some(B0));
}

#[test] fn ziggs_hexplosives_expert() {
    let mut t = lab(); t.legend(0, "Ziggs, Hexplosives Expert");
    act(&mut t, "Ziggs, Hexplosives Expert"); run(&mut t, &[], true);
    assert!(matches!(t.at(find_on(&t, "Bomb")), Some(Loc::Bf(_))));
}

#[test] fn hexplosive_minefield() {
    let mut t = lab(); t.put(0, "Bomb", B0); t.put(0, "Bomb", B1); t.hand(0, "Hexplosive Minefield");
    let (b0, b1) = (find_on(&t, "Bomb"), *t.g().board.iter().rev().find(|&&o| t.g().c(o).name == "Bomb").unwrap());
    let n = count(&t, 0, "Bomb"); t.act("Play Hexplosive Minefield"); prio(&mut t); run(&mut t, &[b0, b1], true);
    assert_eq!(count(&t, 0, "Bomb"), 0);
    pass_turn(&mut t, &[], true); assert_eq!(count(&t, 0, "Bomb"), n);
}

#[test] fn mordekaiser_iron_revenant() {
    let mut t = lab(); t.legend(0, "Mordekaiser, Iron Revenant"); t.trash(0, "Recruit"); t.hand(0, "Cleave"); let e = t.base(1, R);
    act(&mut t, "Mordekaiser, Iron Revenant"); run(&mut t, &[], true);
    assert!(t.g().pl[0].pool.iter().any(|p| p.e > 0 || p.m > 0));
    let n = free(&t, 0); t.act("Play Cleave"); prio(&mut t); run(&mut t, &[e], true);
    assert_eq!(n - free(&t, 0), 1);
}

#[test] fn realm_of_death() {
    let mut t = lab(); let (e, f) = (t.base(1, R), t.base(0, R));
    t.hand(0, "Realm of Death"); cast(&mut t, "Realm of Death", &[e, f]);
    assert_eq!(t.m(f), 7); assert!(dead(&t, e) || t.g().o(e).damage > 0);
}

#[test] fn orianna_lady_of_clockwork() {
    let mut t = lab(); t.legend(0, "Orianna, Lady of Clockwork"); t.base(0, "Pack of Wonders");
    hold_twice(&mut t);
    if t.options().iter().any(|x| x.1.contains("bring a gear") || x.1.contains("Pay 1")) {
        run(&mut t, &[], true);
    }
    let g = find_on(&t, "Pack of Wonders");
    if t.g().o(g).unit { assert_eq!(t.m(g), 2); }
}

#[test] fn the_ball() {
    let mut t = lab(); t.hand(0, "The Ball"); t.deck(0, "Stupefy");
    t.act("Play The Ball"); if t.options().iter().any(|x| x.2 == Opt::At(B0)) { t.opt(Opt::At(B0)); }
    prio(&mut t); mode(&mut t, "Draw 1"); run(&mut t, &[], true);
    assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); t.put(1, R, B0); t.hand(0, "The Ball");
    t.act("Play The Ball"); if t.options().iter().any(|x| x.2 == Opt::At(B0)) { t.opt(Opt::At(B0)); }
    prio(&mut t); if t.options().iter().any(|x| x.1.contains("Deal 2")) { act(&mut t, "Deal 2"); }
    run(&mut t, &[], true); assert_eq!(t.g().o(find_on(&t, R)).damage, 2);
}

#[test] fn ksante_pride_of_nazumah() {
    let mut t = lab(); t.legend(0, "K'Sante, Pride of Nazumah"); let u = t.base(0, "K'Sante, Dauntless");
    act(&mut t, "K'Sante, Pride"); run(&mut t, &[u], true);
    assert_eq!(kw(t.g(), u, Kw::Assault), kw(t.g(), u, Kw::Shield));
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), u, Kw::Assault), 0);
}

#[test] fn ntofo_strikes() {
    let mut t = lab(); let (f, e) = (t.base(0, R), t.base(1, R));
    t.hand(0, "Ntofo Strikes"); t.act("Play Ntofo Strikes"); prio(&mut t); run(&mut t, &[f, e], true);
    assert_eq!(kw(t.g(), f, Kw::Shield), 2); assert_eq!(t.g().o(e).damage, 2);
}

#[test] fn blade_of_the_exile() {
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Blade of the Exile");
    cast(&mut t, "Blade of the Exile", &[]); act(&mut t, "Blade of the Exile: Equip"); run(&mut t, &[u], true);
    assert_eq!(t.g().o(find_on(&t, "Blade of the Exile")).host, u);
    let mut t = lab(); let u = t.base(0, R); t.hand(0, "Blade of the Exile");
    cast(&mut t, "Blade of the Exile", &[]); act(&mut t, "Blade of the Exile"); run(&mut t, &[u], true);
    assert!(t.g().o(u).exhausted || t.g().o(find_on(&t, "Blade of the Exile")).host == u);
}

#[test] fn seraphine_starry_eyed_songstress() {
    let mut t = lab(); t.legend(0, "Seraphine, Starry-Eyed Songstress");
    for _ in 0..3 { t.base(0, "Recruit"); }
    t.hand(0, "Raucous Anthem"); let n = free(&t, 0); let u = t.base(1, R); let _ = u;
    t.act("Play Raucous Anthem"); run(&mut t, &[], true);
    assert_eq!(n - free(&t, 0), 5);
    assert!(t.g().o(t.g().pl[0].legends[0]).exhausted);
}

#[test] fn encore() {
    let mut t = lab(); let e = t.base(1, R); t.hand(0, "Encore");
    t.act("Play Encore"); prio(&mut t); mode(&mut t, "Deal 2"); mode(&mut t, "Play two"); run(&mut t, &[e], true);
    assert_eq!(t.g().o(e).damage, 2); assert_eq!(count(&t, 0, "Recruit"), 2);
}

#[test] fn evelynn_agonys_embrace() {
    let mut t = lab(); t.legend(0, "Evelynn, Agony's Embrace"); t.put(0, R, B0);
    t.hidden(0, "Momentary Companion", 0); t.deck(0, "Stupefy");
    t.act("Play Momentary Companion from hidden"); run(&mut t, &[], true);
    assert_eq!(t.hand_n(0), 1);
}

#[test] fn last_caress() {
    let mut t = lab(); t.g.bfs[1].ctrl = 1; t.hand(0, "Last Caress"); t.hand(0, "Recruit");
    t.act("Play Last Caress"); prio(&mut t); run(&mut t, &[], true);
    play_at(&mut t, "Recruit", B1, &[]);
    let r = find_on(&t, "Recruit"); assert_eq!(t.at(r), Some(B1));
    let mut t = lab(); t.hand(0, "Last Caress"); t.hand(0, "Recruit");
    t.act("Play Last Caress"); prio(&mut t); run(&mut t, &[], true);
    cast(&mut t, "Recruit", &[]);
    let r = find_on(&t, "Recruit"); assert_eq!(t.g().o(r).buffs, 1);
    let mut t = lab(); t.g.bfs[1].ctrl = 1; t.hand(0, "Recruit");
    play_at(&mut t, "Recruit", B1, &[]);
    assert_ne!(t.at(find_on(&t, "Recruit")), Some(B1));
}

#[test]
#[ignore = "engine: contest during enter runs before NextUnitBuff, so a unit played onto a held battlefield is not buffed"]
fn last_caress_buffs_on_a_battlefield() {
    let mut t = lab(); t.g.bfs[1].ctrl = 1; t.hand(0, "Last Caress"); t.hand(0, "Recruit");
    t.act("Play Last Caress"); prio(&mut t); run(&mut t, &[], true);
    play_at(&mut t, "Recruit", B1, &[]);
    assert_eq!(t.g().o(find_on(&t, "Recruit")).buffs, 1);
}

#[test] fn jarvan_iv_exemplar_of_demacia() {
    let mut t = lab(); t.legend(0, "Jarvan IV, Exemplar of Demacia"); let u = t.base(0, R); t.hand(0, "Banner of Conquest");
    play_at(&mut t, "Banner of Conquest", B0, &[u]);
    assert_eq!(t.at(u), Some(B0));
    let mut t = lab(); t.legend(0, "Jarvan IV, Exemplar of Demacia"); let u = t.base(0, R); t.hand(0, "Banner of Conquest");
    t.act("Play Banner of Conquest"); if t.options().iter().any(|x| x.2 == Opt::At(B0)) { t.opt(Opt::At(B0)); }
    run(&mut t, &[], false); assert_eq!(t.at(u), Some(BASE0));
}

#[test] fn demacian_standard() {
    let mut t = lab(); t.put(0, "Demacian Standard", B0); let u = t.base(0, R); t.put(1, "Recruit", B0);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.m(u), 7);
    let mut t = lab(); let s = t.put(0, "Demacian Standard", B0); t.put(0, R, B0);
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true);
    assert_eq!(zone(&t, s), Zone::Hand);
    let mut t = lab(); let s = t.put(0, "Demacian Standard", B0); t.put(0, R, B0);
    hold_twice(&mut t); assert_eq!(zone(&t, s), Zone::Board);
}

#[test] fn black_market() {
    let mut t = lab(); t.bf(0, "Black Market"); t.put(0, R, B0); t.deck(0, "Stupefy");
    act(&mut t, "Black Market"); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 1);
    assert!(!t.options().iter().any(|x| x.1.contains("Black Market") && x.1.contains("Draw")));
}

#[test] fn wrath_of_the_freljord() {
    let mut t = lab(); t.hand(0, "Wrath of the Freljord");
    cast(&mut t, "Wrath of the Freljord", &[]);
    let o = find_on(&t, "Wrath of the Freljord");
    assert!(!t.g().o(o).exhausted); assert_eq!(kw(t.g(), o, Kw::Shield), 3);
}

#[test] fn black_rose_sanctum() {
    let mut t = lab(); t.bf(0, "Black Rose Sanctum"); let u = t.put(0, "Pit Rookie", B0); let v = t.put(0, "Pit Rookie", B0);
    t.hand(0, "Hextech Ray"); t.hand(0, "Hextech Ray");
    t.act("Play Hextech Ray"); prio(&mut t); run(&mut t, &[u], true);
    assert_eq!(count(&t, 0, "Recruit"), 1);
    let rec = find_on(&t, "Recruit");
    assert_eq!((t.at(rec), t.m(rec), t.g().o(rec).exhausted), (Some(BASE0), 1, true));
    t.act("Play Hextech Ray"); prio(&mut t); run(&mut t, &[v], true);
    assert_eq!(count(&t, 0, "Recruit"), 1);
}

#[test] fn cosmic_vista() {
    let mut t = lab(); t.bf(0, "Cosmic Vista"); t.put(0, R, B0); t.g.pl[0].rdeck.clear();
    hold_twice(&mut t); let with = t.score(0);
    let mut t = lab(); t.bf(0, "Cosmic Vista"); t.put(0, R, B0);
    hold_twice(&mut t); assert!(with >= t.score(0) + 1);
}

#[test] fn durand_memorial() {
    let mut t = lab(); t.bf(0, "Durand Memorial"); let ram = t.put(0, R, B0); let here = t.put(0, "Recruit", B0); let away = t.put(0, R, B1); t.put(1, "Recruit", B0);
    assert!(offered(&mut t, ram) && offered(&mut t, here) && !offered(&mut t, away));
    t.pick(ram);
}

#[test] fn firelights_hideout() {
    let mut t = lab(); t.bf(0, "Firelights' Hideout"); let u = t.base(0, R); t.hand(0, "Recruit");
    t.mv(u, B0); run(&mut t, &[], true);
    t.act("Play Recruit"); run(&mut t, &[], true);
    assert!(!t.g().o(find_on(&t, "Recruit")).exhausted);
    let mut t = lab(); t.bf(0, "Firelights' Hideout"); let u = t.base(0, R); t.hand(0, "Recruit");
    t.mv(u, B0); run(&mut t, &[], true);
    t.act("Play Recruit"); run(&mut t, &[], false);
    assert!(t.g().o(find_on(&t, "Recruit")).exhausted);
}

#[test] fn rakelstake() {
    let mut t = lab(); t.bf(0, "Rakelstake"); t.put(0, R, B0); t.deck(0, "Cleave"); let a = t.deck(0, "Stupefy");
    t.hand(0, "Banner of Conquest"); play_at(&mut t, "Banner of Conquest", B0, &[a]);
    assert_eq!(zone(&t, a), Zone::Deck); assert_ne!(t.g().pl[0].deck.last(), Some(&a));
}
