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
