//! A running game: replays the current step with the recorded answers whenever a choice is made.
use crate::db::*;
use crate::g::*;

#[derive(Clone)]
pub struct Game {
    pub g: G, cp: G, ban: Vec<u16>, seen: usize, pub log: Vec<u16>, pub out: Vec<Note>, pub stuck: u32,
}
impl Game {
    pub fn new(decks: [&Deck; 2], seed: u64, first: Option<P>) -> Result<Game, String> {
        let g = setup(decks, seed, first)?;
        let mut s = Game { cp: g.clone(), g, ban: vec![], seen: 0, log: vec![], out: vec![], stuck: 0 };
        s.run(); Ok(s)
    }
    /// Starts from a state built by hand (tests).
    pub fn from_state(g: G) -> Game { let mut s = Game { cp: g.clone(), g, ban: vec![], seen: 0, log: vec![], out: vec![], stuck: 0 }; s.run(); s }
    /// Wraps a state for simulation without touching it.
    pub fn sim(&self, f: impl FnOnce(&mut G)) -> Game {
        let mut cp = self.cp.clone(); cp.quiet = true; cp.notes.clear(); f(&mut cp);
        let mut g = cp.clone(); g.ans = self.g.ans.clone(); g.ban = self.ban.clone();
        let mut s = Game { cp, g, ban: self.ban.clone(), seen: 0, log: vec![], out: vec![], stuck: 0 }; s.run(); s
    }
    /// From here on these players (bit per player) pass whenever they could respond.
    pub fn auto(&mut self, v: u8) { self.cp.auto = v; self.g.auto = v }
    pub fn dec(&self) -> Option<&Dec> { self.g.dec.as_ref() }
    pub fn over(&self) -> bool { self.g.winner.is_some() }
    pub fn apply(&mut self, id: u16) -> Result<(), String> {
        let Some(d) = &self.g.dec else { return Err("no open decision".into()) };
        if !d.legal.contains(&id) { return Err(format!("{id} is not a legal action")) }
        let mut ans = std::mem::take(&mut self.g.ans); ans.push(id); self.log.push(id);
        self.restart(ans); self.run(); Ok(())
    }
    fn restart(&mut self, ans: Vec<u16>) { self.g.clone_from(&self.cp); self.g.ans = ans; self.g.ban = self.ban.clone() }
    fn run(&mut self) {
        loop {
            match self.g.step() {
                Ok(()) => {
                    self.flush(); self.seen = 0; self.g.notes.clear(); self.ban.clear();
                    let g = &mut self.g; g.ans.clear(); g.cur = 0; g.act_at = None; g.ban.clear(); g.fizz = false;
                    self.cp.clone_from(&self.g);
                }
                Err(Stop::Choice) => { self.flush(); return }
                Err(Stop::Over) => { self.flush(); self.g.dec = None; return }
                Err(Stop::Cancel) => { let k = self.g.act_at.unwrap_or(0); let mut a = std::mem::take(&mut self.g.ans); a.truncate(k); self.restart(a); self.seen = 0; self.out.push(Note { ty: "undo", p: 0, o: NO, a: NO, n: 0, m: 0, from: Zone::Gone, to: Zone::Gone, lf: Loc::None, lt: Loc::None, s: "", list: vec![], card: 0 }) }
                Err(Stop::Illegal) => {
                    self.stuck += 1;
                    match self.g.act_at {
                        Some(k) if k < self.g.ans.len() => { let mut a = std::mem::take(&mut self.g.ans); self.ban.push(a[k]); a.truncate(k); self.restart(a); self.seen = 0 }
                        _ => { self.restart(vec![]); self.g.fizz = true; self.seen = 0; if self.cp.fizz { panic!("step can't finish") } self.cp.fizz = true }
                    }
                }
            }
        }
    }
    fn flush(&mut self) { let n = self.g.notes.len(); if n > self.seen { self.out.extend_from_slice(&self.g.notes[self.seen..]); self.seen = n } else { self.seen = self.seen.min(n) } }
    pub fn take_notes(&mut self) -> Vec<Note> { std::mem::take(&mut self.out) }
}
