//! Origins from OGN-151 and the Proving Grounds set, each checked against its printed text.
use riftbound_engine::{db::*, g::*, lab::*};
mod common;
use common::*;
const R: &str = "Battering Ram"; // 5 Might, no abilities

fn ats(t: &mut Lab) -> Vec<Loc> { t.options().iter().filter_map(|o| match o.2 { Opt::At(l) => Some(l), _ => None }).collect() }
fn offered(t: &mut Lab, o: O) -> bool { t.options().iter().any(|x| x.2 == Opt::Pick(o)) }
fn step_choice(t: &mut Lab) {
    match t.kind() {
        Some(Dk::Main) | None => {}
        Some(Dk::Priority | Dk::Focus) => { t.act("Pass"); }
        _ => {
            let v = t.options();
            let s = v.iter().find(|x| x.2 == Opt::At(BASE0)).or_else(|| v.iter().find(|x| x.1 == "No" || x.1 == "Done")).unwrap_or(&v[0]).1.clone();
            t.act(&s);
        }
    }
}
fn to_picks(t: &mut Lab) { for _ in 0..40 { if t.options().iter().any(|x| matches!(x.2, Opt::Pick(_))) || matches!(t.kind(), Some(Dk::Main) | None) { return } step_choice(t); } }
fn to_text(t: &mut Lab) { for _ in 0..40 { if t.options().iter().any(|x| matches!(x.2, Opt::Text(_))) || matches!(t.kind(), Some(Dk::Main) | None) { return } step_choice(t); } }
fn to_nums(t: &mut Lab) { for _ in 0..40 { if t.options().iter().any(|x| matches!(x.2, Opt::Num(_))) || matches!(t.kind(), Some(Dk::Main) | None) { return } step_choice(t); } }
fn yes_then_picks(t: &mut Lab) { for _ in 0..40 { if t.options().iter().any(|x| matches!(x.2, Opt::Pick(_))) || matches!(t.kind(), Some(Dk::Main) | None) { return } if t.can("Yes") { t.act("Yes"); continue } step_choice(t); } }
fn bf0(t: &Lab) -> O { t.g().bfs[0].o }
fn pick_bf0(t: &mut Lab) { to_picks(t); let o = bf0(t); t.pick(o); }
fn dest(t: &mut Lab, l: Loc) { for _ in 0..40 { if t.options().iter().any(|x| x.2 == Opt::At(l)) { t.opt(Opt::At(l)); return } if matches!(t.kind(), Some(Dk::Main) | None) { panic!("no dest {l:?}: {:?}", t.options().iter().map(|x| x.1.clone()).collect::<Vec<_>>()) } step_choice(t); } }

#[test] fn lee_sin_centered() {
    let mut t = lab(); let (u, v, w) = (t.put(0, "Recruit", B0), t.put(0, "Recruit", B0), t.put(0, "Recruit", B1)); t.g.buff(u); t.g.buff(w);
    let l = t.put(0, "Lee Sin, Centered", B0); t.g.buff(l);
    assert_eq!((t.m(u), t.m(v), t.m(w), t.m(l)), (1 + 1 + 2, 1, 1 + 1, 6 + 1));
    let mut t = lab(); t.hand(0, "Lee Sin, Centered"); t.act("Play Lee Sin, Centered"); run(&mut t, &[], false);
    let l = find_on(&t, "Lee Sin, Centered"); assert!(t.g().o(l).exhausted);
    let mut t = lab(); t.hand(0, "Lee Sin, Centered"); t.act("Play Lee Sin, Centered"); run(&mut t, &[], true);
    let l = find_on(&t, "Lee Sin, Centered"); assert!(!t.g().o(l).exhausted);
}

#[test] fn mistfall() {
    let mut t = lab(); t.legend(0, "Lee Sin, Blind Monk"); t.base(0, "Mistfall"); let u = t.base(0, R); t.g.om(u).exhausted = true;
    act(&mut t, "Lee Sin, Blind Monk"); run(&mut t, &[u], true);
    assert!(!t.g().o(u).exhausted && t.g().o(find_on(&t, "Mistfall")).exhausted);
    let mut t = lab(); t.legend(0, "Lee Sin, Blind Monk"); t.base(0, "Mistfall"); let u = t.base(0, R); t.g.om(u).exhausted = true;
    act(&mut t, "Lee Sin, Blind Monk"); run(&mut t, &[u], false);
    assert!(t.g().o(u).exhausted && !t.g().o(find_on(&t, "Mistfall")).exhausted);
}

#[test] fn overt_operation() {
    let mut t = lab(); let (a, b) = (t.base(0, R), t.base(0, "Pit Rookie")); t.g.buff(a); t.g.om(a).exhausted = true; t.g.om(b).exhausted = true;
    t.hand(0, "Overt Operation"); cast(&mut t, "Overt Operation", &[a]);
    assert_eq!((t.g().o(a).exhausted, t.g().o(a).buffs, t.g().o(b).exhausted, t.g().o(b).buffs), (false, 1, true, 1));
    let mut t = lab(); let a = t.base(0, R); t.g.buff(a); t.g.om(a).exhausted = true; t.hand(0, "Overt Operation");
    t.act("Play Overt Operation"); run(&mut t, &[], false);
    assert_eq!((t.g().o(a).exhausted, t.g().o(a).buffs), (true, 1));
}

#[test] fn primal_strength() {
    let mut t = lab(); let (a, b) = (t.base(0, R), t.base(1, "Pit Rookie")); t.hand(0, "Primal Strength"); t.hand(0, "Primal Strength");
    cast(&mut t, "Primal Strength", &[a]); assert_eq!(t.m(a), 12); cast(&mut t, "Primal Strength", &[b]); assert_eq!(t.m(b), 9);
    pass_turn(&mut t, &[], false); assert_eq!((t.m(a), t.m(b)), (5, 2));
}

#[test] fn qiyana_victorious() {
    let mut t = lab(); let q = t.base(0, "Qiyana, Victorious"); assert_eq!(kw(&t.g, q, Kw::Deflect), 1);
    t.mv(q, B0); to_text(&mut t); t.act("Draw 1"); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); let q = t.base(0, "Qiyana, Victorious"); let n = t.g.pl[0].runes.len();
    t.mv(q, B0); to_text(&mut t); t.act("Channel 1 rune exhausted"); run(&mut t, &[], true);
    assert_eq!(t.g().pl[0].runes.len(), n + 1);
    assert!(t.g().pl[0].runes.iter().any(|&r| t.g().o(r).exhausted));
}

#[test] fn udyr_wildman() {
    let mut t = lab(); t.legend(0, "Lee Sin, Blind Monk"); let u = t.base(0, "Udyr, Wildman"); t.g.buff(u); t.g.om(u).exhausted = true; let e = t.put(1, R, B0);
    act(&mut t, "Udyr, Wildman"); t.act("Deal 2 to a unit at a battlefield"); run(&mut t, &[e], true);
    assert_eq!((t.g().o(u).buffs, t.g().o(e).damage), (0, 2));
    act(&mut t, "Lee Sin, Blind Monk"); run(&mut t, &[u], true);
    act(&mut t, "Udyr, Wildman"); assert!(!t.can("Deal 2 to a unit at a battlefield"));
    t.act("Ready Udyr"); run(&mut t, &[], true); assert!(!t.g().o(u).exhausted);
    let mut t = lab(); let u = t.base(0, "Udyr, Wildman"); t.g.buff(u); let e = t.put(1, "Pit Rookie", B0);
    act(&mut t, "Udyr, Wildman"); t.act("Stun a unit at a battlefield"); run(&mut t, &[e], true); assert!(t.g().o(e).stunned);
    let mut t = lab(); let u = t.base(0, "Udyr, Wildman"); t.g.buff(u);
    act(&mut t, "Udyr, Wildman"); t.act("Give Udyr Ganking this turn"); run(&mut t, &[], true); assert_eq!(kw(t.g(), u, Kw::Ganking), 1);
}

#[test] fn volibear_imposing() {
    let mut t = lab(); let v = t.put(0, "Volibear, Imposing", B0); assert_eq!((kw(&t.g, v, Kw::Shield), kw(&t.g, v, Kw::Tank)), (3, 1));
    let e = t.base(1, "Master Yi, Honed"); pass_turn(&mut t, &[], true); t.mv(e, B1); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); t.put(0, "Volibear, Imposing", B0); let e = t.base(1, "Master Yi, Honed");
    pass_turn(&mut t, &[], true); t.mv(e, B0); run(&mut t, &[], false); assert_eq!(t.hand_n(0), 0);
}

#[test] fn warwick_hunter() {
    let mut t = lab(); t.hand(0, "Warwick, Hunter"); cast(&mut t, "Warwick, Hunter", &[]);
    let w = find_on(&t, "Warwick, Hunter"); assert!(!t.g().o(w).exhausted);
    let mut t = lab(); let w = t.base(0, "Warwick, Hunter"); let d = t.put(1, "Pit Rookie", B0); t.g.om(d).damage = 1;
    t.mv(w, B0); run(&mut t, &[], false); assert!(dead(&t, d));
}

#[test] fn deadbloom_predator() {
    let mut t = lab(); t.put(1, R, B0); t.hand(0, "Deadbloom Predator"); t.act("Play Deadbloom Predator");
    assert!(ats(&mut t).contains(&B0)); run(&mut t, &[], false); assert_eq!(kw(t.g(), find_on(&t, "Deadbloom Predator"), Kw::Deflect), 1);
    let mut t = lab(); t.put(1, "Recruit", B0); t.hand(0, R); t.act("Play Battering Ram"); assert!(!ats(&mut t).contains(&B0));
}

#[test] fn miss_fortune_captain() {
    let mut t = lab(); let m = t.base(0, "Miss Fortune, Captain"); let u = t.base(0, R); t.g.om(u).exhausted = true;
    assert_eq!(kw(&t.g, m, Kw::Ganking), 1);     t.mv(m, B0); run(&mut t, &[u], true); assert!(!t.g().o(u).exhausted);
    let mut t = lab(); let m = t.base(0, "Miss Fortune, Captain"); let u = t.base(0, R); t.g.om(u).exhausted = true;
    t.mv(m, B0); run(&mut t, &[], false); assert!(t.g().o(u).exhausted);
}

#[test] fn seal_of_strength() {
    let mut t = lab(); let s = t.base(0, "Seal of Strength"); act(&mut t, "Seal of Strength"); run(&mut t, &[], true);
    assert!(t.g().o(s).exhausted); assert!(t.g().pl[0].pool.iter().any(|q| q.m == BODY));
}

#[test] fn sett_brawler() {
    let mut t = lab(); t.hand(0, "Sett, Brawler"); cast(&mut t, "Sett, Brawler", &[]); let s = find_on(&t, "Sett, Brawler"); assert_eq!(t.g().o(s).buffs, 1);
    act(&mut t, "Sett, Brawler"); run(&mut t, &[], true); assert_eq!((t.g().o(s).buffs, t.m(s)), (0, 8));
    pass_turn(&mut t, &[], false); assert_eq!(t.m(s), 4);
    let mut t = lab(); let s = t.base(0, "Sett, Brawler"); t.mv(s, B0); run(&mut t, &[], true); assert_eq!(t.g().o(s).buffs, 1);
}

#[test] fn cemetery_attendant() {
    let mut t = lab(); let (u, v, g) = (t.trash(0, R), t.trash(0, "Pit Rookie"), t.trash(0, "Pack of Wonders")); t.hand(0, "Cemetery Attendant");
    t.act("Play Cemetery Attendant"); to_picks(&mut t); assert!(offered(&mut t, u) && offered(&mut t, v) && !offered(&mut t, g)); run(&mut t, &[u], true);
    assert_eq!((zone(&t, u), zone(&t, g)), (Zone::Hand, Zone::Trash));
}

#[test] fn ember_monk() {
    let mut t = lab(); t.put(0, "Recruit", B0); t.base(0, "Ember Monk"); t.hidden(0, "Fight or Flight", 0); let e = t.put(1, "Recruit", B0);
    t.act("Play Fight or Flight from hidden"); run(&mut t, &[e], true); assert_eq!(t.m(find_on(&t, "Ember Monk")), 6);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(find_on(&t, "Ember Monk")), 4);
}

#[test] fn fight_or_flight() {
    let mut t = lab(); let (a, b, c) = (t.put(1, R, B0), t.put(0, "Recruit", B1), t.base(1, "Pit Rookie")); t.hand(0, "Fight or Flight");
    t.act("Play Fight or Flight"); to_picks(&mut t); assert!(offered(&mut t, a) && offered(&mut t, b) && !offered(&mut t, c)); run(&mut t, &[a], true);
    assert_eq!(t.at(a), Some(BASE1));
}

#[test] fn morbid_return() {
    let mut t = lab(); let (u, v, g, e) = (t.trash(0, R), t.trash(0, "Tideturner"), t.trash(0, "Pack of Wonders"), t.trash(1, "Pit Rookie")); t.hand(0, "Morbid Return");
    t.act("Play Morbid Return"); to_picks(&mut t); assert!(offered(&mut t, u) && offered(&mut t, v) && !offered(&mut t, g) && !offered(&mut t, e)); run(&mut t, &[u], true);
    assert_eq!(zone(&t, u), Zone::Hand);
}

#[test] fn sai_scout() {
    let mut t = lab(); t.hand(0, "Sai Scout"); t.act("Play Sai Scout"); assert!(ats(&mut t).contains(&B0) && ats(&mut t).contains(&BASE0)); run(&mut t, &[], false);
    let s = find_on(&t, "Sai Scout"); assert_eq!(kw(t.g(), s, Kw::Vision), 1);
    let mut t = lab(); t.put(1, R, B0); t.hand(0, "Sai Scout"); t.act("Play Sai Scout"); assert!(!ats(&mut t).contains(&B0));
}

#[test] fn sneaky_deckhand() {
    let mut t = lab(); t.hand(0, "Sneaky Deckhand"); t.act("Play Sneaky Deckhand"); assert!(ats(&mut t).contains(&B0)); run(&mut t, &[], true);
    let mut t = lab(); t.put(1, "Recruit", B0); t.hand(0, "Sneaky Deckhand"); t.act("Play Sneaky Deckhand"); assert!(!ats(&mut t).contains(&B0));
}

#[test] fn stealthy_pursuer() {
    let mut t = lab(); let (s, u) = (t.put(0, "Stealthy Pursuer", B0), t.put(0, R, B0)); t.mv(u, BASE0); run(&mut t, &[], true); assert_eq!(t.at(s), Some(BASE0));
    let mut t = lab(); let (s, u) = (t.put(0, "Stealthy Pursuer", B0), t.put(0, R, B0)); t.mv(u, BASE0); run(&mut t, &[], false); assert_eq!(t.at(s), Some(B0));
}

#[test] fn undercover_agent() {
    let mut t = lab(); let u = t.put(1, "Undercover Agent", B0); t.g.om(u).damage = 3; let (a, b) = (t.hand(1, R), t.hand(1, "Pit Rookie")); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[u]); assert_eq!((zone(&t, a), zone(&t, b), t.hand_n(1)), (Zone::Trash, Zone::Trash, 2));
}

#[test] fn acceptable_losses() {
    let mut t = lab(); let (a, b, u) = (t.base(0, "Pack of Wonders"), t.base(1, "Gold"), t.base(0, R)); t.hand(0, "Acceptable Losses");
    cast(&mut t, "Acceptable Losses", &[a, b]); assert!(dead(&t, a) && dead(&t, b) && !dead(&t, u));
}

#[test] fn fading_memories() {
    let mut t = lab(); let (u, g, b) = (t.put(0, R, B0), t.base(0, "Pack of Wonders"), t.base(1, "Pit Rookie")); t.hand(0, "Fading Memories");
    t.act("Play Fading Memories"); to_picks(&mut t); assert!(offered(&mut t, u) && offered(&mut t, g) && !offered(&mut t, b)); run(&mut t, &[u], true);
    assert_eq!(kw(t.g(), u, Kw::Temporary), 1); pass_turn(&mut t, &[], false); pass_turn(&mut t, &[], false); assert!(dead(&t, u));
}

#[test] fn scrapheap() {
    let mut t = lab(); t.hand(0, "Scrapheap"); cast(&mut t, "Scrapheap", &[]); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); let s = t.hand(0, "Scrapheap"); t.hand(0, "Chemtech Enforcer"); cast(&mut t, "Chemtech Enforcer", &[s]); assert_eq!((zone(&t, s), t.hand_n(0)), (Zone::Trash, 1));
    let mut t = lab(); let g = t.base(1, "Scrapheap"); t.hand(0, "An Offer You Can't Refuse"); cast(&mut t, "An Offer You Can't Refuse", &[g]); assert_eq!(t.hand_n(1), 1);
}

#[test] fn stacked_deck() {
    let mut t = lab(); let (a, b, c) = (t.deck(0, R), t.deck(0, "Pit Rookie"), t.deck(0, "Stupefy")); t.hand(0, "Stacked Deck");
    cast(&mut t, "Stacked Deck", &[b]); assert_eq!((zone(&t, b), zone(&t, a), zone(&t, c)), (Zone::Hand, Zone::Deck, Zone::Deck));
}

#[test] fn the_syren() {
    let mut t = lab(); t.base(0, "The Syren"); let (a, a2, b, c) = (t.put(0, R, B0), t.put(0, "Recruit", B0), t.put(1, "Recruit", B1), t.base(0, "Pit Rookie"));
    act(&mut t, "The Syren"); to_picks(&mut t); assert!(offered(&mut t, a) && offered(&mut t, a2) && !offered(&mut t, b) && !offered(&mut t, c)); run(&mut t, &[a], true);
    assert_eq!(t.at(a), Some(BASE0));
}

#[test] fn treasure_trove() {
    let mut t = lab(); t.base(0, "Treasure Trove"); let h = t.hand_n(0);
    act(&mut t, "Treasure Trove"); run(&mut t, &[], true);
    assert_eq!((t.hand_n(0), count(&t, 0, "Treasure Trove")), (h + 1, 0));
    assert!(t.g().pl[0].runes.iter().any(|&r| t.g().o(r).exhausted));
}

#[test] fn whirlwind() {
    let mut t = lab(); let (a, b) = (t.base(0, R), t.base(1, "Pit Rookie")); t.hand(0, "Whirlwind");
    t.act("Play Whirlwind"); run(&mut t, &[a], true); assert_eq!((zone(&t, a), zone(&t, b)), (Zone::Hand, Zone::Board));
    let mut t = lab(); let (a, b) = (t.base(0, R), t.base(1, "Pit Rookie")); t.hand(0, "Whirlwind");
    t.act("Play Whirlwind"); run(&mut t, &[b, a], true); assert_eq!((zone(&t, a), zone(&t, b)), (Zone::Hand, Zone::Hand));
}

#[test] fn zaunite_bouncer() {
    let mut t = lab(); let (a, b, c) = (t.put(1, R, B0), t.base(0, "Pit Rookie"), t.put(0, "Recruit", B1)); t.hand(0, "Zaunite Bouncer");
    t.act("Play Zaunite Bouncer"); to_picks(&mut t); assert!(offered(&mut t, a) && !offered(&mut t, b) && offered(&mut t, c)); run(&mut t, &[a], true);
    assert_eq!(zone(&t, a), Zone::Hand);
}

#[test] fn kayn_unleashed() {
    let mut t = lab(); let k = t.put(0, "Kayn, Unleashed", B0); assert_eq!(kw(&t.g, k, Kw::Ganking), 1);
    t.hand(0, "Hextech Ray"); t.g.om(k).moves = 1; cast(&mut t, "Hextech Ray", &[k]); assert_eq!(t.g().o(k).damage, 3);
    let mut t = lab(); let k = t.put(0, "Kayn, Unleashed", B0); t.hand(0, "Hextech Ray"); t.g.om(k).moves = 2;
    cast(&mut t, "Hextech Ray", &[k]); assert_eq!(t.g().o(k).damage, 0);
}

fn top_rune(t: &mut Lab, p: P, n: &str) { let r = t.g.new_obj(find(n).unwrap(), p, Zone::RuneDeck); t.g.pl[p].rdeck.push(r); }

#[test] fn mindsplitter() {
    let mut t = lab(); let (a, b, mine) = (t.hand(1, R), t.hand(1, "Pit Rookie"), t.hand(0, "Stupefy")); t.hand(0, "Mindsplitter");
    t.act("Play Mindsplitter"); to_picks(&mut t); assert!(offered(&mut t, a) && offered(&mut t, b) && !offered(&mut t, mine)); run(&mut t, &[a], true);
    assert_eq!((zone(&t, a), zone(&t, b), zone(&t, mine)), (Zone::Trash, Zone::Hand, Zone::Hand));
}

#[test] fn miss_fortune_buccaneer() {
    let mut t = lab(); t.hand(0, "Miss Fortune, Buccaneer"); t.hand(0, "Pit Rookie"); t.act("Play Miss Fortune, Buccaneer"); assert!(ats(&mut t).contains(&B0) && ats(&mut t).contains(&BASE0)); run(&mut t, &[], false);
    t.act("Play Pit Rookie"); assert!(ats(&mut t).contains(&B1)); run(&mut t, &[], false);
    let mut t = lab(); t.put(1, R, B0); t.hand(0, "Miss Fortune, Buccaneer"); t.act("Play Miss Fortune, Buccaneer"); assert!(!ats(&mut t).contains(&B0));
}

fn bare(pips: &[(&str, usize)]) -> Lab {
    let mut t = Lab::new();
    let old = std::mem::take(&mut t.g.pl[0].runes);
    for o in old { t.g.om(o).zone = Zone::Gone; t.g.board.retain(|&x| x != o) }
    for &(d, n) in pips { t.runes(0, d, n) }
    t
}

#[test] fn rhasa_the_sunderer() {
    let mut t = bare(&[("Fury", 8), ("Chaos", 1)]); t.hand(0, "Rhasa the Sunderer"); assert!(!t.can("Play Rhasa the Sunderer"));
    let mut t = bare(&[("Fury", 9), ("Chaos", 1)]); t.hand(0, "Rhasa the Sunderer"); assert!(t.can("Play Rhasa the Sunderer"));
    let mut t = bare(&[("Fury", 6), ("Chaos", 1)]); t.trash(0, R); t.trash(0, "Pit Rookie"); t.trash(0, "Stupefy");
    t.hand(0, "Rhasa the Sunderer"); assert!(t.can("Play Rhasa the Sunderer"));
    let mut t = bare(&[("Fury", 5), ("Chaos", 1)]); t.trash(0, R); t.trash(0, "Pit Rookie"); t.trash(0, "Stupefy");
    t.hand(0, "Rhasa the Sunderer"); assert!(!t.can("Play Rhasa the Sunderer"));
}

#[test] fn twisted_fate_gambler() {
    let mut t = lab(); let f = t.base(0, "Twisted Fate, Gambler"); let (a, b) = (t.put(1, "Lee Sin, Centered", B0), t.put(1, "Pit Rookie", B0)); t.g.pl[0].rdeck.clear(); top_rune(&mut t, 0, "Fury Rune");
    t.mv(f, B0); run(&mut t, &[b], true); assert!(dead(&t, b) && !dead(&t, a));
    let mut t = lab(); let f = t.base(0, "Twisted Fate, Gambler"); t.put(1, R, B0); t.g.pl[0].rdeck.clear(); top_rune(&mut t, 0, "Mind Rune");
    t.mv(f, B0); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); let f = t.base(0, "Twisted Fate, Gambler"); let e = t.put(1, R, B0); t.g.pl[0].rdeck.clear(); top_rune(&mut t, 0, "Order Rune");
    t.mv(f, B0); run(&mut t, &[e], true); assert!(t.g().o(e).stunned);
}

#[test] fn invert_timelines() {
    let mut t = lab(); let (a, b, c, d) = (t.hand(0, R), t.hand(0, "Pit Rookie"), t.hand(1, "Stupefy"), t.hand(1, R));
    t.deck(0, "Watchful Sentry"); t.deck(0, "Watchful Sentry"); t.deck(0, "Watchful Sentry"); t.deck(0, "Watchful Sentry");
    t.deck(1, "Watchful Sentry"); t.deck(1, "Watchful Sentry"); t.deck(1, "Watchful Sentry"); t.deck(1, "Watchful Sentry");
    t.hand(0, "Invert Timelines"); cast(&mut t, "Invert Timelines", &[]);
    assert!( [a, b, c, d].iter().all(|&o| zone(&t, o) == Zone::Trash) );
    assert_eq!((t.hand_n(0), t.hand_n(1)), (4, 4));
}

#[test] fn jinx_rebel() {
    let mut t = lab(); let j = t.base(0, "Jinx, Rebel"); t.g.om(j).exhausted = true; t.hand(0, "Chemtech Enforcer"); t.hand(0, "Stupefy");
    cast(&mut t, "Chemtech Enforcer", &[]); assert!(!t.g().o(j).exhausted); assert_eq!(t.m(j), 6);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(find_on(&t, "Jinx, Rebel")), 5);
}

#[test] fn yasuo_windrider() {
    let mut t = lab(); t.put(0, "Recruit", B1); let y = t.put(0, "Yasuo, Windrider", B0); assert_eq!(kw(&t.g, y, Kw::Ganking), 1);
    t.g.om(y).moves = 2; t.mv(y, B1); run(&mut t, &[], true); assert_eq!(t.score(0), 1);
    let mut t = lab(); t.put(0, "Recruit", B1); let y = t.put(0, "Yasuo, Windrider", B0); t.g.om(y).moves = 1; t.mv(y, B1); run(&mut t, &[], true); assert_eq!(t.score(0), 0);
}

#[test] fn forge_of_the_future() {
    let mut t = lab(); let (a, b, c, d, e) = (t.trash(0, R), t.trash(0, "Pit Rookie"), t.trash(1, "Stupefy"), t.trash(0, "Watchful Sentry"), t.trash(0, "Cleave"));
    t.hand(0, "Forge of the Future"); cast(&mut t, "Forge of the Future", &[]);
    let r = find_on(&t, "Recruit"); assert_eq!((t.at(r), t.m(r), t.g().o(r).exhausted), (Some(BASE0), 1, true));
    act(&mut t, "Forge of the Future"); to_picks(&mut t);
    assert!(offered(&mut t, a) && offered(&mut t, c)); run(&mut t, &[a, b, c, d], true);
    assert_eq!((zone(&t, a), zone(&t, e), count(&t, 0, "Forge of the Future")), (Zone::Deck, Zone::Trash, 0));
}

#[test] fn soaring_scout() {
    let mut t = lab(); let u = t.put(1, "Soaring Scout", B0); t.hand(0, "Hextech Ray"); let n = t.g.pl[1].runes.len();
    cast(&mut t, "Hextech Ray", &[u]); assert!(dead(&t, u)); assert_eq!(t.g().pl[1].runes.len(), n + 1);
    assert!(t.g().pl[1].runes.iter().any(|&r| t.g().o(r).exhausted));
}

#[test] fn trifarian_gloryseeker() {
    let mut t = lab(); t.hand(0, "Trifarian Gloryseeker"); cast(&mut t, "Trifarian Gloryseeker", &[]); assert_eq!(t.g().o(find_on(&t, "Trifarian Gloryseeker")).buffs, 0);
    let mut t = lab(); t.hand(0, "Pit Rookie"); t.hand(0, "Trifarian Gloryseeker"); cast(&mut t, "Pit Rookie", &[]);
    cast(&mut t, "Trifarian Gloryseeker", &[]); assert_eq!(t.g().o(find_on(&t, "Trifarian Gloryseeker")).buffs, 1);
}

#[test] fn vanguard_captain() {
    let mut t = lab(); t.hand(0, "Vanguard Captain"); play_at(&mut t, "Vanguard Captain", B0, &[]); assert_eq!(count(&t, 0, "Recruit"), 0);
    let mut t = lab(); t.hand(0, "Pit Rookie"); t.hand(0, "Vanguard Captain"); cast(&mut t, "Pit Rookie", &[]);
    play_at(&mut t, "Vanguard Captain", B0, &[]); assert_eq!(count(&t, 0, "Recruit"), 2);
    let cap = find_on(&t, "Vanguard Captain");
    assert!(t.g().units().filter(|&o| t.g().c(o).name == "Recruit").all(|o| t.at(o) == t.at(cap) && t.g().o(o).exhausted && t.m(o) == 1));
}

#[test] fn facebreaker() {
    let mut t = lab(); let (f, f2, e, e2, base) = (t.put(0, R, B0), t.put(0, "Recruit", B0), t.put(1, "Pit Rookie", B0), t.put(1, "Recruit", B1), t.base(0, "Watchful Sentry"));
    t.hand(0, "Facebreaker"); t.act("Play Facebreaker"); to_picks(&mut t);
    assert!(offered(&mut t, f) && offered(&mut t, f2) && !offered(&mut t, e) && !offered(&mut t, base)); run(&mut t, &[f, e], true);
    assert!(t.g().o(f).stunned && t.g().o(e).stunned && !t.g().o(e2).stunned);
}

#[test] fn noxian_drummer() {
    let mut t = lab(); let d = t.base(0, "Noxian Drummer"); t.mv(d, B0); run(&mut t, &[], true);
    let r = find_on(&t, "Recruit"); assert_eq!((t.at(r), t.m(r), t.g().o(r).exhausted), (Some(B0), 1, true));
}

#[test] fn peak_guardian() {
    let mut t = lab(); let u = t.put(0, "Recruit", B0); t.hand(0, "Peak Guardian"); play_at(&mut t, "Peak Guardian", B0, &[]);
    assert_eq!((t.g().o(find_on(&t, "Peak Guardian")).buffs, t.g().o(u).buffs), (1, 1));
    let mut t = lab(); let u = t.put(0, "Recruit", B0); t.hand(0, "Peak Guardian"); play_at(&mut t, "Peak Guardian", BASE0, &[]);
    assert_eq!((t.g().o(find_on(&t, "Peak Guardian")).buffs, t.g().o(u).buffs), (1, 0));
}

#[test] fn solari_chief() {
    let mut t = lab(); let e = t.base(1, R); t.hand(0, "Solari Chief"); cast(&mut t, "Solari Chief", &[e]); assert!(t.g().o(e).stunned && !dead(&t, e));
    let mut t = lab(); let e = t.base(1, R); t.g.om(e).stunned = true; t.hand(0, "Solari Chief"); cast(&mut t, "Solari Chief", &[e]); assert!(dead(&t, e));
}

#[test] fn spectral_matron() {
    let mut t = lab(); let (u, u2, big, g) = (t.trash(0, "Pit Rookie"), t.trash(0, "Watchful Sentry"), t.trash(0, R), t.trash(0, "Pack of Wonders")); t.hand(0, "Spectral Matron");
    t.act("Play Spectral Matron"); yes_then_picks(&mut t);
    assert!(offered(&mut t, u) && offered(&mut t, u2) && !offered(&mut t, big) && !offered(&mut t, g)); run(&mut t, &[u], true);
    assert_eq!(t.at(u), Some(BASE0)); assert!(t.g().o(u).exhausted);
    let mut t = lab(); t.trash(0, "Pit Rookie"); t.hand(0, "Spectral Matron"); t.act("Play Spectral Matron"); run(&mut t, &[], false);
    assert_eq!(count(&t, 0, "Pit Rookie"), 0);
}

#[test] fn vanguard_helm() {
    let mut t = lab(); t.base(0, "Vanguard Helm"); let (a, b) = (t.put(0, "Pit Rookie", B0), t.base(0, R)); t.g.buff(a); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[a]); assert_eq!(t.g().o(b).buffs, 1);
    let mut t = lab(); t.base(0, "Vanguard Helm"); let (a, b) = (t.put(0, "Pit Rookie", B0), t.base(0, R)); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[a]); assert_eq!(t.g().o(b).buffs, 0);
}

#[test] fn vengeance() {
    let mut t = lab(); let (a, b) = (t.base(1, R), t.base(0, "Pit Rookie")); t.hand(0, "Vengeance");
    t.act("Play Vengeance"); to_picks(&mut t); assert!(offered(&mut t, a) && offered(&mut t, b)); run(&mut t, &[a], true);
    assert!(dead(&t, a) && !dead(&t, b));
}

#[test] fn albus_ferros() {
    let mut t = lab(); let (a, b, c) = (t.base(0, R), t.base(0, "Pit Rookie"), t.base(0, "Watchful Sentry")); t.g.buff(a); t.g.buff(b);
    t.hand(0, "Albus Ferros"); let n = t.g.pl[0].runes.len(); t.act("Play Albus Ferros"); run(&mut t, &[a, b], true);
    assert_eq!((t.g().o(a).buffs, t.g().o(b).buffs, t.g().o(c).buffs, t.g().pl[0].runes.len()), (0, 0, 0, n + 2));
    let mut t = lab(); let a = t.base(0, R); t.g.buff(a); t.hand(0, "Albus Ferros"); let n = t.g.pl[0].runes.len();
    t.act("Play Albus Ferros"); run(&mut t, &[], false); assert_eq!((t.g().o(a).buffs, t.g().pl[0].runes.len()), (1, n));
}

#[test] fn commander_ledros() {
    let mut t = lab(); let u = t.base(0, "Commander Ledros"); assert_eq!((kw(&t.g, u, Kw::Deflect), kw(&t.g, u, Kw::Ganking)), (1, 1));
    let mut t = lab(); t.hand(0, "Commander Ledros"); t.act("Play Commander Ledros"); run(&mut t, &[], false); assert!(t.can("End turn"));
    let mut t = bare(&[("Fury", 6), ("Order", 2)]); t.hand(0, "Commander Ledros"); assert!(!t.can("Play Commander Ledros"));
    let mut t = bare(&[("Fury", 6), ("Order", 4)]); t.hand(0, "Commander Ledros"); assert!(t.can("Play Commander Ledros"));
    let mut t = bare(&[("Fury", 6), ("Order", 3)]); let a = t.base(0, "Recruit"); t.hand(0, "Commander Ledros");
    t.act("Play Commander Ledros"); to_nums(&mut t); t.opt(Opt::Num(1)); run(&mut t, &[a], true);
    assert!(dead(&t, a) && count(&t, 0, "Commander Ledros") == 1);
}

#[test] fn grand_strategem() {
    let mut t = lab(); let (a, b, c) = (t.base(0, R), t.put(0, "Recruit", B0), t.base(1, "Pit Rookie")); t.hand(0, "Grand Strategem");
    cast(&mut t, "Grand Strategem", &[]); assert_eq!((t.m(a), t.m(b), t.m(c)), (10, 6, 2));
    pass_turn(&mut t, &[], false); assert_eq!((t.m(a), t.m(b)), (5, 1));
}

#[test] fn harnessed_dragon() {
    let mut t = lab(); let (e, e2, f) = (t.base(1, R), t.base(1, "Watchful Sentry"), t.base(0, "Pit Rookie")); t.hand(0, "Harnessed Dragon");
    t.act("Play Harnessed Dragon"); to_picks(&mut t); assert!(offered(&mut t, e) && offered(&mut t, e2) && !offered(&mut t, f)); run(&mut t, &[e], true);
    assert!(dead(&t, e) && !dead(&t, f));
}

#[test] fn karma_channeler() {
    let mut t = lab(); let k = t.base(0, "Karma, Channeler"); assert_eq!(kw(&t.g, k, Kw::Vision), 1);
    let u = t.base(0, R); t.base(0, "Forge of the Future"); let c = t.trash(0, "Stupefy");
    act(&mut t, "Forge of the Future"); run(&mut t, &[c, u], true); assert_eq!(t.g().o(u).buffs, 1);
}

#[test] fn karthus_eternal() {
    let mut t = lab(); t.base(0, "Karthus, Eternal"); let u = t.put(0, "Watchful Sentry", B0); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[u]); assert_eq!(t.hand_n(0), 2);
    let mut t = lab(); let u = t.put(0, "Watchful Sentry", B0); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[u]); assert_eq!(t.hand_n(0), 1);
}

#[test] fn kings_edict() {
    let mut t = lab(); let (mine, a, b) = (t.base(0, R), t.base(1, "Pit Rookie"), t.base(1, "Watchful Sentry")); t.hand(0, "King's Edict");
    t.act("Play King's Edict"); to_picks(&mut t); assert!(!offered(&mut t, mine) && offered(&mut t, a) && offered(&mut t, b)); run(&mut t, &[a], true);
    assert!(dead(&t, a) && !dead(&t, mine) && !dead(&t, b));
}

#[test] fn leona_determined() {
    let mut t = lab(); let l = t.base(0, "Leona, Determined"); assert_eq!(kw(&t.g, l, Kw::Shield), 1);
    let e = t.put(1, R, B0); t.mv(l, B0); run(&mut t, &[e], true); assert!(t.g().o(e).stunned);
}

#[test] fn machine_evangel() {
    let mut t = lab(); let u = t.put(1, "Machine Evangel", B0); t.g.om(u).damage = 2; t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[u]);
    assert_eq!(count(&t, 1, "Recruit"), 3);
    assert!(t.g().units().filter(|&o| t.g().c(o).name == "Recruit").all(|o| t.at(o) == Some(BASE1) && t.m(o) == 1 && t.g().o(o).exhausted));
}

#[test] fn darius_executioner() {
    let mut t = lab(); let r = t.put(0, "Recruit", B0); t.hand(0, "Darius, Executioner"); play_at(&mut t, "Darius, Executioner", B0, &[]);
    let d = find_on(&t, "Darius, Executioner"); assert!(t.g().o(d).exhausted); assert_eq!(t.m(r), 2);
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Pit Rookie"); t.hand(0, "Darius, Executioner"); cast(&mut t, "Pit Rookie", &[]);
    play_at(&mut t, "Darius, Executioner", B0, &[]); assert!(!t.g().o(find_on(&t, "Darius, Executioner")).exhausted);
}

#[test] fn divine_judgment() {
    let mut t = lab(); let (a, b, c) = (t.base(0, R), t.base(0, "Pit Rookie"), t.base(0, "Watchful Sentry")); t.hand(0, "Divine Judgment");
    cast(&mut t, "Divine Judgment", &[]);
    let kept = [a, b, c].iter().filter(|&&o| t.at(o).is_some()).count();
    assert_eq!(kept, 2); assert_eq!([a, b, c].iter().filter(|&&o| zone(&t, o) == Zone::Deck).count(), 1);
}

#[test] fn seal_of_unity() {
    let mut t = lab(); let s = t.base(0, "Seal of Unity"); act(&mut t, "Seal of Unity"); run(&mut t, &[], true);
    assert!(t.g().o(s).exhausted); assert!(t.g().pl[0].pool.iter().any(|q| q.m == ORDER));
}

#[test] fn viktor_leader() {
    let mut t = lab(); t.base(0, "Viktor, Leader"); let u = t.put(0, "Watchful Sentry", B0); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[u]); assert_eq!(count(&t, 0, "Recruit"), 1); assert_eq!(t.at(find_on(&t, "Recruit")), Some(BASE0));
    let mut t = lab(); t.base(0, "Viktor, Leader"); let r = t.put(0, "Recruit", B0); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[r]); assert_eq!(count(&t, 0, "Recruit"), 0);
}

#[test] fn kaisa_daughter_of_the_void() {
    let mut t = Lab::new(); t.legend(0, "Kai'Sa, Daughter of the Void"); let old = std::mem::take(&mut t.g.pl[0].runes);
    for o in old { t.g.om(o).zone = Zone::Gone; t.g.board.retain(|&x| x != o) }
    t.hand(0, "Pit Rookie"); t.hand(0, "Seal of Unity");
    act(&mut t, "Kai'Sa, Daughter"); run(&mut t, &[], true);
    assert!(t.g().pl[0].pool.iter().any(|q| q.m == ANY && q.restr == 1));
    assert!(!t.can("Play Pit Rookie")); assert!(!t.can("Play Seal of Unity"));
}

#[test] fn icathian_rain() {
    let mut t = lab(); let v: Vec<O> = (0..6).map(|k| t.put(1, "Recruit", if k < 3 { B0 } else { B1 })).collect();
    t.hand(0, "Icathian Rain"); cast(&mut t, "Icathian Rain", &v); assert!(v.iter().all(|&o| dead(&t, o)));
}

#[test] fn volibear_relentless_storm() {
    let mut t = lab(); let l = t.legend(0, "Volibear, Relentless Storm"); t.hand(0, R); let n = t.g.pl[0].runes.len();
    t.act("Play Battering Ram"); run(&mut t, &[], true); assert_eq!(t.g().pl[0].runes.len(), n + 1);
    assert!(t.g().o(l).exhausted);
    let mut t = lab(); t.legend(0, "Volibear, Relentless Storm"); t.hand(0, R); let n = t.g.pl[0].runes.len();
    t.act("Play Battering Ram"); run(&mut t, &[], false); assert_eq!(t.g().pl[0].runes.len(), n);
    let mut t = lab(); t.legend(0, "Volibear, Relentless Storm"); t.hand(0, "Pit Rookie"); let n = t.g.pl[0].runes.len();
    cast(&mut t, "Pit Rookie", &[]); assert_eq!(t.g().pl[0].runes.len(), n);
}

#[test] fn stormbringer() {
    let mut t = lab(); let (u, u2) = (t.base(0, R), t.base(0, "Pit Rookie")); let (e, e2, f) = (t.put(1, "Pit Rookie", B0), t.put(1, "Watchful Sentry", B0), t.put(1, "Recruit", B1));
    t.hand(0, "Stormbringer"); t.act("Play Stormbringer"); to_picks(&mut t);
    assert!(offered(&mut t, u) && offered(&mut t, u2) && !offered(&mut t, e));
    t.pick(u); pick_bf0(&mut t); run(&mut t, &[], true);
    assert!(dead(&t, e) && dead(&t, e2) && !dead(&t, f)); assert_eq!(t.at(u), Some(B0));
}

#[test] fn jinx_loose_cannon() {
    let mut t = lab(); t.legend(0, "Jinx, Loose Cannon"); pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.hand_n(0), 2);
    let mut t = lab(); t.legend(0, "Jinx, Loose Cannon"); t.hand(0, R); t.hand(0, "Pit Rookie");
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.hand_n(0), 3);
}

#[test] fn super_mega_death_rocket() {
    let mut t = lab(); let e = t.put(1, R, B0); t.hand(0, "Super Mega Death Rocket!"); cast(&mut t, "Super Mega Death Rocket!", &[e]); assert!(dead(&t, e));
    let mut t = lab(); let rocket = t.trash(0, "Super Mega Death Rocket!"); t.hand(0, "Stupefy"); let u = t.base(0, R); t.mv(u, B0); run(&mut t, &[], true);
    assert_eq!(zone(&t, rocket), Zone::Hand);
    let mut t = lab(); let rocket = t.trash(0, "Super Mega Death Rocket!"); t.hand(0, "Stupefy"); let u = t.base(0, R); t.mv(u, B0); run(&mut t, &[], false);
    assert_eq!(zone(&t, rocket), Zone::Trash);
}

#[test] fn darius_hand_of_noxus() {
    let mut t = lab(); t.legend(0, "Darius, Hand of Noxus"); t.hand(0, "Cleave"); let u = t.base(0, R);
    assert!(!t.options().iter().any(|o| o.1.starts_with("Darius")));
    cast(&mut t, "Cleave", &[u]);
    act(&mut t, "Darius, Hand"); run(&mut t, &[], true); assert!(t.g().pl[0].pool.iter().any(|q| q.e == 1));
}

#[test] fn noxian_guillotine() {
    let mut t = lab(); let e = t.put(1, R, B0); t.hand(0, "Noxian Guillotine"); t.hand(0, "Hextech Ray");
    cast(&mut t, "Noxian Guillotine", &[e]); assert!(!dead(&t, e)); cast(&mut t, "Hextech Ray", &[e]); assert!(dead(&t, e));
    let mut t = lab(); let e = t.put(1, R, B0); t.hand(0, "Cleave"); t.hand(0, "Noxian Guillotine"); let u = t.base(0, R);
    cast(&mut t, "Cleave", &[u]); cast(&mut t, "Noxian Guillotine", &[e]); assert!(dead(&t, e));
}

#[test] fn ahri_nine_tailed_fox() {
    let mut t = lab(); t.legend(0, "Ahri, Nine-Tailed Fox"); t.put(0, "Watchful Sentry", B0); let e = t.base(1, "Lee Sin, Centered");
    pass_turn(&mut t, &[], true); t.mv(e, B0); run(&mut t, &[], true);
    assert_eq!(t.m(e), 5);
    pass_turn(&mut t, &[], true); assert_eq!(t.m(find_on(&t, "Lee Sin, Centered")), 6);
}

#[test] fn dragons_rage() {
    let mut t = lab(); let (e, e2) = (t.put(1, R, B0), t.put(1, R, B1)); t.hand(0, "Dragon's Rage");
    t.act("Play Dragon's Rage"); to_picks(&mut t); t.pick(e); dest(&mut t, B1); run(&mut t, &[e2], true);
    assert!(dead(&t, e) && dead(&t, e2));
}

#[test] fn yasuo_unforgiven() {
    let mut t = lab(); t.legend(0, "Yasuo, Unforgiven"); let u = t.base(0, R);
    act(&mut t, "Yasuo, Unforgiven"); dest(&mut t, B0); run(&mut t, &[], true);
    assert_eq!(t.at(u), Some(B0));
    let mut t = lab(); t.legend(0, "Yasuo, Unforgiven"); let u = t.put(0, R, B0);
    act(&mut t, "Yasuo, Unforgiven"); run(&mut t, &[], true);
    assert_eq!(t.at(u), Some(BASE0));
}

#[test] fn lee_sin_blind_monk() {
    let mut t = lab(); let l = t.legend(0, "Lee Sin, Blind Monk"); let (u, extra, e) = (t.base(0, R), t.base(0, "Recruit"), t.base(1, R));
    act(&mut t, "Lee Sin, Blind Monk"); to_picks(&mut t);
    assert!(offered(&mut t, u) && offered(&mut t, extra) && !offered(&mut t, e));
    run(&mut t, &[u], true); assert_eq!((t.g().o(u).buffs, t.g().o(extra).buffs), (1, 0)); assert!(t.g().o(l).exhausted);
    assert!(!t.options().iter().any(|o| o.1.starts_with("Lee Sin")));
}

#[test] fn last_breath() {
    let mut t = lab(); let u = t.base(0, R); t.g.om(u).exhausted = true; let e = t.put(1, "Lee Sin, Centered", B0); t.hand(0, "Last Breath");
    cast(&mut t, "Last Breath", &[u, e]); assert!(!t.g().o(u).exhausted); assert_eq!(t.g().o(e).damage, 5);
}

#[test] fn leona_radiant_dawn() {
    let mut t = lab(); t.legend(0, "Leona, Radiant Dawn"); let u = t.base(0, R); let e = t.put(1, "Pit Rookie", B0);
    t.hand(0, "Zenith Blade"); t.act("Play Zenith Blade"); run(&mut t, &[e], false);
    assert!(t.g().o(e).stunned && t.g().o(u).buffs == 1);
}

#[test] fn zenith_blade() {
    let mut t = lab(); let u = t.base(0, "Lee Sin, Centered"); let e = t.put(1, "Watchful Sentry", B0); t.hand(0, "Zenith Blade");
    t.act("Play Zenith Blade"); run(&mut t, &[e, u], true);
    assert!(dead(&t, e) || t.g().o(e).stunned); assert_eq!(t.at(u), Some(B0));
    let mut t = lab(); let u = t.base(0, R); let e = t.put(1, "Pit Rookie", B0); t.hand(0, "Zenith Blade");
    t.act("Play Zenith Blade"); run(&mut t, &[e], false);
    assert!(t.g().o(e).stunned); assert_eq!(t.at(u), Some(BASE0));
}

#[test] fn teemo_swift_scout() {
    let mut t = lab(); t.legend(0, "Teemo, Swift Scout"); let u = t.base(0, "Teemo, Scout");
    act(&mut t, "Teemo, Swift Scout"); run(&mut t, &[u], true); assert_eq!(zone(&t, u), Zone::Hand);
}

#[ignore = "engine: CHEAP_HIDE makes hide free instead of [1] energy"]
#[test] fn teemo_swift_scout_hide() {
    let mut t = Lab::new(); t.legend(0, "Teemo, Swift Scout"); t.put(0, "Recruit", B0); t.hand(0, "Fight or Flight"); t.runes(0, "Fury", 1);
    let n = free(&t, 0); act(&mut t, "Hide Fight or Flight"); run(&mut t, &[], true); assert_eq!(n - free(&t, 0), 1);
}

#[test] fn guerilla_warfare() {
    let mut t = lab(); let (a, b, c) = (t.trash(0, "Fight or Flight"), t.trash(0, "Facebreaker"), t.trash(0, "Cleave")); t.put(0, "Recruit", B0);
    t.hand(0, "Guerilla Warfare"); t.act("Play Guerilla Warfare"); to_picks(&mut t); assert!(offered(&mut t, a) && offered(&mut t, b) && !offered(&mut t, c));
    run(&mut t, &[a, b], true); assert_eq!((zone(&t, a), zone(&t, b), zone(&t, c)), (Zone::Hand, Zone::Hand, Zone::Trash));
    let n = free(&t, 0); act(&mut t, "Hide Fight or Flight"); run(&mut t, &[], true); assert_eq!(free(&t, 0), n);
}

#[test] fn siphon_power() {
    let mut t = lab(); let (f, o) = (t.put(0, R, B0), t.put(0, "Recruit", B1)); t.hand(0, "Siphon Power");
    t.act("Play Siphon Power"); pick_bf0(&mut t); run(&mut t, &[], true);
    assert_eq!((t.m(f), t.m(o)), (6, 1));
    pass_turn(&mut t, &[], false); assert_eq!(t.m(f), 5);
    let mut t = lab(); let (e, o) = (t.put(1, "Pit Rookie", B0), t.put(1, "Recruit", B1)); t.hand(0, "Siphon Power");
    t.act("Play Siphon Power"); pick_bf0(&mut t); run(&mut t, &[], true);
    assert_eq!((t.m(e), t.m(o)), (1, 1));
}

#[test] fn miss_fortune_bounty_hunter() {
    let mut t = lab(); t.legend(0, "Miss Fortune, Bounty Hunter"); let u = t.base(0, R);
    act(&mut t, "Miss Fortune, Bounty"); run(&mut t, &[u], true); assert_eq!(kw(t.g(), u, Kw::Ganking), 1);
    pass_turn(&mut t, &[], false); assert_eq!(kw(t.g(), u, Kw::Ganking), 0);
}

#[test] fn bullet_time() {
    let mut t = lab(); let (e, e2, f) = (t.put(1, "Pit Rookie", B0), t.put(1, "Watchful Sentry", B0), t.put(0, R, B0)); t.hand(0, "Bullet Time");
    t.act("Play Bullet Time"); pick_bf0(&mut t); to_nums(&mut t); t.opt(Opt::Num(2)); run(&mut t, &[], true);
    assert!(dead(&t, e) && dead(&t, e2) && !dead(&t, f));
}

#[test] fn altar_to_unity() {
    let mut t = lab(); t.bf(0, "Altar to Unity"); t.put(0, R, B0); pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Recruit"), 1); assert_eq!(t.at(find_on(&t, "Recruit")), Some(BASE0));
}

#[test] fn aspirants_climb() {
    let mut t = lab(); t.bf(0, "Aspirant's Climb"); assert_eq!(t.g().victory(), 9);
    let t = lab(); assert_eq!(t.g().victory(), 8);
}

#[test] fn back_alley_bar() {
    let mut t = lab(); t.bf(0, "Back-Alley Bar"); let u = t.put(0, R, B0); t.mv(u, BASE0); run(&mut t, &[], true);
    assert_eq!(t.m(u), 6); pass_turn(&mut t, &[], false); assert_eq!(t.m(u), 5);
}

#[test] fn bandle_tree() {
    let mut t = lab(); t.bf(0, "Bandle Tree"); t.put(0, "Recruit", B0); t.hand(0, "Fight or Flight"); t.hand(0, "Facebreaker");
    act(&mut t, "Hide Fight or Flight"); run(&mut t, &[], true); act(&mut t, "Hide Facebreaker"); run(&mut t, &[], true);
    assert_eq!(t.g().bfs[0].face.len(), 2);
    let mut t = lab(); t.put(0, "Recruit", B0); t.hand(0, "Fight or Flight"); t.hand(0, "Facebreaker");
    act(&mut t, "Hide Fight or Flight"); run(&mut t, &[], true); assert!(!t.options().iter().any(|o| o.1.starts_with("Hide Facebreaker")));
}

#[test] fn fortified_position() {
    let mut t = lab(); t.bf(0, "Fortified Position"); let u = t.put(0, R, B0); let e = t.base(1, "Master Yi, Honed");
    pass_turn(&mut t, &[], true); t.mv(e, B0); run(&mut t, &[u], true);
    assert!(!dead(&t, u)); // 5 Might + Shield 2 lives through 6
}

#[test] fn navori_fighting_pit() {
    let mut t = lab(); t.bf(0, "Navori Fighting Pit"); let (a, b) = (t.put(0, R, B0), t.put(0, "Recruit", B0));
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[a], true); assert_eq!((t.g().o(a).buffs, t.g().o(b).buffs), (1, 0));
}

#[test] fn obelisk_of_power() {
    let mut t = lab(); t.bf(0, "Obelisk of Power"); t.g.pl[1].turns = 0; let n = t.g.pl[1].runes.len(); pass_turn(&mut t, &[], true);
    assert_eq!(t.g().pl[1].runes.len(), n + 4);
    let mut t = lab(); t.g.pl[1].turns = 0; let n = t.g.pl[1].runes.len(); pass_turn(&mut t, &[], true);
    assert_eq!(t.g().pl[1].runes.len(), n + 3);
}

#[test] fn reavers_row() {
    let mut t = lab(); t.bf(0, "Reaver's Row"); let u = t.put(0, "Lee Sin, Centered", B0); let e = t.base(1, "Watchful Sentry");
    pass_turn(&mut t, &[], true); t.mv(e, B0); run(&mut t, &[u], true); assert_eq!(t.at(u), Some(BASE0));
    let mut t = lab(); t.bf(0, "Reaver's Row"); let u = t.put(0, "Lee Sin, Centered", B0); let e = t.base(1, "Watchful Sentry");
    pass_turn(&mut t, &[], true); t.mv(e, B0); run(&mut t, &[], false); assert_eq!(t.at(u), Some(B0));
}

#[test] fn the_arenas_greatest() {
    let mut t = lab(); t.bf(0, "The Arena's Greatest"); t.g.pl[1].turns = 0; pass_turn(&mut t, &[], true); assert_eq!(t.score(1), 1);
    let mut t = lab(); t.g.pl[1].turns = 0; pass_turn(&mut t, &[], true); assert_eq!(t.score(1), 0);
}

#[test] fn the_dreaming_tree() {
    let mut t = lab(); t.bf(0, "The Dreaming Tree"); let u = t.put(0, R, B0); t.hand(0, "Cleave"); t.hand(0, "Cleave");
    let h = t.hand_n(0); cast(&mut t, "Cleave", &[u]); assert_eq!(t.hand_n(0), h); // spent 1, drew 1
    cast(&mut t, "Cleave", &[u]); assert_eq!(t.hand_n(0), h - 1);
}

#[test] fn the_grand_plaza() {
    let mut t = lab(); t.bf(0, "The Grand Plaza"); for _ in 0..7 { t.put(0, "Recruit", B0); }
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert_eq!(t.g().winner, Some(0));
    let mut t = lab(); t.bf(0, "The Grand Plaza"); for _ in 0..6 { t.put(0, "Recruit", B0); }
    pass_turn(&mut t, &[], true); pass_turn(&mut t, &[], true); assert!(t.g().winner.is_none());
}

#[test] fn windswept_hillock() {
    let mut t = lab(); t.bf(0, "Windswept Hillock"); let (a, b) = (t.put(0, R, B0), t.put(0, R, B1));
    assert_eq!((kw(&t.g, a, Kw::Ganking), kw(&t.g, b, Kw::Ganking)), (1, 0));
}

#[test] fn annie_fiery() {
    let mut t = lab(); t.base(0, "Annie, Fiery"); let e = t.put(1, "Lee Sin, Centered", B0); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[e]); assert_eq!(t.g().o(e).damage, 4);
}

#[test] fn firestorm() {
    let mut t = lab(); let (e, e2, f, o) = (t.put(1, "Pit Rookie", B0), t.put(1, "Watchful Sentry", B0), t.put(0, R, B0), t.put(1, "Recruit", B1));
    t.hand(0, "Firestorm"); t.act("Play Firestorm"); pick_bf0(&mut t); run(&mut t, &[], true);
    assert!(dead(&t, e) && dead(&t, e2) && !dead(&t, f) && !dead(&t, o));
}

#[test] fn incinerate() {
    let mut t = lab(); let (a, extra, b) = (t.put(1, R, B0), t.put(1, "Lee Sin, Centered", B1), t.base(1, "Pit Rookie")); t.hand(0, "Incinerate");
    t.act("Play Incinerate"); to_picks(&mut t); assert!(offered(&mut t, a) && offered(&mut t, extra) && !offered(&mut t, b));
    run(&mut t, &[a], true); assert_eq!(t.g().o(a).damage, 2);
}

#[test] fn master_yi_honed() {
    let mut t = lab(); t.hand(0, "Master Yi, Honed"); t.act("Play Master Yi, Honed"); run(&mut t, &[], true);
    let y = find_on(&t, "Master Yi, Honed");
    assert!(!t.g().o(y).exhausted); assert_eq!(kw(t.g(), y, Kw::Ganking), 1); assert_eq!(t.m(y), 6);
}

#[test] fn master_yi_meditative() {
    let mut t = lab(); let y = t.base(0, "Master Yi, Meditative"); assert_eq!(t.m(y), 8);
    let mut t = bare(&[("Fury", 7)]); let y = t.base(0, "Master Yi, Meditative"); assert_eq!(t.m(y), 4);
}

#[test] fn lux_illuminated() {
    let mut t = lab(); let l = t.base(0, "Lux, Illuminated"); t.hand(0, "Progress Day");
    for _ in 0..4 { t.deck(0, "Watchful Sentry"); } cast(&mut t, "Progress Day", &[]); assert_eq!(t.m(l), 8);
    pass_turn(&mut t, &[], false); assert_eq!(t.m(find_on(&t, "Lux, Illuminated")), 5);
    let mut t = lab(); let l = t.base(0, "Lux, Illuminated"); let u = t.base(0, R); t.hand(0, "Stupefy");
    cast(&mut t, "Stupefy", &[u]); assert_eq!(t.m(l), 5);
}

#[test] fn gentlemens_duel() {
    let mut t = lab(); let (a, extra, b) = (t.base(0, R), t.base(0, "Recruit"), t.base(1, "Pit Rookie")); t.hand(0, "Gentlemen's Duel");
    t.act("Play Gentlemen's Duel"); to_picks(&mut t); assert!(offered(&mut t, a) && offered(&mut t, extra) && !offered(&mut t, b));
    run(&mut t, &[a, b], true); assert!(dead(&t, b) && !dead(&t, a));
}

#[test] fn annie_stubborn() {
    let mut t = lab(); let (s, s2, u) = (t.trash(0, "Cleave"), t.trash(0, "Stupefy"), t.trash(0, "Pit Rookie")); t.hand(0, "Annie, Stubborn");
    t.act("Play Annie, Stubborn"); to_picks(&mut t); assert!(offered(&mut t, s) && offered(&mut t, s2) && !offered(&mut t, u));
    run(&mut t, &[s], true); assert_eq!(zone(&t, s), Zone::Hand);
}

#[test] fn blast_of_power() {
    let mut t = lab(); let (a, extra, b) = (t.put(1, R, B0), t.put(1, "Lee Sin, Centered", B1), t.base(1, "Pit Rookie")); t.hand(0, "Blast of Power");
    t.act("Play Blast of Power"); to_picks(&mut t); assert!(offered(&mut t, a) && offered(&mut t, extra) && !offered(&mut t, b));
    run(&mut t, &[a], true); assert!(dead(&t, a) && !dead(&t, b));
}

#[test] fn lux_crownguard() {
    let mut t = lab(); let l = t.base(0, "Lux, Crownguard"); act(&mut t, "Lux, Crownguard"); run(&mut t, &[], true);
    assert!(t.g().o(l).exhausted); assert!(t.g().pl[0].pool.iter().any(|q| q.e == 2 && q.restr == 1));
}

#[test] fn recruit_the_vanguard() {
    let mut t = lab(); t.hand(0, "Recruit the Vanguard"); cast(&mut t, "Recruit the Vanguard", &[]);
    assert_eq!(count(&t, 0, "Recruit"), 4);
    assert!(t.g().units().filter(|&o| t.g().c(o).name == "Recruit").all(|o| t.m(o) == 1 && t.g().o(o).exhausted));
}

#[test] fn vanguard_attendant() {
    let mut t = lab(); t.hand(0, "Vanguard Attendant"); cast(&mut t, "Vanguard Attendant", &[]);
    assert!(!t.g().o(find_on(&t, "Vanguard Attendant")).exhausted);
}

#[test] fn annie_dark_child() {
    let mut t = lab(); t.legend(0, "Annie, Dark Child"); for k in 0..2 { let r = t.g.pl[0].runes[k]; t.g.om(r).exhausted = true }
    let n = free(&t, 0); pass_turn(&mut t, &[], true); assert_eq!(free(&t, 0), n + 2);
}

#[test] fn tibbers() {
    let mut t = lab(); let (a, b, c) = (t.put(0, R, B0), t.put(1, "Lee Sin, Centered", B1), t.base(0, "Pit Rookie")); t.hand(0, "Tibbers");
    play_at(&mut t, "Tibbers", BASE0, &[]); assert_eq!((t.g().o(a).damage, t.g().o(b).damage, t.g().o(c).damage), (3, 3, 0));
}

#[test] fn highlander() {
    let mut t = lab(); let u = t.put(0, "Watchful Sentry", B0); t.hand(0, "Highlander"); t.hand(0, "Hextech Ray");
    cast(&mut t, "Highlander", &[u]); cast(&mut t, "Hextech Ray", &[u]);
    assert!(!dead(&t, u) && t.at(u) == Some(BASE0) && t.g().o(u).exhausted && t.g().o(u).damage == 0);
}

#[test] fn lux_lady_of_luminosity() {
    let mut t = lab(); t.legend(0, "Lux, Lady of Luminosity"); t.hand(0, "Progress Day");
    for _ in 0..4 { t.deck(0, "Watchful Sentry"); } let h = t.hand_n(0); cast(&mut t, "Progress Day", &[]); assert_eq!(t.hand_n(0), h - 1 + 4 + 1);
    let mut t = lab(); t.legend(0, "Lux, Lady of Luminosity"); t.hand(0, "Stupefy"); let h = t.hand_n(0); let u = t.base(0, R);
    cast(&mut t, "Stupefy", &[u]); assert_eq!(t.hand_n(0), h); // spent 1, stupefy draws 1, no lux draw
}

#[test] fn final_spark() {
    let mut t = lab(); let u = t.base(1, "Lee Sin, Centered"); t.hand(0, "Final Spark"); cast(&mut t, "Final Spark", &[u]); assert!(dead(&t, u));
}

#[test] fn garen_might_of_demacia() {
    let mut t = lab(); t.legend(0, "Garen, Might of Demacia"); t.put(1, "Pit Rookie", B0);
    let u = t.base(0, R); let extras: Vec<O> = (0..3).map(|_| t.base(0, R)).collect();
    t.mv(u, B0); run(&mut t, &extras, true); assert_eq!(t.hand_n(0), 2);
    let mut t = lab(); t.legend(0, "Garen, Might of Demacia"); t.put(1, "Pit Rookie", B0); let u = t.base(0, R);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 0);
}

#[test] fn decisive_strike() {
    let mut t = lab(); let (a, b, c) = (t.base(0, R), t.put(0, "Recruit", B0), t.base(1, "Pit Rookie")); t.hand(0, "Decisive Strike");
    cast(&mut t, "Decisive Strike", &[]); assert_eq!((t.m(a), t.m(b), t.m(c)), (7, 3, 2));
    pass_turn(&mut t, &[], false); assert_eq!((t.m(a), t.m(b)), (5, 1));
}
