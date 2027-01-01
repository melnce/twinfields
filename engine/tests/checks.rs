//! Situations from real games and current decks (strategy/engine_checks.md). Numbers match that list.
use riftbound_engine::{db::*, g::*, lab::*};

#[test] fn c01_switcheroo_swaps_might() {
    let mut t = Lab::new(); t.rich(1);
    let (a, r) = (t.base(0, "Sett, Kingpin"), t.base(0, "Ruin Runner"));
    let (d, m) = (t.put(1, "Illaoi, Prophet of the Great Kraken", B0), t.put(1, "Traveling Merchant", B0));
    let s = t.hand(1, "Switcheroo");
    t.mv(a, B0).pick(r); // both go
    t.act("Play Switcheroo").pick(m).pick(a).settle();
    let _ = (s, d);
    // 7 against 9 now: both attackers fall, Merchant survives with Sett's Might
    assert_eq!((t.at(a), t.at(r)), (None, None)); assert!(t.at(m).is_some()); assert_eq!(t.m(m), 5);
}
#[test] fn c02_ambusher_becomes_attacker() {
    let mut t = Lab::new(); t.rich(0);
    let a = t.base(0, "Ruin Runner"); let d = t.put(1, "Baron Nashor", B0); let e = t.put(1, "Sett, Kingpin", B0); t.hand(0, "Vi, Peacekeeper");
    t.mv(a, B0).act("Play Vi, Peacekeeper").settle();
    assert!(t.g().bfs[0].ctrl == 1); let _ = (d, e);
}
#[test] fn c03_illaoi_counts_tokens() {
    let mut t = Lab::new(); let i = t.base(0, "Illaoi, Prophet of the Great Kraken"); for _ in 0..7 { t.base(0, "Tentacle"); }
    assert_eq!(t.g.might(i), 11); let k = *t.g.board.last().unwrap(); t.g.kill(k, 1); assert_eq!(t.g.might(i), 10);
}
#[test] fn c04_harrowing_baron() {
    let mut t = Lab::new(); t.runes(0, "Chaos", 6); t.hand(0, "The Harrowing"); let b = t.trash(0, "Baron Nashor");
    t.act("Play The Harrowing").settle();
    assert_eq!(t.g().bfs.len(), 3); assert_eq!(t.at(b), Some(Loc::Bf(2))); assert!(t.g().o(b).exhausted); assert_eq!(t.g().pl[0].runes.len(), 1);
}
#[test] fn c05_baron_aura() {
    let mut t = Lab::new(); let v: Vec<O> = ["Illaoi, Prophet of the Great Kraken", "Vex, Apathetic", "Tideturner"].iter().map(|n| t.put(1, n, B0)).collect(); let b = t.base(1, "Baron Nashor");
    assert_eq!(v.iter().map(|&o| t.g.might(o)).collect::<Vec<_>>(), [6, 6, 4]); assert_eq!(t.g.might(b), 12);
}
#[test] fn c07_tideturner_swaps_baron_in() {
    let mut t = Lab::new(); t.rich(1); let k = t.base(0, "Kayle, Justified"); t.put(1, "Tentacle", B0); let b = t.put(1, "Baron Nashor", B1); let h = t.hidden(1, "Tideturner", 0);
    t.mv(k, B0).act("Play Tideturner from hidden").act("Yes").settle();
    assert_eq!(t.at(h), Some(B1)); assert_eq!(t.at(b), Some(B0)); assert_eq!(t.at(k), None);
}
#[test] fn c08_sett_saves() {
    let mut t = Lab::new(); t.runes(0, "Body", 2); let l = t.legend(0, "Sett, The Boss"); let k = t.base(0, "Traveling Merchant"); t.g.buff(k); t.put(1, "Ruin Runner", B0);
    t.mv(k, B0).pass().act("Yes").settle();
    assert_eq!(t.at(k), Some(BASE0)); assert!(t.g().o(l).exhausted); assert!(t.g().o(k).exhausted); assert_eq!(t.g().o(k).buffs, 0); assert_eq!(t.g().pl[0].runes.len(), 1);
}
#[test] fn c09_ready_and_attack_again() {
    let mut t = Lab::new(); t.rich(0); let s = t.base(0, "Sett, Kingpin"); t.hand(0, "First Mate");
    t.mv(s, B0).settle(); assert_eq!(t.score(0), 1);
    t.act("Play First Mate").act("Base").settle(); assert!(!t.g().o(s).exhausted);
    t.mv(s, BASE0).settle();
    assert_eq!(t.g().bfs[0].ctrl, 255); assert_eq!(t.score(0), 1);
}
#[test] fn c10_two_holds_win() {
    let mut t = Lab::new(); t.put(1, "Pit Rookie", B0); t.put(1, "Pit Rookie", B1); t.g.pl[1].score = 6; let n = t.g.pl[1].deck.len();
    t.act("End turn"); assert_eq!(t.g().winner, Some(1)); assert_eq!(t.g().pl[1].deck.len(), n);
}
#[test] fn c15_final_point() {
    let mut t = Lab::new(); t.g.pl[0].score = 7; let (a, b) = (t.base(0, "Pit Rookie"), t.base(0, "Pit Rookie"));
    t.mv(a, B0).act("Done").settle(); assert_eq!(t.score(0), 7); assert_eq!(t.hand_n(0), 1); t.mv(b, B1).settle(); assert_eq!(t.g().winner, Some(0));
}
#[test] fn c17_equal_might_all_die() {
    let mut t = Lab::new(); let (a, d) = (t.base(0, "Ruin Runner"), t.put(1, "Sett, Kingpin", B0));
    t.mv(a, B0).settle(); assert_eq!((t.at(a), t.at(d)), (None, None)); assert_eq!(t.g().bfs[0].ctrl, 255); assert_eq!(t.score(0), 0);
}
#[test] fn c18_attackers_recalled() {
    let mut t = Lab::new(); let (a, d) = (t.base(0, "Ruin Runner"), t.put(1, "Steel Paws", B0)); t.g.om(d).emp = 1; t.g.om(d).stunned = true;
    t.mv(a, B0).settle(); assert_eq!(t.at(a), Some(BASE0)); assert_eq!(t.at(d), Some(B0)); assert_eq!(t.g().bfs[0].ctrl, 1); assert_eq!(t.g().o(d).damage, 0); assert_eq!(t.score(1), 0);
}
#[test] fn c19_vex_stuns_baron() {
    let mut t = Lab::new(); t.runes(0, "Chaos", 10); t.put(1, "Vex, Apathetic", B0); let b = t.hand(0, "Baron Nashor");
    t.act("Play Baron Nashor").settle(); assert!(t.g().o(b).stunned); assert_eq!(t.at(b), Some(Loc::Bf(2)));
}
#[test] fn c20_temporal_breach_rockfall() {
    let mut t = Lab::new(); t.rich(0); t.bf(0, "Rockfall Path"); let d = t.put(1, "Ruin Runner", B0); let e = t.put(1, "Sett, Kingpin", B0); t.hand(0, "Temporal Breach");
    t.act("Play Temporal Breach"); let _ = d; t.settle(); assert_eq!(t.g().o(e).zone, Zone::Banish);
}
#[test] fn c21_breach_resets() {
    let mut t = Lab::new(); t.rich(0); let d = t.put(1, "Sett, Kingpin", B0); t.g.buff(d); t.hand(0, "Temporal Breach");
    t.act("Play Temporal Breach").settle(); assert_eq!(t.at(d), Some(B0)); assert!(t.g().o(d).exhausted); assert_eq!(t.g().o(d).buffs, 0);
}
#[test] fn c22_sacrifice_herald() {
    let mut t = Lab::new(); t.runes(0, "Chaos", 4); t.runes(0, "Order", 1); let h = t.base(0, "Rift Herald"); let b = t.hand(0, "Baron Nashor"); t.hand(0, "Sacrifice");
    t.act("Play Sacrifice"); assert_eq!(t.at(h), None); assert_eq!(t.hand_n(0), 1); t.pick(b).settle();
    assert_eq!(t.at(b), Some(Loc::Bf(2))); assert_eq!(t.hand_n(0), 2);
}
#[test] fn c23_scuttle_crab() {
    let mut t = Lab::new(); let c = t.base(0, "Scuttle Crab"); t.mv(c, B0).settle(); assert_eq!(t.score(0), 1); assert_eq!(t.at(c), Some(B0));
}
#[test] fn c24_tank_first() {
    let mut t = Lab::new(); let a = t.base(0, "Ruin Runner"); let (k, r) = (t.put(1, "Sett, Kingpin", B0), t.put(1, "Pit Rookie", B0));
    t.mv(a, B0).settle(); assert_eq!(t.at(k), None); assert!(t.at(r).is_some());
}
#[test] fn c25_assault_only_attacking() {
    let mut t = Lab::new(); let a = t.base(0, "Ruin Runner"); t.g.give_kw(a, Kw::Assault, 3); assert_eq!(t.g.might(a), 5); t.g.om(a).role = 2; assert_eq!(t.g.might(a), 5); t.g.om(a).role = 1; assert_eq!(t.g.might(a), 8);
}
#[test] fn c26_defy_limits() {
    for (spell, yes) in [("Discipline", true), ("Switcheroo", false)] {
        let mut t = Lab::new(); t.rich(0); t.rich(1); t.put(0, "Ruin Runner", B0); t.put(0, "Sett, Kingpin", B0); t.hand(0, spell); t.hand(1, "Defy"); t.hand(1, "Hush");
        t.act(&format!("Play {spell}")); while t.who() == Some(0) { let v = t.options(); let id = v[0].0; t.game().apply(id).unwrap(); }
        assert_eq!(t.can("Play Defy"), yes, "{spell}"); assert_eq!(t.can("Play Hush"), !yes, "{spell}");
    }
}
#[test] fn c27_undertitan_pays() {
    let mut t = Lab::new(); t.legend(0, "Rek'Sai, Void Burrower"); let m = t.deck(0, "First Mate"); t.deck(0, "Undertitan"); t.runes(0, "Body", 1); let a = t.base(0, "Ruin Runner");
    t.mv(a, B0).pass().act("Yes").pass().pick(m).act("Base").settle(); assert_eq!(t.at(m), Some(BASE0));
}
#[test] fn c28_flow_banishes() {
    let mut t = Lab::new(); t.rich(0); let l = t.hand(0, "Lightning Rush"); t.act("Play Lightning Rush").settle(); assert_eq!(t.g().o(l).zone, Zone::Trash); t.act("Play Lightning Rush").settle(); assert_eq!(t.g().o(l).zone, Zone::Banish);
}
#[test] fn c29_deploy_dies_on_hold() {
    let mut t = Lab::new(); let g = t.put(0, "Concert Poster", B0); t.put(1, "Pit Rookie", B0); t.act("End turn").settle(); assert_eq!(t.at(g), None); assert_eq!(t.score(1), 1);
}
#[test] fn hidden_needs_a_turn_and_is_free() {
    let mut t = Lab::new(); t.runes(0, "Chaos", 1); t.put(0, "Pit Rookie", B0); let h = t.hand(0, "Tideturner");
    t.opt(Opt::Hide(h, 0)); assert!(!t.can("Play Tideturner from hidden")); assert!(t.g().pl[0].runes.is_empty()); t.end(); assert_eq!(t.g().turn, 6);
    t.end(); assert!(t.can("Play Tideturner from hidden"));
}
#[test] fn cancel_restores() {
    let mut t = Lab::new(); t.rich(0); t.base(0, "Pit Rookie"); t.base(0, "Ruin Runner"); t.hand(0, "Discipline"); let n = t.options().len();
    t.act("Play Discipline").act("Cancel"); assert_eq!(t.options().len(), n); assert_eq!(t.hand_n(0), 1);
}
#[test] fn accelerate_and_deflect_cost() {
    let mut t = Lab::new(); t.runes(0, "Fury", 4); let r = t.hand(0, "Rek'Sai, Breacher"); t.act("Play Rek'Sai, Breacher").act("Yes").settle(); assert!(!t.g().o(r).exhausted); assert_eq!(t.g().pl[0].runes.len(), 3);
    let mut t = Lab::new(); t.runes(0, "Fury", 2); t.base(1, "Nasus, Ascended"); t.hand(0, "Falling Star"); assert!(!t.can("Play Falling Star"));
}
