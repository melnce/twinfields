#![allow(dead_code)]
use riftbound_engine::{g::*, lab::*};

/// Plays on until the turn player is free to act: passes, takes the listed picks when offered, and says `yes` or declines the rest.
pub fn run(t: &mut Lab, picks: &[O], yes: bool) {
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
pub fn until(t: &mut Lab, picks: &[O], yes: bool) {
    let mut left = picks.to_vec();
    while !matches!(t.kind(), Some(Dk::Main | Dk::Priority | Dk::Focus) | None) {
        let v = t.options();
        if let Some(k) = left.iter().position(|&o| v.iter().any(|x| x.2 == Opt::Pick(o))) { let o = left.remove(k); t.pick(o); continue }
        let want: &[&str] = if yes { &["Yes", "Done", "No"] } else { &["No", "Done", "Yes"] };
        let l = want.iter().find(|w| v.iter().any(|x| x.1 == **w)).map_or(v[0].1.clone(), |w| w.to_string()); t.act(&l);
    }
}
pub fn cast(t: &mut Lab, n: &str, picks: &[O]) { t.act(&format!("Play {n}")); run(t, picks, true) }
pub fn lab() -> Lab { let mut t = Lab::new(); t.rich(0); t.rich(1); for p in 0..2 { for _ in 0..3 { t.g.pl[p].turns = 3 } } t }
pub fn dead(t: &Lab, o: O) -> bool { t.at(o).is_none() }

pub fn act(t: &mut Lab, s: &str) { let v = t.options(); let l = v.iter().find(|o| o.1.starts_with(s)).unwrap_or_else(|| panic!("no {s}: {:?}", v.iter().map(|x| &x.1).collect::<Vec<_>>())).1.clone(); t.act(&l); }
/// Passes until this play is possible, then starts it.
pub fn when(t: &mut Lab, n: &str) { for _ in 0..30 { if t.can(n) { break } t.act("Pass"); } t.act(n); }

/// Plays a card to a place, with the listed picks.
pub fn play_at(t: &mut Lab, n: &str, l: Loc, picks: &[O]) {
    t.act(&format!("Play {n}"));
    for _ in 0..6 { let v = t.options(); if let Some(x) = v.iter().find(|x| x.2 == Opt::At(l)) { let s = x.2; t.opt(s); break } if matches!(t.kind(), Some(Dk::Main | Dk::Priority | Dk::Focus) | None) { break } let w = v.iter().find(|x| matches!(x.2, Opt::Pick(o) if picks.contains(&o))).or_else(|| v.iter().find(|x| x.2 == Opt::Yes)).unwrap_or(&v[0]).2; t.opt(w); }
    run(t, picks, true);
}
/// Ready runes of a player.
pub fn free(t: &Lab, p: P) -> usize { t.g().pl[p].runes.iter().filter(|&&r| !t.g().o(r).exhausted).count() }
/// How many permanents with this name a player controls.
pub fn count(t: &Lab, p: P, n: &str) -> usize { t.g().board.iter().filter(|&&o| t.g().ctrl(o) == p && t.g().c(o).name == n).count() }
pub fn find_on(t: &Lab, n: &str) -> O { *t.g().board.iter().find(|&&o| t.g().c(o).name == n).unwrap_or_else(|| panic!("no {n} on the board")) }
/// Ends player 0's turn and plays on to player 1's main phase.
pub fn pass_turn(t: &mut Lab, picks: &[O], yes: bool) { t.act("End turn"); run(t, picks, yes) }
pub fn zone(t: &Lab, o: O) -> Zone { t.g().o(o).zone }
/// Battlefield 0 with this card, and a unit that conquers it.
pub fn conquer(bf: &str, unit: &str, set: impl Fn(&mut Lab, O), picks: &[O]) -> Lab { let mut t = lab(); t.bf(0, bf); let u = t.base(0, unit); set(&mut t, u); t.mv(u, B0); run(&mut t, picks, true); assert!(t.score(0) >= 1 && t.g().bfs[0].ctrl == 0); t }
