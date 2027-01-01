//! Stronger checks for cards whose earlier tests still passed with an empty script,
//! and for Equipment effect text on the unit that wears it.
use riftbound_engine::{db::*, g::*, lab::*};
mod common;
use common::*;
const R: &str = "Battering Ram"; // 5 Might, no abilities

fn hold_twice(t: &mut Lab) { pass_turn(t, &[], false); pass_turn(t, &[], false); }
/// Attach before the game starts. Sets `hid_turn` so "attached this turn" effects apply.
fn wear(t: &mut Lab, n: &str, u: O) -> O {
    let e = t.base(0, n); t.g.om(e).host = u; t.g.om(e).hid_turn = t.g.turn; e
}

// ---- List A ----

#[test] fn volibear_furious() {
    // 9 combat vs two 5-Might units kills one; the 5 split first kills both.
    let mut t = lab(); let v = t.base(0, "Volibear, Furious"); let a = t.put(1, R, B0); let b = t.put(1, R, B0);
    t.mv(v, B0); run(&mut t, &[a, b], true); assert!(dead(&t, a) && dead(&t, b));
}

#[test] fn seal_of_focus() {
    let mut t = Lab::new(); t.runes(0, "Fury", 1); t.hand(0, "Charm"); t.base(1, R);
    assert!(!t.can("Play Charm"));
    let mut t = Lab::new(); t.runes(0, "Fury", 1); t.base(0, "Seal of Focus"); t.hand(0, "Charm"); let u = t.base(1, R);
    assert!(t.can("Play Charm")); cast(&mut t, "Charm", &[u]);
    assert!(t.g().o(find_on(&t, "Seal of Focus")).exhausted); assert_eq!(t.at(u), Some(B0));
}

#[test] fn singularity() {
    let mut t = lab(); let (a, b, c) = (t.put(1, R, B0), t.base(1, R), t.base(1, "Recruit"));
    t.hand(0, "Singularity"); cast(&mut t, "Singularity", &[a, b]);
    assert!(dead(&t, a) && dead(&t, b) && !dead(&t, c));
}

#[test] fn mobilize() {
    let mut t = lab(); t.deck(0, "Stupefy"); t.hand(0, "Mobilize"); let n = t.g.pl[0].runes.len();
    cast(&mut t, "Mobilize", &[]); assert_eq!((t.g().pl[0].runes.len(), t.hand_n(0)), (n + 1, 0));
    let mut t = lab(); t.g.pl[0].rdeck.clear(); t.deck(0, "Stupefy"); t.hand(0, "Mobilize");
    cast(&mut t, "Mobilize", &[]); assert_eq!(t.hand_n(0), 1);
}

#[test] fn pit_rookie() {
    let mut t = lab(); let k = t.base(0, "Clockwork Keeper"); t.hand(0, "Pit Rookie");
    cast(&mut t, "Pit Rookie", &[k]); assert_eq!(t.g().o(k).buffs, 1);
}

#[test] fn cithria_of_cloudfield() {
    let mut t = lab(); let c = t.base(0, "Cithria of Cloudfield"); t.hand(0, "Clockwork Keeper");
    t.act("Play Clockwork Keeper"); run(&mut t, &[], false); assert_eq!(t.g().o(c).buffs, 1);
}

#[test] fn traveling_merchant() {
    let mut t = lab(); let m = t.base(0, "Traveling Merchant"); let d = t.hand(0, "Stupefy"); let w = t.deck(0, "Cleave");
    t.mv(m, B0); run(&mut t, &[d], true);
    assert_eq!((zone(&t, d), zone(&t, w)), (Zone::Trash, Zone::Hand));
}

#[test] fn nocturne_horrifying() {
    let mut t = lab(); let s = t.base(0, "Apprentice Smith"); let n = t.deck(0, "Nocturne, Horrifying");
    t.mv(s, B0); run(&mut t, &[], true); assert!(t.at(n).is_some());
}

#[test] fn reckoners_arena() {
    let mut t = lab(); t.bf(0, "Reckoner's Arena"); t.put(0, "Kai'Sa, Survivor", B0); t.deck(0, "Stupefy"); t.deck(0, "Cleave");
    hold_twice(&mut t); assert_eq!(t.hand_n(0), 2);
    let mut t = lab(); t.put(0, "Kai'Sa, Survivor", B0); t.deck(0, "Stupefy"); t.deck(0, "Cleave");
    hold_twice(&mut t); assert_eq!(t.hand_n(0), 1);
}

#[test] fn vilemaws_lair() {
    let mut t = lab(); t.bf(0, "Vilemaw's Lair"); let u = t.put(0, R, B0); let w = t.put(0, "Recruit", B1);
    assert!(!t.options().iter().any(|x| x.2 == Opt::Move(u, BASE0)));
    assert!(t.options().iter().any(|x| x.2 == Opt::Move(w, BASE0)));
}

#[test] fn battering_ram() {
    let mut t = lab(); let u = t.base(0, "Recruit"); t.hand(0, "Cleave"); t.hand(0, R);
    cast(&mut t, "Cleave", &[u]); let n = free(&t, 0); cast(&mut t, R, &[]); assert_eq!(n - free(&t, 0), 4);
}

#[test] fn void_hatchling() {
    let mut t = lab(); t.base(0, "Void Hatchling"); let s = t.base(0, "Apprentice Smith"); let g = t.deck(0, "Pack of Wonders");
    t.mv(s, B0); run(&mut t, &[g], true); assert_ne!(zone(&t, g), Zone::Hand);
}

#[test] fn draven_vanquisher() {
    let mut t = lab(); let d = t.base(0, "Draven, Vanquisher"); t.put(1, "Recruit", B0);
    t.mv(d, B0); run(&mut t, &[], true); assert_eq!(count(&t, 0, "Gold"), 1); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
    let mut t = lab(); let d = t.base(0, "Draven, Vanquisher"); t.put(1, R, B0);
    t.mv(d, B0); run(&mut t, &[], true); assert_eq!(t.m(d), 6);
}

#[test] fn lucian_gunslinger() {
    // 2 Might + Assault 1 is 3 combat; +1 from the attack trigger kills a 4-Might unit.
    let mut t = lab(); let l = t.base(0, "Lucian, Gunslinger"); let e = t.put(1, "Noxus Hopeful", B0);
    t.mv(l, B0); run(&mut t, &[e], true); assert!(dead(&t, e));
}

#[test] fn aphelios_exalted() {
    let mut t = lab(); let a = t.base(0, "Aphelios, Exalted");
    for k in 0..2 { let r = t.g.pl[0].runes[k]; t.g.om(r).exhausted = true }
    t.hand(0, "Cloth Armor"); t.act("Play Cloth Armor"); run(&mut t, &[a], true);
    assert_eq!(t.g().pl[0].runes.iter().filter(|&&r| t.g().o(r).exhausted).count(), 1);
}

#[test] fn jax_unmatched() {
    let mut t = lab(); t.base(0, "Jax, Unmatched"); let u = t.base(0, R); t.hand(0, "Serrated Dirk");
    t.act("Play Serrated Dirk"); run(&mut t, &[u], true); assert_eq!(t.g().o(find_on(&t, "Serrated Dirk")).host, u);
}

#[test] fn svellsongur() {
    let mut t = lab(); let k = t.base(0, "Kai'Sa, Survivor"); let e = wear(&mut t, "Svellsongur", k);
    t.deck(0, "Stupefy"); t.deck(0, "Cleave"); t.mv(k, B0); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 2); let _ = e;
}

#[test] fn the_zero_drive() {
    let mut t = lab(); let u = t.put(0, "Pit Rookie", B0); let d = wear(&mut t, "The Zero Drive", u);
    t.hand(0, "Singularity"); cast(&mut t, "Singularity", &[u]); assert_eq!(zone(&t, u), Zone::Banish);
    act(&mut t, "The Zero Drive"); run(&mut t, &[], true); assert!(t.at(u).is_some()); let _ = d;
}

#[test] fn fae_porter() {
    let mut t = lab(); let f = t.base(0, "Fae Porter"); let u = t.base(0, R); t.put(0, "Recruit", B0);
    let n = t.g.pl[0].runes.len(); t.mv(f, B0); run(&mut t, &[u], true);
    assert_eq!(t.at(u), Some(B0)); assert_eq!(t.g().pl[0].runes.len(), n - 1);
}

#[test] fn fiora_grand_duelist() {
    let mut t = lab(); let l = t.legend(0, "Fiora, Grand Duelist"); let u = t.base(0, "Recruit");
    t.hand(0, "Punch First"); let n = t.g.pl[0].runes.len();
    cast(&mut t, "Punch First", &[u]); assert!(t.g().o(l).exhausted); assert_eq!(t.g().pl[0].runes.len(), n - 1);
}

#[test] fn lotus_trap() {
    let mut t = lab(); let u = t.put(1, R, B0); t.hand(0, "Lotus Trap"); t.hand(0, "Hextech Ray");
    t.act("Play Hextech Ray"); until(&mut t, &[u], true);
    when(&mut t, "Play Lotus Trap"); run(&mut t, &[u], true); assert!(dead(&t, u));
}

#[test] fn scuttle_crab() {
    let mut t = lab(); t.deck(0, "Stupefy"); t.hand(0, "Scuttle Crab"); cast(&mut t, "Scuttle Crab", &[]);
    assert_eq!(t.hand_n(0), 1);
    let mut t = lab(); let c = t.put(0, "Scuttle Crab", B0); t.hand(0, "Hextech Ray");
    cast(&mut t, "Hextech Ray", &[c]); assert_eq!(t.g().pl[0].xp, 1);
}

#[test] fn zilean_time_mage() {
    let mut t = lab(); t.put(0, "Zilean, Time Mage", B0); t.hand(0, "Guards!");
    t.act("Play Guards!"); run(&mut t, &[], true); assert_eq!(count(&t, 0, "Sand Soldier"), 2);
}

#[test] fn determined_sentry() {
    let mut t = lab(); let s = t.put(0, "Determined Sentry", B0); let r = t.put(0, "Recruit", B1);
    assert!(!t.options().iter().any(|x| x.2 == Opt::Move(s, BASE0)));
    assert!(t.options().iter().any(|x| x.2 == Opt::Move(r, BASE0)));
}

#[test] fn diana_scorn_of_the_moon() {
    let mut t = Lab::new(); t.g.pl[0].runes.clear(); t.g.pl[1].runes.clear();
    let d = t.legend(0, "Diana, Scorn of the Moon"); t.hand(0, "Stupefy"); t.deck(0, "Cleave");
    let u = t.base(0, R); t.put(1, R, B0); t.mv(u, B0);
    t.act("Diana, Scorn of the Moon: Add resources"); assert!(t.g().o(d).exhausted);
    when(&mut t, "Play Stupefy"); run(&mut t, &[u], true);
}
