//! Stronger checks for cards whose earlier tests still passed with an empty script,
//! and for Equipment effect text on the unit that wears it.
use riftbound_engine::{db::*, g::*, lab::*};
mod common;
use common::*;
const R: &str = "Battering Ram"; // 5 Might, no abilities

fn hold_twice(t: &mut Lab) { pass_turn(t, &[], false); pass_turn(t, &[], false); }
/// Attach before the game starts. Sets `hid_turn` so "attached this turn" effects apply.
fn wear(t: &mut Lab, n: &str, u: O) -> O {
    let e = t.base(0, n); t.g.om(e).host = u; t.g.om(e).loc = t.g.o(u).loc; t.g.om(e).hid_turn = t.g.turn; e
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

#[test] fn forgotten_library() {
    let mut t = lab(); t.bf(0, "Forgotten Library"); t.put(0, "Recruit", B0);
    let top = t.deck(0, "Stupefy"); t.hand(0, "Onslaught"); let u = t.base(0, R);
    cast(&mut t, "Onslaught", &[u, top]); assert_ne!(t.g().pl[0].deck.last().copied(), Some(top));
}

#[test] fn renekton_rage_fueled() {
    let mut t = Lab::new(); t.runes(0, "Fury", 4); let r = t.base(0, "Renekton, Rage Fueled"); let e = t.put(1, "Seraphic Wyvern", B0);
    t.mv(r, B0); run(&mut t, &[], true); assert!(dead(&t, e));
}

#[test] fn riven_shattered() {
    let mut t = lab(); let r = t.base(0, "Riven, Shattered"); wear(&mut t, "Cloth Armor", r); let e = t.put(1, R, B0);
    t.mv(r, B0); run(&mut t, &[e], true); assert!(dead(&t, e));
}

#[test] fn nasus_ascended() {
    let mut t = lab(); t.bf(0, "Minefield"); let n = t.base(0, "Nasus, Ascended"); t.g.om(n).emp = 1;
    t.mv(n, B0); run(&mut t, &[], true); assert_eq!(t.score(0), 2);
}

#[test] fn patched_porobot() {
    let mut t = lab(); for _ in 0..3 { t.base(0, "Gold"); } t.deck(0, "Stupefy"); t.hand(0, "Patched Porobot");
    cast(&mut t, "Patched Porobot", &[]); assert_eq!(t.hand_n(0), 1);
}

#[test] fn gangplank_naval() {
    let mut t = lab(); let g = t.put(0, "Gangplank, Naval", B0); t.g.om(g).emp = 1; t.hand(1, "Back Off");
    pass_turn(&mut t, &[], false); cast(&mut t, "Back Off", &[g]);
    assert_eq!(t.m(g), 9); assert!(!t.g().o(g).stunned);
}

#[test] fn renekton_brute() {
    let mut t = lab(); let r = t.base(0, "Renekton, Brute"); t.hand(0, "Punch First");
    cast(&mut t, "Punch First", &[r]); act(&mut t, "Renekton, Brute"); run(&mut t, &[], true);
    assert_eq!((t.m(r), t.g().o(r).emp, kw(t.g(), r, Kw::Deflect), kw(t.g(), r, Kw::Ganking)), (10, 1, 1, 1));
}

#[test] fn shady_spectacles() {
    let mut t = lab(); let a = t.base(0, R); let b = t.base(0, "Recruit"); t.hand(0, "Shady Spectacles");
    cast(&mut t, "Shady Spectacles", &[]); act(&mut t, "Shady Spectacles"); run(&mut t, &[b, a], true);
    assert_eq!(t.m(b), 5);
}

#[test] fn lightning_rush() {
    let mut t = lab(); let a = t.deck(0, "Cleave"); let b = t.deck(0, "Stupefy"); let c = t.deck(0, "Punch First");
    t.hand(0, "Lightning Rush"); cast(&mut t, "Lightning Rush", &[c]);
    assert_eq!((zone(&t, c), zone(&t, a), zone(&t, b)), (Zone::Hand, Zone::Trash, Zone::Trash));
}

#[test] fn dragon_roost() {
    let mut t = lab(); t.bf(0, "Dragon Roost"); t.hand(0, "Eager Drakehound"); let n = t.g.pl[0].runes.len();
    play_at(&mut t, "Eager Drakehound", B0, &[]);
    assert_eq!(t.at(find_on(&t, "Eager Drakehound")), Some(B0)); assert_eq!(t.g().pl[0].runes.len(), n - 3);
}

#[test] fn heisho_shell_of_the_world() {
    let mut t = lab(); t.bf(0, "Heisho, Shell of the World"); let v = t.put(1, "Volibear, Furious", B0);
    t.hand(0, "Hextech Ray"); let n = t.g.pl[0].runes.len(); cast(&mut t, "Hextech Ray", &[v]);
    assert_eq!(t.g().pl[0].runes.len(), n - 1);
}

#[test] fn riven_broken_blade() {
    let mut t = lab(); let r = t.base(0, "Riven, Broken Blade"); t.put(1, "Recruit", B0);
    t.bf(0, "Minefield"); t.mv(r, B0); run(&mut t, &[], true); assert_eq!(t.g().o(r).buffs, 1);
}

#[test] fn kaisa_rebel() {
    let mut t = lab(); let k = t.base(0, "Kai'Sa, Rebel"); let e = t.put(1, R, B0); t.hand(0, "Onslaught");
    t.mv(k, B0); assert!(t.can("Play Onslaught")); run(&mut t, &[e], true); assert!(!dead(&t, k) && dead(&t, e));
}

#[test] fn graves_blasting_through() {
    let mut t = lab(); let g = t.base(0, "Graves, Blasting Through"); let a = t.put(1, "Noxus Hopeful", B0); let b = t.put(1, "Wizened Elder", B0);
    t.mv(g, B0); run(&mut t, &[], true); assert!(dead(&t, a) && dead(&t, b));
}

#[test] fn seraphic_wyvern() {
    let mut t = lab(); t.base(0, "Seraphic Wyvern"); t.hand(0, "Mobilize"); let n = t.g.pl[0].runes.len();
    cast(&mut t, "Mobilize", &[]); assert_eq!(t.g().pl[0].runes.len(), n + 2);
}

#[test] fn momentary_companion() {
    let mut t = lab(); t.put(0, R, B0); t.hidden(0, "Momentary Companion", 0); let e = t.base(1, R);
    pass_turn(&mut t, &[], false); t.mv(e, B0); when(&mut t, "Play Momentary Companion from hidden"); run(&mut t, &[], true);
    assert!(kw(t.g(), find_on(&t, "Momentary Companion"), Kw::Temporary) > 0);
}

#[test] fn mechanical_bandit() {
    let mut t = lab(); t.base(0, "Mechanical Bandit"); t.deck(0, R); t.deck(0, "Stupefy"); t.deck(1, R);
    hold_twice(&mut t); assert_eq!(t.hand_n(0), 2);
}

#[test] fn concert_poster() {
    let mut t = lab(); t.hand(0, "Concert Poster"); t.act("Play Concert Poster"); run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Recruit"), 1); assert_eq!(t.at(find_on(&t, "Recruit")), Some(BASE0));
}

#[test] fn mournful_spirit() {
    let mut t = lab(); let s = t.put(0, "Mournful Spirit", B0); let e = t.put(1, R, B0);
    t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[s, e]); assert!(dead(&t, e));
}

#[test] fn heimerdinger_academy_instructor() {
    let mut t = lab(); t.put(0, "Heimerdinger, Academy Instructor", B0); t.hand(0, "Guards!");
    t.act("Play Guards!"); run(&mut t, &[], true); assert_eq!((count(&t, 0, "Mech"), count(&t, 0, "Sand Soldier")), (1, 0));
}

#[test] fn jarvan_iv_royal_heir() {
    // Done ends the group-move; the attack trigger then moves the Ram. Without it the Ram stays at base.
    let mut t = lab(); let j = t.base(0, "Jarvan IV, Royal Heir"); let u = t.base(0, R); t.put(1, "Recruit", B0);
    t.mv(j, B0); t.act("Done"); run(&mut t, &[u], true); assert_eq!(t.at(u), Some(B0));
}

#[test] fn chronobreak() {
    let mut t = lab(); let u = t.put(0, R, B0); t.hand(0, "Chronobreak"); t.act("Play Chronobreak");
    for _ in 0..80 {
        if matches!(t.kind(), Some(Dk::Main) | None) { break }
        let v = t.options();
        if v.iter().any(|x| x.2 == Opt::At(BASE0)) { t.opt(Opt::At(BASE0)); continue }
        if v.iter().any(|x| x.2 == Opt::Pick(u)) { t.pick(u); continue }
        if v.iter().any(|x| x.2 == Opt::Num(1)) { t.opt(Opt::Num(1)); continue }
        let l = ["Yes", "Done"].iter().find(|w| v.iter().any(|x| x.1 == **w)).map_or(v[0].1.clone(), |w| w.to_string()); t.act(&l);
    }
    assert_eq!(t.at(u), Some(BASE0));
}

#[test] fn orianna_lady_of_clockwork() {
    let mut t = lab(); t.legend(0, "Orianna, Lady of Clockwork"); let g = t.base(0, "Pack of Wonders");
    pass_turn(&mut t, &[], false); pass_turn(&mut t, &[g], true);
    assert!(t.g().o(g).unit); assert_eq!(t.m(g), 2);
}

#[test] fn durand_memorial() {
    // 4 combat: Tank on the Ram eats it and the Recruit lives. The first prompt is the Tank choice, not damage assignment.
    let mut t = lab(); t.bf(0, "Durand Memorial"); let rec = t.put(0, "Recruit", B0); let ram = t.put(0, R, B0);
    let a = t.base(1, "Noxus Hopeful"); pass_turn(&mut t, &[], false); t.mv(a, B0);
    assert_eq!(t.game().dec().unwrap().prompt, "Choose a unit");
    t.pick(ram); run(&mut t, &[], true); assert!(!dead(&t, rec));
}

// ---- List B: Equipment effect text on the unit that wears it ----
// The Zero Drive's deathknell banish is asserted in the_zero_drive above.

#[test] fn serrated_dirk() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Serrated Dirk", u); assert_eq!(kw(&t.g, u, Kw::Assault), 2);
}

#[test] fn recurve_bow() {
    let mut t = lab(); let u = t.base(0, "Recruit"); wear(&mut t, "Recurve Bow", u); let e = t.put(1, "Pit Rookie", B0);
    t.mv(u, B0); run(&mut t, &[e], true); assert!(dead(&t, e));
}

#[test] fn skyfall_of_areion() {
    let mut t = lab(); let k = t.put(0, "Kai'Sa, Survivor", B0); wear(&mut t, "Skyfall of Areion", k);
    t.deck(0, "Stupefy"); t.deck(0, "Cleave"); hold_twice(&mut t); assert_eq!(t.hand_n(0), 2);
}

#[test] fn dorans_shield() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Doran's Shield", u); assert!(kw(&t.g, u, Kw::Tank) > 0);
}

#[test] fn brutalizer() {
    let mut t = lab(); let u = t.base(0, "Recruit"); wear(&mut t, "Brutalizer", u); assert_eq!(t.g.might(u), 4);
}

#[test] fn guardian_angel() {
    let mut t = lab(); let u = t.put(0, "Recruit", B0); let e = wear(&mut t, "Guardian Angel", u);
    t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[u]);
    assert_eq!(t.at(u), Some(BASE0)); assert!(t.g().o(u).exhausted); assert_eq!(t.g().o(u).damage, 0); assert!(dead(&t, e));
}

#[test] fn cloth_armor() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Cloth Armor", u); assert_eq!(kw(&t.g, u, Kw::Shield), 2);
}

#[test] fn experimental_hexplate() {
    let mut t = lab(); let u = t.base(0, "Recruit"); wear(&mut t, "Experimental Hexplate", u); assert!(t.g.tag(u, "Mech"));
}

#[test] fn world_atlas() {
    let mut t = lab(); let u = t.put(0, R, B0); wear(&mut t, "World Atlas", u); hold_twice(&mut t);
    assert_eq!(count(&t, 0, "Gold"), 2); assert!(t.g().board.iter().filter(|&&o| t.g().c(o).name == "Gold").all(|&o| t.g().o(o).exhausted));
}

#[test] fn hexdrinker() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Hexdrinker", u); assert!(kw(&t.g, u, Kw::Deflect) > 0);
}

#[test] fn warmogs_armor() {
    let mut t = lab(); t.bf(0, "Minefield"); let u = t.base(0, R); wear(&mut t, "Warmog's Armor", u);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.g().o(u).buffs, 1);
}

#[test] fn trinity_force() {
    let mut t = lab(); let u = t.put(0, R, B0); wear(&mut t, "Trinity Force", u); hold_twice(&mut t); assert_eq!(t.score(0), 2);
}

#[test] fn boneshiver() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Boneshiver", u); let n = t.g.pl[0].runes.len();
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.g().pl[0].runes.len(), n + 1);
}

#[test] fn dorans_ring() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Doran's Ring", u); let d = t.hand(0, "Stupefy"); let w = t.deck(0, "Cleave");
    t.mv(u, B0); run(&mut t, &[d], true); assert_eq!((zone(&t, d), zone(&t, w)), (Zone::Trash, Zone::Hand));
}

#[test] fn boots_of_swiftness() {
    let mut t = lab(); let u = t.put(0, R, B0); wear(&mut t, "Boots of Swiftness", u);
    assert!(t.options().iter().any(|x| x.2 == Opt::Move(u, B1)));
}

#[test] fn cull() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Cull", u); t.mv(u, B0); run(&mut t, &[], true);
    assert_eq!(count(&t, 0, "Gold"), 1); assert!(t.g().o(find_on(&t, "Gold")).exhausted);
}

#[test] fn last_rites() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Last Rites", u); let p = t.trash(0, "Pit Rookie");
    t.mv(u, B0); run(&mut t, &[p], true); assert_eq!(count(&t, 0, "Pit Rookie"), 1);
}

#[test] fn eye_of_the_herald() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Eye of the Herald", u); t.mv(u, B0); run(&mut t, &[], true);
    assert_eq!(t.at(find_on(&t, "Recruit")), Some(B0));
}

#[test] fn sacred_shears() {
    let mut t = lab(); t.deck(0, "Stupefy"); let u = t.put(0, "Pit Rookie", B0); wear(&mut t, "Sacred Shears", u);
    t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[u]); assert_eq!(t.hand_n(0), 1);
}

#[test] fn forgefire_cape() {
    let mut t = lab(); let u = t.base(0, "Recruit"); wear(&mut t, "Forgefire Cape", u);
    let a = t.put(1, "Riven, Shattered", B0); let b = t.put(1, "Riven, Shattered", B0);
    t.mv(u, B0); run(&mut t, &[], true); assert!(dead(&t, a) && dead(&t, b));
}

#[test] fn rabadons_deathcrown() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Rabadon's Deathcrown", u); let e = t.put(1, R, B0);
    t.hand(0, "Hextech Ray"); cast(&mut t, "Hextech Ray", &[e]); assert!(dead(&t, e)); let _ = u;
}

#[test] fn shurelyas_requiem() {
    let mut t = lab(); let a = t.put(0, R, B0); let b = t.put(0, "Recruit", B0); wear(&mut t, "Shurelya's Requiem", a);
    assert!(kw(&t.g, a, Kw::Ganking) > 0 && kw(&t.g, b, Kw::Ganking) > 0);
}

#[test] fn blighted_battleaxe() {
    let mut t = lab(); let u = t.put(0, "Scuttle Crab", B0); let e = wear(&mut t, "Blighted Battleaxe", u);
    pass_turn(&mut t, &[], false); assert_eq!(t.g().o(e).host, NO); assert!(dead(&t, u));
}

#[test] fn soul_sword() {
    let mut t = lab(); t.g.pl[0].xp = 3; let u = t.base(0, R); wear(&mut t, "Soul Sword", u); assert_eq!(t.g.might(u), 7);
}

#[test] fn hunters_machete() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Hunter's Machete", u); t.mv(u, B0); run(&mut t, &[], true);
    assert_eq!(t.g().pl[0].xp, 1);
}

#[test] fn hextech_gauntlets() {
    let mut t = lab(); t.deck(0, "Stupefy"); let u = t.base(0, R); wear(&mut t, "Hextech Gauntlets", u); t.put(1, "Recruit", B0);
    t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.hand_n(0), 1);
}

#[test] fn pendulum_blade() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Pendulum Blade", u); t.mv(u, B0); run(&mut t, &[], true); assert_eq!(t.m(u), 8);
}

#[test] fn hand_hammer() {
    let mut t = lab(); let u = t.put(0, R, B0); wear(&mut t, "Hand Hammer", u);
    assert_eq!(t.g.might(u), 6); t.put(0, "Recruit", B0); assert_eq!(t.g.might(u), 8); t.put(0, "Recruit", B0); assert_eq!(t.g.might(u), 6);
}

#[test] fn jagged_cutlass() {
    let mut t = lab(); let u = t.put(0, R, B0); wear(&mut t, "Jagged Cutlass", u); t.hand(1, "Charm");
    pass_turn(&mut t, &[], false); cast(&mut t, "Charm", &[u]); assert_eq!(t.at(u), Some(B0));
}

#[test] fn nazuman_ntofo() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Nazuman Ntofo", u); assert_eq!(kw(&t.g, u, Kw::Shield), 2);
}

#[test] fn protectors_shield() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Protector's Shield", u); assert!(kw(&t.g, u, Kw::Tank) > 0);
}

#[test] fn blade_of_the_exile() {
    let mut t = lab(); let u = t.base(0, R); wear(&mut t, "Blade of the Exile", u); assert!(kw(&t.g, u, Kw::Ganking) > 0);
}
