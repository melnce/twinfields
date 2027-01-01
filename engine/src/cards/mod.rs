//! Card scripts, by name. Small helpers for effects that many cards share.
use crate::{db::*, dsl::*, g::*};
use std::collections::HashMap;
pub type Map = HashMap<&'static str, Script>;
mod keywords;
mod a;
mod ogn1;
mod ogn2;
mod sfd;
mod unl;
mod ven;
mod rad;

pub fn all() -> Map { let mut m = Map::new(); keywords::add(&mut m); a::add(&mut m); ogn1::add(&mut m); ogn2::add(&mut m); sfd::add(&mut m); unl::add(&mut m); ven::add(&mut m); rad::add(&mut m); m }
/// Registers a script; a second one for the same name is a mistake.
pub fn put(m: &mut Map, n: &'static str, s: Script) { if m.insert(n, s).is_some() { panic!("two scripts for {n}") } }
/// Cards that share a script.
#[macro_export]
macro_rules! cards { ($m:expr; $($n:expr => $s:expr),* $(,)?) => { $( $crate::cards::put($m, $n, $s); )* } }

// ---- common effects ----
pub fn draws(n: usize) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| { g.draw(i.p, n); Ok(()) } }
/// Deal n to every chosen unit.
pub fn hits(n: i16) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| { for o in i.us() { g.deal(i, o, n); } Ok(()) } }
/// +n Might this turn to every chosen unit.
pub fn gives(n: i16) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| { for o in i.us() { g.give_by(o, n, i.p as u8, Dur::Turn) } Ok(()) } }
/// Kill what was chosen.
pub fn kills() -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { |g, i| { g.kill_r(&i.us(), i.p as u8)?; Ok(()) } }
pub fn bird(g: &mut G, i: &Item) -> R { g.token(i.p, db().tok.bird, Loc::Base(i.p as u8), false)?; Ok(()) }
/// The opponent reveals their hand, you choose a card that fits, they recycle it.
pub fn strip(g: &mut G, i: &Item, f: impl Fn(&G, O) -> bool) -> R {
    let h = g.pl[i.opp()].hand.clone(); g.show_cards(i.opp(), &h);
    let v: Vec<O> = h.into_iter().filter(|&o| f(g, o)).collect();
    if let Some(o) = g.pick1(i.p, "Choose a card to recycle", i.src, &v)? { g.recycle(&[o]) } Ok(())
}
/// "When a player plays a unit here": the ability belongs to that player.
pub fn played_here(f: impl Fn(&G, O) -> bool + Send + Sync + 'static) -> (u64, Trig) {
    ev(E_PLAY, move |g, c, e| match *e { Ev::Play { o, p, .. } if g.on_board(o) && g.loc(o) == g.loc(c.me) && o != c.me && f(g, o) => Info::at(g, o).map(|n| Info { p: p as u8, ..n }), _ => None })
}

// ---- more shared effects; `i.us()` is everything chosen for the first slot ----
macro_rules! each { ($name:ident($($a:ident: $t:ty),*), $g:ident, $i:ident, $o:ident => $b:expr) => {
    pub fn $name($($a: $t),*) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |$g, $i| { for $o in $i.us() { $b; } Ok(()) } }
} }
each!(stuns(), g, i, o => g.stun(i, o));
each!(buffs(), g, i, o => g.buff(o));
each!(weakens(n: i16, min: i16), g, i, o => g.weaken(i, o, n, min));
each!(regrow(), g, i, o => g.to_hand(o));
each!(bounces(), g, i, o => g.to_hand(o));
each!(to_bases(), g, i, o => g.to_base(o, i.p));
each!(readies(), g, i, o => g.ready(o));
each!(counters(), g, i, o => g.counter(o));
each!(gives_kw(k: Kw, n: i8), g, i, o => g.give_kw(o, k, n));
each!(hits_there(n: i16), g, i, b => { let l = g.loc(b); for o in g.my_at(i.opp(), l).collect::<Vec<_>>() { g.deal(i, o, n); } });
each!(hits_all_there(n: i16), g, i, b => { let l = g.loc(b); for o in g.units_at(l).collect::<Vec<_>>() { g.deal(i, o, n); } });
/// Move what was chosen to the chosen destination.
pub fn moves() -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { |g, i| { if let Some(l) = g.dest(i) { for o in i.us() { g.go(o, l, i.p)?; } } Ok(()) } }
pub fn from_trash(a: Alt) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| { if g.o(i.src).zone == Zone::Trash { g.play(i.p, i.src, a, None); } Ok(()) } }
pub fn bounce_me() -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { |g, i| { if let Some(o) = g.me(i) { g.to_hand(o) } Ok(()) } }
pub fn ready_me() -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { |g, i| { if let Some(o) = g.me(i) { g.ready(o) } Ok(()) } }
pub fn buff_me() -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { |g, i| { if let Some(o) = g.me(i) { g.buff(o); } Ok(()) } }
/// "give me +n Might this turn"
pub fn grow_me(n: i16) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| { if let Some(o) = g.me(i) { g.give(o, n) } Ok(()) } }
/// Channel n runes exhausted.
pub fn channels(n: usize) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| { g.channel(i.p, n, true); Ok(()) } }
pub fn golds(n: usize) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| g.gold(i.p, n) }
pub fn tokens_base(c: impl Fn(&Tokens) -> CardId + Send + Sync + 'static, n: usize) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| { for _ in 0..n { g.token(i.p, c(&db().tok), Loc::Base(i.p as u8), false)?; } Ok(()) } }
/// Tokens where the source is (or was).
pub fn tokens_here(c: impl Fn(&Tokens) -> CardId + Send + Sync + 'static, n: usize) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| { let l = g.here(i); for _ in 0..n { g.token(i.p, c(&db().tok), l, false)?; } Ok(()) } }
/// "Other friendly units here have +n Might."
pub fn others_here(n: i16) -> impl Fn(&G, O, O, &mut Ch) + Send + Sync + 'static { move |g, m, o, c| if o != m && g.friends(m, o) && g.loc(o) == g.loc(m) { c.might += n } }
/// The first optional cost was paid for this permanent.
pub fn paid0(g: &G, o: O) -> bool { g.how(o).map_or(false, |i| i.paid(0)) }
/// Unoccupied and uncontrolled.
pub fn open_bf(g: &G, _o: O, b: u8) -> bool { g.bfs[b as usize].ctrl > 1 && g.units_at(Loc::Bf(b)).next().is_none() }
pub fn points(n: i16, why: &'static str) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| { g.gain(i.p, n, why); Ok(()) } }
/// Discard, then draw.
pub fn loot(d: usize, n: usize) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| { g.discard(i.p, d)?; g.draw(i.p, n); Ok(()) } }
/// Play the chosen card for free.
pub fn play_it() -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { |g, i| { if let Some(o) = i.a() { g.play(i.p, o, Alt::Free, None); } Ok(()) } }
/// "deal damage equal to my Might" to what was chosen.
pub fn hit_might(g: &mut G, i: &Item) -> R { let n = g.might(i.src); for o in i.us() { g.deal(i, o, n); } Ok(()) }
/// Ready the unit the trigger was about.
pub fn ready_info(g: &mut G, i: &Item) -> R { if let Some(o) = g.alive(&i.info) { g.ready(o) } Ok(()) }
pub fn ready_all(g: &mut G, i: &Item) -> R { for o in g.my_units(i.p).collect::<Vec<_>>() { g.ready(o) } Ok(()) }
pub fn mighty(g: &G, p: P) -> i16 { g.my_units(p).filter(|&o| g.might(o) >= 5).count() as i16 }
/// Excess damage the controller of a conquering unit assigned in this combat as the attacker.
pub fn excess(g: &G, o: O) -> i16 { if g.show.map_or(false, |x| x.combat && x.att == g.ctrl(o)) { g.excess[g.ctrl(o)] } else { 0 } }
/// "Banish it, then its owner plays it, ignoring its cost." Tokens just vanish.
pub fn blink(g: &mut G, o: O, l: Option<Loc>) { let (w, t) = (g.o(o).owner as P, g.o(o).token); g.banish(o); if !t { g.play(w, o, Alt::Free, l); } }
pub const ALL_KW: [Kw; NKW] = [Kw::Accelerate, Kw::Action, Kw::Ambush, Kw::Assault, Kw::Backline, Kw::Deflect, Kw::Deploy, Kw::Disarm, Kw::Ganking, Kw::Hidden, Kw::Hunt, Kw::QuickDraw, Kw::Reaction, Kw::Shield, Kw::Tank, Kw::Temporary, Kw::Unique, Kw::Vision, Kw::Weaponmaster];
pub fn xps(n: i16) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| { g.xp(i.p, n); Ok(()) } }
/// "When you play a card from face down"
pub fn from_facedown() -> (u64, Trig) { ev(E_PLAY, |_, c, e| match *e { Ev::Play { p, from: Zone::Facedown, .. } if p == c.p => Some(Info::default()), _ => None }) }
/// "[Empowered][>] I have ..."
pub fn emp(f: impl Fn(&mut Ch) + Send + Sync + 'static) -> Script { s().me(move |g, m, c| if g.o(m).emp > 0 { f(c) }) }
pub fn kwn(c: &mut Ch, k: Kw, n: i8) { c.kw[k as usize] += n }
/// Any battlefield, chosen now.
pub fn any_bf(g: &mut G, i: &Item, why: &'static str) -> R<Loc> { let v = g.all_bfs(); g.pick_loc(i.p, why, i.src, v) }
pub fn bombs(g: &mut G, i: &Item, n: usize) -> R { let l = any_bf(g, i, "Choose where the Bomb goes")?; for _ in 0..n { g.token(i.p, db().tok.bomb, l, true)?; } Ok(()) }
pub fn bomb(g: &mut G, i: &Item) -> R { bombs(g, i, 1) }
/// "until your next Ending Phase, you may play that card"
pub fn exile_top(g: &mut G, i: &Item) -> R { if let Some(&o) = g.top(i.p, 1).first() { g.banish(o); let ep = g.o(o).ep; g.pmods.push((i.p as u8, Pm::PlayBanished(o, ep), Dur::NextEnd(i.p as u8))) } Ok(()) }
/// Gear with [Deploy].
pub fn deploys(g: &G, o: O) -> bool { g.is_gear(o) && g.kw(o, Kw::Deploy) > 0 }
/// "When a combat that I was in ends"
pub fn my_combat_ends() -> (u64, Trig) { ev(E_CEND, |g, c, _| if g.o(c.me).mem & FOUGHT != 0 { Info::at(g, c.me) } else { None }) }
