//! Builds positions by hand, for tests and for practising single situations.
use crate::{bot, db::*, g::*, game::*};

pub struct Lab { pub g: G, pub gm: Option<Game> }
impl Lab {
    /// Turn 5, player 0's main phase, empty board, plain battlefields, no hands, no legends, no runes.
    pub fn new() -> Lab {
        let d = db().decks.iter().find(|d| d.id == "sett-vegas-2").unwrap();
        let mut g = setup([d, d], 1, Some(0)).unwrap();
        for p in 0..2 {
            for o in g.pl[p].hand.clone() { g.to_zone(o, Zone::Deck, true) }
            if let Some(c) = g.pl[p].champ { g.to_zone(c, Zone::Gone, true) }
            for l in std::mem::take(&mut g.pl[p].legends) { g.om(l).zone = Zone::Gone }
            g.pl[p].turns = 3;
        }
        g.notes.clear(); g.phase = Ph::Main; g.turn = 5; g.active = 0; g.dirty = true;
        let mut l = Lab { g, gm: None }; l.bf(0, "Monastery of Hirana"); l.bf(1, "Monastery of Hirana"); l
    }
    pub fn g(&self) -> &G { self.gm.as_ref().map_or(&self.g, |x| &x.g) }
    fn id(n: &str) -> CardId { find(n).unwrap_or_else(|| panic!("no card {n}")) }
    pub fn bf(&mut self, b: usize, n: &str) { let o = self.g.bfs[b].o; let c = Self::id(n); let x = self.g.om(o); x.card = c; x.print = c }
    pub fn legend(&mut self, p: P, n: &str) -> O { let o = self.g.new_obj(Self::id(n), p, Zone::Legend); self.g.pl[p].legends.push(o); o }
    pub fn hand(&mut self, p: P, n: &str) -> O { let o = self.g.new_obj(Self::id(n), p, Zone::Hand); self.g.pl[p].hand.push(o); o }
    pub fn deck(&mut self, p: P, n: &str) -> O { let o = self.g.new_obj(Self::id(n), p, Zone::Deck); self.g.pl[p].deck.push(o); o }
    pub fn trash(&mut self, p: P, n: &str) -> O { let o = self.g.new_obj(Self::id(n), p, Zone::Trash); self.g.pl[p].trash.push(o); o }
    /// A ready unit or gear. At a battlefield its controller takes control without scoring.
    pub fn put(&mut self, p: P, n: &str, l: Loc) -> O {
        let o = self.g.new_obj(Self::id(n), p, Zone::Board); self.g.om(o).loc = l; self.g.board.push(o);
        if let Loc::Bf(b) = l { if self.g.is_unit(o) { let b = b as usize; if self.g.bfs[b].ctrl > 1 { self.g.bfs[b].ctrl = p as u8 } } } o
    }
    pub fn base(&mut self, p: P, n: &str) -> O { self.put(p, n, Loc::Base(p as u8)) }
    pub fn hidden(&mut self, p: P, n: &str, b: u8) -> O { let o = self.g.new_obj(Self::id(n), p, Zone::Facedown); self.g.om(o).loc = Loc::Bf(b); self.g.bfs[b as usize].face.push(o); o }
    pub fn runes(&mut self, p: P, n: &str, k: usize) { for _ in 0..k { let o = self.g.new_obj(Self::id(&format!("{n} Rune")), p, Zone::Board); self.g.om(o).loc = Loc::Base(p as u8); self.g.pl[p].runes.push(o) } }
    /// Ready runes of all six domains.
    pub fn rich(&mut self, p: P) { for d in ["Fury", "Calm", "Mind", "Body", "Chaos", "Order"] { self.runes(p, d, 4) } }
    pub fn start(&mut self) { self.gm = Some(Game::from_state(self.g.clone())) }
    pub fn game(&mut self) -> &mut Game { if self.gm.is_none() { self.start() } self.gm.as_mut().unwrap() }
    pub fn options(&mut self) -> Vec<(u16, String, Opt)> { let gm = self.game(); let Some(d) = gm.dec() else { return vec![] }; d.legal.iter().map(|&i| (i, bot::label(&gm.g, d.opts[i as usize]), d.opts[i as usize])).collect() }
    pub fn can(&mut self, s: &str) -> bool { self.options().iter().any(|o| o.1 == s) }
    /// Does the option with this label.
    pub fn act(&mut self, s: &str) -> &mut Lab {
        let v = self.options(); let Some(o) = v.iter().find(|o| o.1 == s) else { panic!("no option {s:?} for player {:?} at {:?}: {:?}", self.game().dec().map(|d| d.p), self.game().dec().map(|d| d.prompt), v.iter().map(|x| &x.1).collect::<Vec<_>>()) };
        let id = o.0; self.game().apply(id).unwrap(); self
    }
    pub fn opt(&mut self, f: Opt) -> &mut Lab { let v = self.options(); let Some(o) = v.iter().find(|o| o.2 == f) else { panic!("no option {f:?}: {v:?}") }; let id = o.0; self.game().apply(id).unwrap(); self }
    pub fn pick(&mut self, o: O) -> &mut Lab { self.opt(Opt::Pick(o)) }
    pub fn mv(&mut self, o: O, l: Loc) -> &mut Lab { self.opt(Opt::Move(o, l)) }
    pub fn kind(&mut self) -> Option<Dk> { self.game().dec().map(|d| d.kind) }
    pub fn who(&mut self) -> Option<P> { self.game().dec().map(|d| d.p) }
    /// Passes until the turn player can act freely again, answering other questions with the first option.
    pub fn settle(&mut self) -> &mut Lab { for _ in 0..80 { match self.kind() { Some(Dk::Main) | None => break, _ => { let v = self.options(); let id = v[0].0; self.game().apply(id).unwrap(); } } } self }
    /// Passes only while players may respond.
    pub fn pass(&mut self) -> &mut Lab { for _ in 0..80 { if matches!(self.kind(), Some(Dk::Priority | Dk::Focus)) { self.act("Pass"); } else { break } } self }
    pub fn end(&mut self) -> &mut Lab { self.act("End turn").settle() }
    pub fn m(&self, o: O) -> i16 { self.g().might(o) }
    pub fn at(&self, o: O) -> Option<Loc> { if self.g().on_board(o) { Some(self.g().loc(o)) } else { None } }
    pub fn score(&self, p: P) -> i16 { self.g().pl[p].score }
    pub fn hand_n(&self, p: P) -> usize { self.g().pl[p].hand.len() }
    /// Checks that a script exists.
    pub fn ok(n: &str) -> bool { find(n).map_or(false, |c| card(c).supported) }
}
impl Default for Lab { fn default() -> Self { Self::new() } }
pub const B0: Loc = Loc::Bf(0);
pub const B1: Loc = Loc::Bf(1);
pub const BASE0: Loc = Loc::Base(0);
pub const BASE1: Loc = Loc::Base(1);
pub fn kw(g: &G, o: O, k: Kw) -> i16 { g.kw(o, k) }
