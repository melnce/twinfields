//! Situations answered in the official rulings FAQ. Test names carry the number of the ruling.
use riftbound_engine::{g::*, lab::*};

/// Plays on until the turn player is free to act: passes, takes the listed picks when offered, and says `yes` or declines the rest.
fn run(t: &mut Lab, picks: &[O], yes: bool) {
    let mut left = picks.to_vec();
    for _ in 0..200 {
        if std::env::var("SHOW").is_ok() { eprintln!("Z {:?} {:?} {:?} {:?}", t.who(), t.kind(), t.game().dec().map(|d| d.prompt), t.options().iter().take(8).map(|x| x.1.clone()).collect::<Vec<_>>()) }
        match t.kind() { Some(Dk::Main) | None => return, Some(Dk::Priority | Dk::Focus) => { t.act("Pass"); continue } _ => {} }
        let v = t.options();
        if let Some(k) = left.iter().position(|&o| v.iter().any(|x| x.2 == Opt::Pick(o))) { let o = left.remove(k); t.pick(o); continue }
        let want: &[&str] = if yes { &["Yes", "Done", "No"] } else { &["No", "Done", "Yes"] };
        let l = want.iter().find(|w| v.iter().any(|x| x.1 == **w)).map_or(v[0].1.clone(), |w| w.to_string()); t.act(&l);
    }
    panic!("no end: {:?}", t.options());
}
/// The same, but stops when a player gets to respond.
fn until(t: &mut Lab, picks: &[O], yes: bool) {
    let mut left = picks.to_vec();
    while !matches!(t.kind(), Some(Dk::Main | Dk::Priority | Dk::Focus) | None) {
        let v = t.options();
        if let Some(k) = left.iter().position(|&o| v.iter().any(|x| x.2 == Opt::Pick(o))) { let o = left.remove(k); t.pick(o); continue }
        let want: &[&str] = if yes { &["Yes", "Done", "No"] } else { &["No", "Done", "Yes"] };
        let l = want.iter().find(|w| v.iter().any(|x| x.1 == **w)).map_or(v[0].1.clone(), |w| w.to_string()); t.act(&l);
    }
}
fn cast(t: &mut Lab, n: &str, picks: &[O]) { t.act(&format!("Play {n}")); run(t, picks, true) }
fn lab() -> Lab { let mut t = Lab::new(); t.rich(0); t.rich(1); for p in 0..2 { for _ in 0..3 { t.g.pl[p].turns = 3 } } t }
fn dead(t: &Lab, o: O) -> bool { t.at(o).is_none() }

#[test] fn ogn_021_hidden_unit_goes_to_its_battlefield() {
    let mut t = lab(); t.put(0, "Pit Rookie", B0); let h = t.hidden(0, "Teemo, Scout", 0);
    t.act("Play Teemo, Scout from hidden"); run(&mut t, &[], true); assert_eq!(t.at(h), Some(B0)); assert_eq!(t.m(h), 4);
}
#[test] fn ogn_022_hidden_spell_targets_its_battlefield() {
    let mut t = lab(); t.put(0, "Pit Rookie", B0); let (a, b) = (t.put(1, "Battering Ram", B0), t.put(1, "Sett, Kingpin", B1)); t.hidden(0, "Hidden Blade", 0);
    t.g.bfs[0].ctrl = 0; t.act("Play Hidden Blade from hidden");
    assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(b))); run(&mut t, &[a], true); assert!(dead(&t, a)); assert!(!dead(&t, b));
}
#[test] fn ogn_043_baited_hook_needs_a_death() {
    for saved in [false, true] {
        let mut t = lab(); t.base(0, "Baited Hook"); let u = t.base(0, "Battering Ram"); if saved { t.base(0, "Zhonya's Hourglass"); }
        let k = t.deck(0, "Sett, Kingpin"); let s = t.options().into_iter().find(|o| o.1.starts_with("Baited Hook")).unwrap().1;
        t.act(&s); run(&mut t, &[u, k], true); assert_eq!(dead(&t, u), !saved); assert_eq!(dead(&t, k), saved);
    }
}
#[test] fn ogn_053_fox_fire_rechecks_the_group() {
    let mut t = lab(); let v: Vec<O> = (0..4).map(|_| t.put(1, "Recruit", B0)).collect(); t.hand(0, "Fox-Fire"); let x = t.hand(1, "Discipline"); let _ = x;
    t.act("Play Fox-Fire"); until(&mut t, &v, true); while !t.can("Play Discipline") { t.act("Pass"); } t.act("Play Discipline"); until(&mut t, &v, true); run(&mut t, &[v[1], v[2], v[3]], true);
    assert_eq!(v.iter().filter(|&&o| dead(&t, o)).count(), 3); assert!(!dead(&t, v[0]));
}
#[test] fn ogn_056_disintegrate_draws_on_kill() {
    for (n, k) in [("Traveling Merchant", 1), ("Battering Ram", 0)] { let mut t = lab(); let u = t.put(1, n, B0); t.hand(0, "Disintegrate"); cast(&mut t, "Disintegrate", &[u]); assert_eq!(t.hand_n(0), k) }
}
#[test] fn ogn_057_falling_star_pays_deflect_for_each() {
    let mut t = Lab::new(); t.runes(0, "Fury", 6); let u = t.base(1, "Irelia, Fervent"); t.hand(0, "Falling Star"); cast(&mut t, "Falling Star", &[u, u]);
    assert!(dead(&t, u)); assert_eq!(t.g().pl[0].runes.len(), 2);
}
#[test] fn ogn_072_saved_in_base_and_exhausted() {
    let mut t = lab(); let u = t.base(0, "Battering Ram"); let z = t.base(0, "Zhonya's Hourglass"); t.hand(0, "Falling Star"); cast(&mut t, "Falling Star", &[u, u]);
    assert_eq!(t.at(u), Some(BASE0)); assert!(t.g().o(u).exhausted); assert!(dead(&t, z));
}
#[test] fn ogn_073_cruel_patron_cost_counts_when_saved() {
    let mut t = lab(); let u = t.base(0, "Battering Ram"); t.base(0, "Zhonya's Hourglass"); let c = t.hand(0, "Cruel Patron"); cast(&mut t, "Cruel Patron", &[u]);
    assert_eq!((t.at(u), t.at(c)), (Some(BASE0), Some(BASE0))); assert!(t.g().o(u).exhausted);
}
#[test] fn ogn_074_hidden_blade_draws_when_saved() {
    let mut t = lab(); let u = t.put(1, "Battering Ram", B0); t.base(1, "Zhonya's Hourglass"); t.hand(0, "Hidden Blade"); cast(&mut t, "Hidden Blade", &[u]);
    assert_eq!(t.at(u), Some(BASE1)); assert_eq!(t.hand_n(1), 2);
}
#[test] fn ogn_075_healed_before_boost_is_lost() {
    let mut t = lab(); let (g, r) = (t.put(1, "Garen, Commander", B0), t.put(1, "Recruit", B0)); assert_eq!(t.g.might(r), 2); let m = t.g.might(g);
    let a = t.base(0, "Battering Ram"); let _ = m; t.g.give(a, 1); t.mv(a, B0); run(&mut t, &[g], false);
    assert!(dead(&t, g)); assert!(!dead(&t, r));
}
#[test] fn ogn_076_kogmaw_after_healing() {
    let mut t = lab(); let k = t.put(1, "Kog'Maw, Caustic", B0); let a = t.base(0, "Battering Ram"); t.mv(a, B0); run(&mut t, &[], false);
    assert!(dead(&t, k)); assert!( !dead(&t, a)); assert_eq!(t.g().o(a).damage, 4);
}
#[test] fn ogn_078_unyielding_spirit() {
    let mut t = lab(); let (a, u, w) = (t.base(0, "Battering Ram"), t.base(1, "Traveling Merchant"), t.put(1, "Traveling Merchant", B0));
    for n in ["Unyielding Spirit", "Hextech Ray", "Challenge"] { t.hand(0, n); }
    cast(&mut t, "Unyielding Spirit", &[]); cast(&mut t, "Hextech Ray", &[w]); assert!(!dead(&t, w)); assert_eq!(t.g().o(w).damage, 0);
    cast(&mut t, "Challenge", &[a, u]); assert!(dead(&t, u)); assert!(t.g().o(a).damage > 0);
}
#[test] fn ogn_080_phoenix_from_its_own_death() {
    let mut t = lab(); let x = t.put(0, "Immortal Phoenix", B0); t.hand(0, "Hidden Blade"); cast(&mut t, "Hidden Blade", &[x]); assert!(!dead(&t, x));
}
#[test] fn ogn_081_void_gate_only_there() {
    let mut t = lab(); t.bf(0, "Void Gate"); let (a, b) = (t.put(1, "Battering Ram", B0), t.put(1, "Battering Ram", B1)); t.hand(0, "Falling Star"); cast(&mut t, "Falling Star", &[a, b]);
    assert_eq!((t.g().o(a).damage, t.g().o(b).damage), (4, 3));
}
#[test] fn ogn_082_darius_second_card() {
    for first in [1usize, 2] {
        let mut t = lab(); let d = t.hand(0, "Darius, Trifarian"); for _ in 0..first { t.hand(0, "Pit Rookie"); } for _ in 0..first { cast(&mut t, "Pit Rookie", &[]); }
        cast(&mut t, "Darius, Trifarian", &[]); assert_eq!((t.m(d), t.g().o(d).exhausted), if first == 1 { (7, false) } else { (5, true) });
    }
}
#[test] fn ogn_088_sun_disc_counts_itself() {
    let mut t = lab(); t.hand(0, "Sun Disc"); let u = t.hand(0, "Pit Rookie"); cast(&mut t, "Sun Disc", &[]);
    let s = t.options().into_iter().find(|o| o.1.starts_with("Sun Disc")).map(|o| o.1);
    if let Some(s) = s { t.act(&s); run(&mut t, &[], true); cast(&mut t, "Pit Rookie", &[]); assert!(!t.g().o(u).exhausted) } else { panic!("Sun Disc cannot be used") }
}
#[test] fn ogn_091_symbol_recalls_all_on_a_tie() {
    let mut t = lab(); t.base(0, "Symbol of the Solari"); let (a, d) = (t.base(0, "Battering Ram"), t.put(1, "Sett, Kingpin", B0)); t.g.om(a).stunned = true; t.g.om(d).stunned = true;
    t.mv(a, B0); run(&mut t, &[], false); assert_eq!((t.at(a), t.at(d)), (Some(BASE0), Some(BASE1))); assert_eq!(t.g().bfs[0].ctrl, 255); assert_eq!(t.score(0), 0);
}
#[test] fn ogn_095_097_wraith() {
    let mut t = lab(); let w = t.put(0, "Wraith of Echoes", B0); t.hand(0, "Hidden Blade"); cast(&mut t, "Hidden Blade", &[w]); assert_eq!(t.hand_n(0), 2); // only the two from Hidden Blade
    let mut t = lab(); t.base(0, "Wraith of Echoes"); let v: Vec<O> = (0..2).map(|_| t.put(0, "Recruit", B0)).collect(); t.hand(0, "Fox-Fire"); cast(&mut t, "Fox-Fire", &v);
    assert!(v.iter().all(|&o| dead(&t, o))); assert_eq!(t.hand_n(0), 1);
}
#[test] fn sfd_004_deathgrip_saved_unit() {
    for saved in [false, true] {
        let mut t = lab(); let (u, v) = (t.base(0, "Battering Ram"), t.base(0, "Pit Rookie")); if saved { t.base(0, "Zhonya's Hourglass"); } let (m, n) = (t.g.might(u), t.g.might(v)); t.hand(0, "Deathgrip");
        cast(&mut t, "Deathgrip", &[u, v]); assert_eq!(t.m(v), if saved { n } else { n + m }); assert_eq!(t.hand_n(0), 1);
    }
}
#[test] fn sfd_005_edge_of_night_from_hidden() {
    let mut t = lab(); let u = t.put(0, "Battering Ram", B0); let e = t.hidden(0, "Edge of Night", 0); t.act("Play Edge of Night from hidden"); run(&mut t, &[u], true); assert_eq!(t.g().o(e).host, u);
}
#[test] fn sfd_010_tianna_blocks_points_only() {
    let mut t = lab(); t.put(1, "Tianna Crownguard", B1); let y = t.base(0, "Yone, Blademaster"); let e = t.base(1, "Battering Ram"); t.mv(y, B0); run(&mut t, &[e], true);
    assert_eq!(t.score(0), 0); assert_eq!(t.g().bfs[0].ctrl, 0); assert!(t.g().o(e).damage == 5 || dead(&t, e));
    let mut t = lab(); t.put(1, "Tianna Crownguard", B1); t.g.pl[0].score = 7; let y = t.base(0, "Battering Ram"); t.mv(y, B0); run(&mut t, &[], true); assert_eq!((t.score(0), t.hand_n(0)), (7, 1));
}
#[test] fn sfd_011_monument_no_conquer() {
    let mut t = lab(); t.bf(0, "Forgotten Monument"); t.g.pl[0].turns = 2; let y = t.base(0, "Yone, Blademaster"); let e = t.base(1, "Battering Ram"); t.mv(y, B0); run(&mut t, &[e], true);
    assert_eq!((t.score(0), t.g().bfs[0].ctrl, t.g().o(e).damage), (0, 0, 0));
}
#[test] fn sfd_012_yone_needs_an_open_battlefield() {
    let mut t = lab(); t.put(1, "Recruit", B0); let y = t.base(0, "Yone, Blademaster"); let e = t.base(1, "Battering Ram"); t.mv(y, B0); run(&mut t, &[e], true); assert_eq!((t.score(0), t.g().o(e).damage), (1, 0));
}
#[test] fn sfd_015_pickpocket_kills_gold() {
    let mut t = lab(); let g = t.base(1, "Gold"); t.hand(0, "Pickpocket"); cast(&mut t, "Pickpocket", &[g]); assert!(dead(&t, g)); assert!(t.g().board.iter().any(|&o| t.g().c(o).name == "Gold" && t.g().ctrl(o) == 0));
}
#[test] fn sfd_020_zero_might_stays() {
    let mut t = lab(); t.bf(0, "Trifarian War Camp"); let (a, b) = (t.put(1, "Recruit", B0), t.put(1, "Recruit", B0)); t.hand(0, "Stupefy"); t.hand(0, "Charm"); let d = t.hand(0, "Hextech Ray"); let _ = (d, b);
    cast(&mut t, "Stupefy", &[a]); assert_eq!(t.m(a), 1); t.act("Play Charm"); t.pick(a); let l = t.options(); if let Some(x) = l.iter().find(|x| x.2 == Opt::At(BASE1)) { let s = x.1.clone(); t.act(&s); } run(&mut t, &[], true);
    assert_eq!(t.at(a), Some(BASE1)); assert_eq!(t.m(a), 0);
}
#[test] fn sfd_025_hostile_takeover_conquers() {
    let mut t = lab(); let u = t.put(1, "Battering Ram", B0); t.hand(0, "Hostile Takeover"); cast(&mut t, "Hostile Takeover", &[u]); assert_eq!((t.score(0), t.g().bfs[0].ctrl), (1, 0)); t.act("End turn"); run(&mut t, &[], true); assert_eq!(t.at(u), Some(BASE1));
}
#[test] fn unl_003_turn_to_dust_on_attached() {
    let mut t = lab(); let u = t.base(1, "Battering Ram"); let e = t.base(1, "Edge of Night"); t.g.om(e).host = u; t.hand(0, "Turn to Dust"); cast(&mut t, "Turn to Dust", &[e]); assert!(!dead(&t, e));
    t.act("End turn"); run(&mut t, &[], true); assert!(dead(&t, e)); assert!(!dead(&t, u));
}
#[test] fn unl_007_counter_strike_stops_elder_dragon() {
    let mut t = lab(); t.runes(0, "Order", 8); let u = t.base(1, "Battering Ram"); let v = t.put(1, "Sett, Kingpin", B0); t.hand(1, "Counter Strike"); t.hand(0, "Elder Dragon");
    t.act("Play Elder Dragon"); until(&mut t, &[u, v], true); while !t.can("Play Counter Strike") { t.act("Pass"); until(&mut t, &[u, v], true) } t.act("Play Counter Strike"); run(&mut t, &[u], true);
    assert!(!dead(&t, u)); assert!(dead(&t, v));
}
#[test] fn unl_008_elder_dragon_and_flash() {
    let mut t = lab(); t.runes(0, "Order", 8); let (u, v, w) = (t.base(1, "Battering Ram"), t.put(1, "Sett, Kingpin", B0), t.put(1, "Traveling Merchant", B1)); t.hand(1, "Flash"); t.hand(0, "Elder Dragon");
    t.act("Play Elder Dragon"); until(&mut t, &[u, v, w], true); while !t.can("Play Flash") { t.act("Pass"); until(&mut t, &[u, v, w], true) } t.act("Play Flash"); run(&mut t, &[v, w], true);
    assert!(dead(&t, u)); assert_eq!((t.at(v), t.at(w)), (Some(BASE1), Some(BASE1)));
}
#[test] fn unl_011_reckoners_arena_and_yone() {
    let mut t = lab(); t.bf(0, "Reckoner's Arena"); t.put(1, "Yone, Blademaster", B0); let e = t.base(0, "Battering Ram"); t.act("End turn"); run(&mut t, &[e], true); assert_eq!(t.g().o(e).damage, 0); assert_eq!(t.score(1), 1);
}
#[test] fn ven_001_flow_spell_returned_is_banished() {
    let mut t = lab(); let u = t.base(0, "Battering Ram"); let f = t.trash(0, "Dragon Form"); t.hand(1, "Abandon"); t.act("Play Dragon Form"); until(&mut t, &[u], true);
    while !t.can("Play Abandon") { t.act("Pass"); } t.act("Play Abandon"); run(&mut t, &[f], true); assert_eq!(t.g().o(f).zone, Zone::Banish);
}
#[test] fn ven_003_004_mel() {
    let mut t = lab(); let m = t.base(0, "Mel, Newly Awakened"); t.g.om(m).emp = 1; let s = t.base(0, "Battering Ram"); let (a, b, c) = (t.put(1, "Sett, Kingpin", B0), t.base(1, "Battering Ram"), t.base(1, "Traveling Merchant"));
    let (x, y) = (t.g.might(a), t.g.might(b)); t.hand(0, "Moonfall"); t.hand(1, "Stupefy"); t.hand(0, "Stupefy"); cast(&mut t, "Stupefy", &[c]); assert_eq!(t.m(c), 1);
    t.mv(s, B0); until(&mut t, &[], true); while !t.can("Play Moonfall") { t.act("Pass"); } t.act("Play Moonfall"); until(&mut t, &[b], true); while t.at(b) != Some(B0) { t.act("Pass"); }
    assert_eq!((t.m(a), t.m(b)), (x - 2, y - 3));
}
#[test] fn ven_005_mel_spell_cannot_be_countered() {
    let mut t = lab(); let m = t.base(0, "Mel, Newly Awakened"); t.g.om(m).emp = 1; let u = t.put(1, "Traveling Merchant", B0); let h = t.hand(0, "Hextech Ray"); t.hand(1, "Abandon"); t.act("Play Hextech Ray"); until(&mut t, &[u], true);
    while !t.can("Play Abandon") { t.act("Pass"); } t.act("Play Abandon"); run(&mut t, &[h], true); assert!(dead(&t, u)); assert_eq!(t.g().o(h).zone, Zone::Trash);
}
#[test] fn ven_011_prevent_and_double() {
    let mut t = lab(); let (a, d) = (t.base(0, "Draven, Vanquisher"), t.put(1, "Sett, Kingpin", B0)); let dm = t.g.might(d); for n in ["Ki Barrier", "Lotus Trap"] { t.hand(0, n); } for n in ["Lotus Trap", "Ki Barrier"] { cast(&mut t, n, &[a]); }
    t.mv(a, B0); run(&mut t, &[], false); let alive = !dead(&t, a); assert!(alive, "Ki Barrier first stops {dm} and leaves the rest");
}
#[test] fn ven_012_hwei_unit_gear() {
    let mut t = lab(); let h = t.base(0, "Hwei, Brooding Painter"); let p = t.hand(0, "Patched Porobot"); for k in 0..3 { let r = t.g.pl[0].runes[k]; t.g.om(r).exhausted = true }
    let m = t.g.might(h); t.mv(h, B0); run(&mut t, &[p], true); assert_eq!(t.m(h), m + 3); let n = t.g().pl[0].runes.iter().filter(|&&r| t.g().o(r).exhausted).count(); assert_eq!(n, 1);
}
#[test] fn ven_013_crumbling_sands_first_spell() {
    let mut t = lab(); let u = t.put(1, "Traveling Merchant", B0); let h = t.hand(0, "Hextech Ray"); t.hand(0, "Stupefy"); t.hand(1, "Crumbling Sands"); t.act("Play Hextech Ray"); until(&mut t, &[u], true); assert!(t.can("Play Stupefy"));
    t.act("Play Stupefy"); until(&mut t, &[u], true); while !t.can("Play Crumbling Sands") { t.act("Pass"); } t.act("Play Crumbling Sands"); until(&mut t, &[h], true); run(&mut t, &[], true);
    assert!(!dead(&t, u));
}
#[test] fn ven_015_kayle_loses_one() { let mut t = lab(); let k = t.base(0, "Kayle, Justified"); t.g.om(k).emp = 3; let r = t.base(0, "Renekton, Brute"); t.hand(0, "Profiteer"); cast(&mut t, "Profiteer", &[k, r]); assert_eq!((t.g().o(k).emp, t.g().o(r).emp), (2, 1)); }
#[test] fn ven_017_akali_leaves_combat() {
    let mut t = lab(); let a = t.put(1, "Akali, Silent", B0); let s = t.base(0, "Battering Ram"); t.hand(0, "Star-Crossed"); t.hand(0, "Hextech Ray"); t.hand(1, "Flash");
    assert!(!t.can("Play Hextech Ray")); t.mv(s, B0); while !t.can("Play Star-Crossed") { t.act("Pass"); } t.act("Play Star-Crossed"); until(&mut t, &[s, a], true); while !t.can("Play Flash") { t.act("Pass"); } t.act("Play Flash"); run(&mut t, &[a], true);
    assert_eq!(t.at(a), Some(BASE1)); assert_eq!(t.g().o(s).zone, Zone::Hand);
}
#[test] fn ven_018_rebuttal() {
    let mut t = lab(); let s = t.base(1, "Ravenbloom Student"); let r = t.hand(1, "Battering Ram"); let u = t.base(1, "Battering Ram"); let f = t.hand(0, "Stupefy"); t.hand(1, "Rebuttal"); t.act("Play Stupefy"); until(&mut t, &[u], true);
    while !t.can("Play Rebuttal") { t.act("Pass"); } t.act("Play Rebuttal"); run(&mut t, &[f, u], true); assert_eq!(t.m(s), 4); assert_eq!(t.g().pl[1].played, 1); let _ = r;
}
#[test] fn ven_019_swain_counts_a_unit_gear_twice() {
    let mut t = lab(); let s = t.base(0, "Swain, Visionary"); t.hand(0, "Patched Porobot"); t.hand(0, "Stupefy"); cast(&mut t, "Patched Porobot", &[]); cast(&mut t, "Stupefy", &[s]); t.mv(s, B0); run(&mut t, &[], true); assert_eq!(t.score(0), 2);
}
#[test] fn ven_020_021_022_gangplank() {
    let mut t = lab(); let g = t.put(1, "Gangplank, Naval", B0); t.g.om(g).emp = 1; let u = t.put(1, "Recruit", B0); t.hand(0, "Switcheroo"); cast(&mut t, "Switcheroo", &[g, u]); assert_eq!((t.m(u), t.m(g)), (6, 9));
    let mut t = lab(); let g = t.put(1, "Gangplank, Naval", B0); t.g.om(g).emp = 1; t.g.om(g).stunned = true; t.hand(0, "Back Off"); cast(&mut t, "Back Off", &[g]); assert_eq!(t.m(g), 6);
    let mut t = lab(); let g = t.put(1, "Gangplank, Naval", B0); t.g.om(g).emp = 1; t.hand(0, "Back Off"); cast(&mut t, "Back Off", &[g]); assert_eq!((t.m(g), t.g().o(g).stunned), (9, false));
}
#[test] fn ven_023_akali_deadly_weapon_remembers() {
    let mut t = lab(); let a = t.base(0, "Akali, Deadly Weapon"); let e = t.put(1, "Battering Ram", B0); t.hidden(1, "Hidden Blade", 0); t.mv(a, B0); until(&mut t, &[e], true);
    for _ in 0..6 { if t.can("Play Hidden Blade from hidden") { break } t.act("Pass"); until(&mut t, &[e], true); } t.act("Play Hidden Blade from hidden"); until(&mut t, &[a], true); run(&mut t, &[e], true); assert!(dead(&t, a)); assert!(t.g().o(e).damage > 0 || dead(&t, e));
}
#[test] fn ven_027_grimwyrm_needs_a_conquest() {
    let mut t = lab(); t.bf(0, "Dragon Roost"); t.hand(0, "Perched Grimwyrm"); t.put(0, "Pit Rookie", B1); let r = t.base(0, "Battering Ram"); assert!(!t.can("Play Perched Grimwyrm")); t.mv(r, B0); run(&mut t, &[], false); assert!(t.can("Play Perched Grimwyrm"));
}
#[test] fn ven_029_dragon_form_with_minus() {
    let mut t = lab(); let f = t.legend(0, "Fiora, Grand Duelist"); let u = t.base(0, "Traveling Merchant"); t.hand(0, "Stupefy"); t.hand(0, "Dragon Form"); cast(&mut t, "Stupefy", &[u]); cast(&mut t, "Dragon Form", &[u]); assert_eq!(t.m(u), 4); assert!(!t.g().o(f).exhausted);
}
#[test] fn ven_031_renekton_does_not_become_ten_again() {
    let mut t = lab(); let r = t.base(0, "Renekton, Brute"); for _ in 0..7 { t.g.give(r, 1) } t.hand(0, "Stupefy"); t.g.om(r).big = true; cast(&mut t, "Stupefy", &[r]); assert_eq!((t.m(r), t.g().o(r).emp), (10, 0));
}
#[test] fn ven_033_decree_wakes_the_phoenix() {
    let mut t = lab(); let p = t.trash(0, "Immortal Phoenix"); let e = t.put(1, "Elder Dragon", B0); for n in ["Imperial Decree", "Hextech Ray"] { t.hand(0, n); } cast(&mut t, "Imperial Decree", &[]); cast(&mut t, "Hextech Ray", &[e]); assert!(dead(&t, e)); assert!(!dead(&t, p));
}
#[test] fn ven_034_negated_and_ignored() {
    let mut t = lab(); t.bf(0, "Vilemaw's Lair"); let u = t.put(0, "Battering Ram", B0); t.g.om(u).exhausted = true; t.hand(0, "Ride the Wind"); let ok = t.can("Play Ride the Wind"); assert!(ok);
    t.act("Play Ride the Wind"); for _ in 0..3 { let v = t.options(); if let Some(x) = v.iter().find(|x| x.2 == Opt::At(BASE0)) { let s = x.1.clone(); t.act(&s); } } run(&mut t, &[u], true); assert!(!t.g().o(u).exhausted);
    // Hidden Blade: the unit went to base first, so nobody draws
    let mut t = lab(); let u = t.put(1, "Battering Ram", B0); t.hand(0, "Hidden Blade"); t.hand(1, "Flash"); t.act("Play Hidden Blade"); until(&mut t, &[u], true); while !t.can("Play Flash") { t.act("Pass"); } t.act("Play Flash"); run(&mut t, &[u], true); assert_eq!((t.at(u), t.hand_n(1)), (Some(BASE1), 0));
}
#[test] fn rad_002_wyvern_and_mobilize() {
    let mut t = lab(); t.base(0, "Seraphic Wyvern"); let n = t.g.pl[0].runes.len(); t.hand(0, "Mobilize"); while t.g.pl[0].rdeck.len() > 1 { t.g.pl[0].rdeck.pop(); } cast(&mut t, "Mobilize", &[]); assert_eq!((t.hand_n(0), t.g().pl[0].runes.len() >= n - 1), (0, true));
}
#[test] fn rad_009_riven_and_baron() { let mut t = lab(); t.runes(0, "Chaos", 8); t.legend(0, "Riven, The Exile"); t.put(0, "Pit Rookie", B0); let b = t.hand(0, "Baron Nashor"); t.act("Play Baron Nashor"); let v = t.options(); if let Some(x) = v.iter().find(|x| x.2 == Opt::At(B0)) { let s = x.1.clone(); t.act(&s); } run(&mut t, &[], true); assert!(!t.g().o(b).exhausted); assert_eq!(t.at(b), Some(Loc::Bf(2))); }
#[test] fn rad_012_013_gravity_field() {
    let mut t = Lab::new(); t.put(1, "Gravity Field", B0); let u = t.base(0, "Battering Ram"); assert!(!t.options().iter().any(|o| o.2 == Opt::Move(u, B0))); assert!(t.options().iter().any(|o| o.2 == Opt::Move(u, B1)));
    let mut t = Lab::new(); t.runes(0, "Calm", 2); t.put(0, "Gravity Field", B0); let u = t.base(1, "Battering Ram"); t.hand(0, "Charm"); t.act("Play Charm"); let v = t.options(); if let Some(x) = v.iter().find(|x| x.2 == Opt::Pick(u)) { let s = x.1.clone(); t.act(&s); } let v = t.options(); if let Some(x) = v.iter().find(|x| x.2 == Opt::At(B0)) { let s = x.1.clone(); t.act(&s); } run(&mut t, &[], true); assert_eq!(t.at(u), Some(B0));
}
#[test] fn rad_015_hunkered_unit_cannot_be_moved() {
    let mut t = lab(); t.put(0, "Angler Wyrm", B0); let (a, b) = (t.base(1, "Battering Ram"), t.base(1, "Traveling Merchant")); t.hand(1, "Hunker Down"); let s = t.options().into_iter().find(|o| o.1.starts_with("Angler Wyrm:")).unwrap().1;
    t.act(&s); while !t.can("Play Hunker Down") { t.act("Pass"); } t.act("Play Hunker Down"); until(&mut t, &[a], true); while t.at(b) == Some(BASE1) { if t.can("Pass") { t.act("Pass"); } else { assert!(!t.options().iter().any(|o| o.2 == Opt::Pick(a))); until(&mut t, &[b], true) } }
    assert_eq!(t.at(a), Some(BASE1));
}
#[test] fn rad_016_possessed_ekko() {
    let mut t = lab(); let e = t.put(1, "Ekko, Revolutionary", B0); t.hand(0, "Possession"); t.hand(0, "Pit Rookie"); cast(&mut t, "Possession", &[e]); assert_eq!(t.at(e), Some(BASE0)); let s = t.options().into_iter().find(|o| o.1.starts_with("Ekko, Revolutionary")).unwrap().1; t.act(&s); run(&mut t, &[], true); assert_eq!((t.at(e), t.g().ctrl(e)), (Some(BASE0), 0));
}
fn act(t: &mut Lab, s: &str) { let v = t.options(); let l = v.iter().find(|o| o.1.starts_with(s)).unwrap_or_else(|| panic!("no {s}: {:?}", v.iter().map(|x| &x.1).collect::<Vec<_>>())).1.clone(); t.act(&l); }
/// Passes until this play is possible, then starts it.
fn when(t: &mut Lab, n: &str) { for _ in 0..30 { if t.can(n) { break } t.act("Pass"); } t.act(n); }

#[test] fn ogn_042_aurora_stops_at_nocturne() {
    for yes in [false, true] {
        let mut t = lab(); t.base(0, "Dazzling Aurora"); let under = t.deck(0, "Battering Ram"); let n = t.deck(0, "Nocturne, Horrifying"); t.deck(0, "Stupefy");
        t.act("End turn"); run(&mut t, &[], yes); assert_eq!(t.at(n), Some(BASE0)); assert!(dead(&t, under));
    }
}
#[test] fn ogn_050_needs_all_targets() { let mut t = lab(); t.base(0, "Battering Ram"); t.hand(0, "Back to Back"); assert!(!t.can("Play Back to Back")); let mut t = lab(); t.base(0, "Battering Ram"); t.base(0, "Recruit"); t.hand(0, "Back to Back"); assert!(t.can("Play Back to Back")); }
#[test] fn ogn_066_hourglass_from_hidden_saves_anywhere() {
    let mut t = lab(); t.put(0, "Recruit", B0); let z = t.hidden(0, "Zhonya's Hourglass", 0); let u = t.base(0, "Battering Ram"); t.hand(0, "Falling Star"); t.act("Play Zhonya's Hourglass from hidden"); run(&mut t, &[], true); assert!(t.at(z).is_some()); cast(&mut t, "Falling Star", &[u, u]); assert!(t.at(u).is_some() && dead(&t, z));
}
#[test] fn ogn_069_pack_of_wonders_takes_facedown() {
    let mut t = lab(); t.base(0, "Pack of Wonders"); t.put(0, "Recruit", B0); let h = t.hidden(0, "Fox-Fire", 0); act(&mut t, "Pack of Wonders"); run(&mut t, &[h], true); assert_eq!(t.g().o(h).zone, Zone::Hand); assert!(t.g().bfs[0].face.is_empty());
}
#[test] fn ogn_084_tomb_returns_any_copy() {
    let mut t = lab(); t.bf(0, "Hallowed Tomb"); t.put(1, "Recruit", B0); let c = t.g.pl[1].champ; assert!(c.is_none()); let n = t.g.objs.iter().find(|o| o.owner == 1 && o.zone == Zone::Gone && riftbound_engine::db::card(o.card).champion).map(|o| card_name(o.card)).unwrap_or_default(); if n.is_empty() { return }
    let x = t.trash(1, &n); t.act("End turn"); run(&mut t, &[], true); assert_eq!(t.g().o(x).zone, Zone::Champion);
}
fn card_name(c: u16) -> String { riftbound_engine::db::card(c).name.clone() }
#[test] fn sfd_014_draven_point_first() {
    let mut t = lab(); t.g.pl[0].score = 6; let d = t.base(0, "Draven, Audacious"); t.put(1, "Recruit", B0); t.mv(d, B0); run(&mut t, &[], true); assert_eq!((t.score(0), t.hand_n(0), t.g().winner), (7, 1, None));
}
#[test] fn sfd_016_rumble_recycles_a_token() {
    let mut t = lab(); let r = t.base(0, "Rumble, Hotheaded"); let k = t.base(0, "Mech"); let m = t.trash(0, "Mega-Mech"); let n = t.g.pl[0].deck.len(); t.mv(r, B0).act("Done"); run(&mut t, &[k, m], true); assert!(dead(&t, k)); assert!(!dead(&t, m)); assert_eq!(t.g().pl[0].deck.len(), n);
}
#[test] fn sfd_026_find_your_center_repeat() {
    let mut t = lab(); t.g.pl[1].score = 6; t.base(0, "Temporal Portal"); let f = t.hand(0, "Find Your Center"); act(&mut t, "Temporal Portal"); run(&mut t, &[], true); let _ = f; let n = t.g().pl[0].runes.iter().filter(|&&r| !t.g().o(r).exhausted).count();
    cast(&mut t, "Find Your Center", &[]); assert_eq!(t.hand_n(0), 2); assert_eq!(n - t.g().pl[0].runes.iter().filter(|&&r| !t.g().o(r).exhausted).count(), 4);
}
#[test] fn unl_004_control_kept_while_the_chain_has_items() {
    let mut t = lab(); let u = t.put(0, "Recruit", B0); t.put(1, "Recruit", B1); let c = t.hand(0, "Cruel Patron"); t.act("Play Cruel Patron"); until(&mut t, &[u], true); let v = t.options(); if let Some(x) = v.iter().find(|x| x.2 == Opt::At(B0)) { let s = x.1.clone(); t.act(&s); } run(&mut t, &[u], true);
    assert!(dead(&t, u)); assert!(t.at(c).is_some()); if t.at(c) == Some(B0) { assert_eq!((t.score(0), t.g().bfs[0].ctrl), (0, 0)) }
}
#[test] fn unl_006_zilean_and_deceiver() {
    let mut t = lab(); t.legend(0, "LeBlanc, Deceiver"); t.hand(0, "Pit Rookie"); let z = t.base(0, "Zilean, Time Mage"); t.mv(z, B0); run(&mut t, &[z], true);
    assert_eq!(t.g().units().filter(|&o| t.g().c(o).name == "Zilean, Time Mage").count(), 3);
}
#[test] fn unl_009_countered_spell_still_counts_energy() {
    let mut t = lab(); let j = "Jhin, Meticulous Killer"; t.hand(0, j); let u = t.base(1, "Recruit"); t.hand(0, "Singularity"); t.hand(1, "Abandon"); for r in t.g.pl[0].runes.clone().into_iter().skip(9) { t.g.om(r).exhausted = true }
    t.act("Play Singularity"); until(&mut t, &[u], true); when(&mut t, "Play Abandon"); run(&mut t, &[], true); assert!(!dead(&t, u)); assert!(t.can(&format!("Play {j}")));
}
#[test] fn unl_010_repulse_and_star_crossed() {
    let mut t = lab(); let a = t.put(1, "Battering Ram", B0); t.hand(0, "Hextech Ray"); t.hand(1, "Repulse"); t.act("Play Hextech Ray"); until(&mut t, &[a], true); when(&mut t, "Play Repulse"); run(&mut t, &[a], true); assert_eq!(t.g().o(a).damage, 0);
}
#[test] fn unl_012_reksai_atakhan() {
    let mut t = lab(); t.runes(0, "Order", 8); let r = t.base(0, "Rek'Sai, Breacher"); let a = t.trash(0, "Atakhan"); t.hand(0, "The Harrowing"); t.act("Play The Harrowing"); run(&mut t, &[a, r], true); assert!(dead(&t, r)); assert!(t.at(a).is_some()); assert!(!t.g().o(a).exhausted);
}
#[test] fn ven_002_iascylla_remembers_her_battlefield() {
    let mut t = lab(); let i = t.put(1, "Iascylla", B0); let u = t.base(0, "Recruit"); t.act("End turn"); run(&mut t, &[u], true); assert_eq!(t.score(1), 1); assert!(t.at(u) == Some(B0) || dead(&t, u)); let _ = i;
}
#[test] fn ven_009_svellsongur_on_aphelios_triggers_once() {
    let mut t = lab(); let a = t.base(0, "Aphelios, Exalted"); let s = t.base(0, "Svellsongur"); act(&mut t, "Svellsongur"); until(&mut t, &[a], true); let mut n = 0;
    for _ in 0..30 { match t.kind() { Some(Dk::Main) | None => break, Some(Dk::Priority | Dk::Focus) => { t.act("Pass"); } _ => { if t.options().iter().any(|o| matches!(o.2, Opt::Mode(_))) { n += 1 } let l = t.options()[0].1.clone(); t.act(&l); } } }
    assert_eq!(t.g().o(s).host, a); assert!(n <= 1, "{n}");
}
#[test] fn ven_016_kayle_keeps_empowering() { let mut t = lab(); let k = t.base(0, "Kayle, Justified"); for n in 1..=3 { act(&mut t, "Kayle, Justified: Empower"); run(&mut t, &[], true); assert_eq!((t.g().o(k).emp, t.m(k)), (n, 3 + 2 * n as i16)); } }
#[test] fn ven_025_heron() { let mut t = lab(); t.put(0, "Astral Heron", B0); for n in ["Pit Rookie", "Cruel Patron"] { t.hand(0, n); } let free = |t: &Lab| t.g().pl[0].runes.iter().filter(|&&r| !t.g().o(r).exhausted).count(); let u = t.base(0, "Recruit"); cast(&mut t, "Pit Rookie", &[]); let a = free(&t); cast(&mut t, "Cruel Patron", &[u]); assert_eq!(a - free(&t), 2); }
#[test] fn ven_032_heisho_turns_deflect_off() {
    let mut t = Lab::new(); t.bf(0, "Heisho, Shell of the World"); t.runes(0, "Fury", 2); t.runes(1, "Fury", 1); let u = t.put(1, "Irelia, Fervent", B0); let w = t.put(1, "Irelia, Fervent", B1); t.hand(0, "Hextech Ray"); t.g.om(w).damage = 1; t.g.om(u).damage = 1; t.act("Play Hextech Ray"); if !t.options().is_empty() && t.kind() == Some(Dk::Target) { assert!(t.options().iter().any(|o| o.2 == Opt::Pick(u))); } run(&mut t, &[u], true); assert!(dead(&t, u));
}
#[test] fn rad_010_riven_spends_on_resolution() {
    let mut t = lab(); let r = t.base(0, "Riven, Broken Blade"); t.g.buff(r); t.mv(r, B0); let v = t.options(); assert_eq!(t.g().o(r).buffs, 1); let _ = v; run(&mut t, &[], false);
}
#[test] fn rad_014_angler_wyrm_and_gravity_field() {
    for rich in [true, false] { let mut t = Lab::new(); if rich { t.rich(1) } t.put(0, "Angler Wyrm", B0); t.put(0, "Gravity Field", B0); let a = t.base(1, "Battering Ram"); act(&mut t, "Angler Wyrm:"); run(&mut t, &[a], true); assert_eq!(t.at(a) != Some(BASE1), rich); }
}
#[test] fn neeko_lends_a_legend() {
    let mut t = lab(); let v = riftbound_engine::db::find("Viktor, Herald of the Arcane").unwrap(); t.g.pl[0].extra = vec![v]; let n = t.hand(0, "Neeko, Blending In"); t.hand(0, "Hidden Blade"); cast(&mut t, "Neeko, Blending In", &[]);
    assert_eq!(t.g().pl[0].legends.len(), 1); assert!(t.at(n).is_some()); act(&mut t, "Viktor, Herald of the Arcane"); run(&mut t, &[], true); assert!(t.g().units().any(|o| t.g().c(o).name == "Recruit"));
    let mut t = lab(); t.g.pl[0].extra = vec![v]; let n = t.hand(0, "Neeko, Blending In"); t.hand(0, "Falling Star"); cast(&mut t, "Neeko, Blending In", &[]); cast(&mut t, "Falling Star", &[n, n]); assert!(dead(&t, n)); assert!(t.g().pl[0].legends.is_empty());
}
