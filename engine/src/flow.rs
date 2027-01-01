//! Turn structure, cleanups, showdowns, combat and scoring. `step` does one indivisible piece of the game.
use crate::db::*;
use crate::dsl::*;
use crate::g::*;
use crate::play::*;

impl G {
    pub fn step(&mut self) -> R {
        if self.winner.is_some() { return Err(Stop::Over) }
        if self.dirty { return self.cleanup() }
        if let Some(ix) = self.chain.iter().position(|i| i.pending) {
            if self.fizz { self.drop_pending(ix); return Ok(()) }
            let tm = if self.show.is_some() { Timing::Focus } else { Timing::Main };
            return self.finalize(ix, tm);
        }
        if !self.chain.is_empty() {
            if self.fizz { let k = self.chain.len() - 1; self.drop_pending(k); return Ok(()) }
            return self.priority();
        }
        self.entered.clear();
        if self.show.is_some() { return self.show_step() }
        if matches!(self.phase, Ph::Begin | Ph::Score | Ph::Channel | Ph::Draw | Ph::MainStart | Ph::Main | Ph::End) && self.bfs.iter().any(|b| b.cont < 2) { return self.start_showdown() }
        self.phase_step()
    }

    // ---- cleanup (323) ----
    fn cleanup(&mut self) -> R {
        self.dirty = false;
        let v = self.victory();
        for p in 0..2 { if self.pl[p].score >= v && self.pl[p].score > self.pl[1 - p].score { self.win(p, "points"); return Ok(()) } }
        // mods tied to another permanent
        if self.mods.iter().any(|m| matches!(m.d, Dur::While(..)) || !self.on_board(m.o) || self.o(m.o).ep != m.ep) {
            let keep: Vec<bool> = self.mods.iter().map(|m| self.on_board(m.o) && self.o(m.o).ep == m.ep && match m.d { Dur::While(o, ep) => self.on_board(o) && self.o(o).ep == ep, _ => true }).collect();
            let mut k = keep.iter(); self.mods.retain(|_| *k.next().unwrap());
        }
        for (l, o, ep) in self.lent.clone() { if !self.on_board(o) || self.o(o).ep != ep {
            self.lent.retain(|x| x.0 != l); for p in 0..2 { self.pl[p].legends.retain(|&x| x != l) }
            self.om(l).zone = Zone::Gone; self.om(l).ep += 1; self.n0("legendGone", 0, l);
        } }
        self.fix_roles();
        for o in self.units().collect::<Vec<_>>() {
            let m = self.might(o) >= 5;
            if m != self.o(o).mighty { self.om(o).mighty = m; if m { self.emit(Ev::Mighty(o)) } }
            let m = self.might(o) >= 10; if m != self.o(o).big { self.om(o).big = m; if m { self.emit(Ev::Big(o)) } }
        }
        let dead: Vec<O> = self.units().filter(|&o| self.lethal(o)).collect();
        if !dead.is_empty() { self.kill_r(&dead, 255)?; self.dirty = true; return Ok(()) }
        for b in 0..self.bfs.len() {
            let l = Loc::Bf(b as u8); let c = self.bfs[b].ctrl; let busy = self.show.map_or(false, |s| s.bf as usize == b);
            if c < 2 && self.chain.is_empty() && !busy && self.n_at(c as P, l) == 0 { self.set_ctrl(b, 255) }
            for o in self.bfs[b].face.clone() { if self.o(o).ctrl != self.bfs[b].ctrl { self.to_trash(o) } }
            if self.bfs[b].cont < 2 && !busy && self.n_at(self.bfs[b].cont as P, l) == 0 { self.bfs[b].cont = 255 }
            if self.bfs[b].cont > 1 && !busy { let o = self.units_at(l).find(|&o| self.ctrl(o) as u8 != self.bfs[b].ctrl); if let Some(o) = o { self.bfs[b].cont = self.ctrl(o) as u8 } }
        }
        for o in self.board.clone() {
            if !self.on_board(o) { continue }
            let x = *self.o(o);
            if x.host != NO { if !self.on_board(x.host) || !self.is_unit(x.host) { self.detach(o) } continue }
            let stray = match x.loc { Loc::Bf(_) => !self.is_unit(o) && self.kw(o, Kw::Deploy) == 0, Loc::Base(p) => p != x.ctrl, Loc::None => true };
            if stray { self.recall(o) }
        }
        Ok(())
    }
    fn set_ctrl(&mut self, b: usize, p: u8) { if self.bfs[b].ctrl != p { self.bfs[b].ctrl = p; self.dirty = true; let o = self.bfs[b].o; self.note("control", p as P, o, |n| n.n = b as i16) } }
    fn fix_roles(&mut self) {
        let sh = self.show.filter(|s| s.combat && s.step < 6);
        let mut new = vec![];
        for o in self.units().collect::<Vec<_>>() {
            let want = match sh { Some(s) if self.loc(o) == Loc::Bf(s.bf) => if self.ctrl(o) == s.att { 1 } else { 2 }, _ => 0 };
            if self.o(o).role != want { self.om(o).role = want; self.dirty = true; if want > 0 { self.om(o).mem |= FOUGHT; new.push((want, o)) } }
        }
        new.sort();
        for (w, o) in new { self.emit(if w == 1 { Ev::Attack(o) } else { Ev::Defend(o) }) }
    }

    // ---- chain ----
    fn priority(&mut self) -> R {
        if self.passes >= 2 { self.passes = 0; return self.resolve() }
        let p = self.prio;
        if self.auto & 1 << p != 0 && self.ans.len() == self.cur { self.passes += 1; self.prio = 1 - p; return Ok(()) }
        let acts = self.actions(p, Timing::Priority);
        let mut o = vec![Opt::Pass]; o.extend(acts);
        let src = self.chain.last().unwrap().src;
        let k = self.ask(p, Dk::Priority, "Respond or pass", src, o.clone())?;
        if k == 0 {
            self.passes += 1;
            self.prio = 1 - p; return Ok(());
        }
        self.passes = 0;
        self.do_action(p, o[k], Timing::Priority)
    }

    // ---- showdowns and combat ----
    fn both_at(&self, b: u8) -> bool { let l = Loc::Bf(b); self.n_at(0, l) > 0 && self.n_at(1, l) > 0 }
    fn start_showdown(&mut self) -> R {
        let staged: Vec<u8> = (0..self.bfs.len() as u8).filter(|&b| self.bfs[b as usize].cont < 2).collect();
        let calm: Vec<u8> = staged.iter().copied().filter(|&b| !self.both_at(b)).collect();
        let v = if calm.is_empty() { staged } else { calm };
        let k = if v.len() > 1 { self.ask(self.active, Dk::Battlefield, "Choose which battlefield is fought over first", NO, v.iter().map(|&b| Opt::Pick(self.bfs[b as usize].o)).collect())? } else { 0 };
        let b = v[k]; let att = self.bfs[b as usize].cont as P; let combat = self.both_at(b);
        self.show = Some(Show { bf: b, combat, focus: att, passes: 0, att, step: 0, recalled: false }); self.excess = [0; 2];
        let o = self.bfs[b as usize].o;
        self.note("showdown", att, o, |n| { n.n = b as i16; n.m = combat as i16 });
        self.emit(Ev::ShowStart(b));
        if combat { self.start_combat(b) }
        self.dirty = true; Ok(())
    }
    fn start_combat(&mut self, b: u8) {
        let s = self.show.as_mut().unwrap(); s.combat = true; let att = s.att;
        let o = self.bfs[b as usize].o; self.note("combat", att, o, |n| n.n = b as i16);
        self.emit(Ev::CombatStart { bf: b, att, def: 1 - att });
        self.emit(Ev::AttackGroup { p: att, bf: b });
        self.fix_roles();
    }
    fn show_step(&mut self) -> R {
        let s = self.show.unwrap(); let b = s.bf as usize; let l = Loc::Bf(s.bf);
        match s.step {
            0 => {
                if !s.combat && self.both_at(s.bf) { self.start_combat(s.bf); self.dirty = true; return Ok(()) }
                let p = s.focus;
                if self.auto & 1 << p != 0 && self.ans.len() == self.cur { let sh = self.show.as_mut().unwrap(); sh.passes += 1; if sh.passes >= 2 { sh.step = if s.combat { 1 } else { 9 } } else { sh.focus = 1 - p } return Ok(()) }
                let acts = self.actions(p, Timing::Focus);
                let mut o = vec![Opt::Pass]; o.extend(acts);
                let src = self.bfs[b].o;
                let k = self.ask(p, Dk::Focus, "Play something or pass", src, o.clone())?;
                let sh = self.show.as_mut().unwrap();
                if k == 0 {
                    sh.passes += 1; if sh.passes >= 2 { sh.step = if s.combat { 1 } else { 9 } } else { sh.focus = 1 - p }
                    self.n0("pass", p, NO); return Ok(());
                }
                sh.passes = 0;
                self.do_action(p, o[k], Timing::Focus)
            }
            1 => {
                if self.both_at(s.bf) { self.combat_damage(s)?; }
                // deaths and healing follow at once, before anything that died can trigger
                self.combat_cleanup(s, l)
            }
            3 => {
                self.show.as_mut().unwrap().step = 5;
                let n = [self.n_at(0, l), self.n_at(1, l)];
                if !s.recalled && (n[0] > 0) != (n[1] > 0) { let p = if n[0] > 0 { 0 } else { 1 }; self.emit(Ev::Win { p, bf: s.bf }) }
                self.dirty = true; Ok(())
            }
            5 => {
                self.show.as_mut().unwrap().step = 6;
                if !self.both_at(s.bf) { self.establish(b); }
                self.dirty = true; Ok(())
            }
            6 => {
                self.emit(Ev::CombatEnd(s.bf));
                for o in self.units().collect::<Vec<_>>() { self.om(o).role = 0; self.om(o).mem &= !FOUGHT }
                self.mods.retain(|m| m.d != Dur::Combat); self.pmods.retain(|m| m.2 != Dur::Combat); self.delayed.retain(|d| d.d != Dur::Combat);
                if self.both_at(s.bf) { let c = self.bfs[b].ctrl; self.bfs[b].cont = if c < 2 { 1 - c } else { s.att as u8 } } else { self.bfs[b].cont = 255 }
                self.show = None; self.dirty = true; Ok(())
            }
            _ => {
                // end of a showdown without combat (348.2)
                if self.both_at(s.bf) { self.show.as_mut().unwrap().step = 0; self.show.as_mut().unwrap().passes = 0; self.start_combat(s.bf); self.dirty = true; return Ok(()) }
                self.show = None; self.establish(b); self.dirty = true; Ok(())
            }
        }
    }
    /// Combat cleanup: deaths, heal everything, recall attackers.
    fn combat_cleanup(&mut self, s: Show, l: Loc) -> R {
        let dead: Vec<O> = self.units().filter(|&o| self.lethal(o)).collect();
        if !dead.is_empty() { self.kill_r(&dead, 255)?; }
        for o in self.units().collect::<Vec<_>>() { self.heal(o) }
        let mut rec = false;
        if self.n_at(1 - s.att, l) > 0 {
            let all = self.n_at(s.att, l) > 0 && self.has_flag2(s.att, flag2::TIE_RECALL);
            for o in self.units_at(l).collect::<Vec<_>>() { if all || self.ctrl(o) == s.att { self.recall(o); rec = true } }
        }
        let sh = self.show.as_mut().unwrap(); sh.recalled = rec; sh.step = 3; self.dirty = true; Ok(())
    }
    /// The player with units here takes control; that is a Conquer if they haven't scored it this turn.
    fn establish(&mut self, b: usize) {
        let l = Loc::Bf(b as u8); self.bfs[b].cont = 255;
        let p = if self.n_at(0, l) > 0 { 0 } else if self.n_at(1, l) > 0 { 1 } else { self.set_ctrl(b, 255); return };
        if self.bfs[b].ctrl == p as u8 { return }
        self.conq_open = self.bfs[b].ctrl > 1;
        self.set_ctrl(b, p as u8);
        for o in self.bfs[b].face.clone() { if self.o(o).ctrl != p as u8 { self.to_trash(o) } }
        if !self.bfs[b].scored[p] { self.score_bf(p, b, true) }
    }
    pub fn score_bf(&mut self, p: P, b: usize, conquer: bool) {
        let o = self.bfs[b].o;
        if self.c(o).s.flag & flag::NO_SCORE_EARLY != 0 && self.pl[p].turns < 3 { return }
        self.bfs[b].scored[p] = true;
        self.note(if conquer { "conquer" } else { "hold" }, p, o, |n| n.n = b as i16);
        if conquer { for u in self.my_at(p, Loc::Bf(b as u8)).collect::<Vec<_>>() { self.om(u).mem |= CONQUERED } }
        if conquer { self.pl[p].conq += 1; self.bfs[b].conq_turn[p] = true } else { self.pl[p].held += 1 }
        if self.pl[p].turns <= 2 && self.sources().any(|x| self.c(x).s.flag2 & flag2::DRAW_FOR_POINT != 0) { self.draw(p, 1) }
        else if conquer && self.pl[p].score >= self.victory() - 1 && !self.bfs.iter().all(|f| f.scored[p]) { self.draw(p, 1) } else { self.gain(p, 1, if conquer { "conquer" } else { "hold" }) }
        self.emit(if conquer { Ev::Conquer { p, bf: b as u8 } } else { Ev::Hold { p, bf: b as u8 } });
        self.emit(Ev::Scored(p));
    }
    /// Damage a unit must be assigned before the next one may be (467.2.c).
    pub fn need(&self, o: O) -> i16 {
        let ep = self.o(o).ep; let mut n = (self.might_raw(o).max(0) - self.o(o).damage).max(1);
        let p = self.ctrl(o); if self.has_flag(1 - p, flag::LETHAL_ANY) { n = 1 }
        // doubled damage counts as it is assigned (467.2.c.5), after prevention
        for m in &self.mods { if m.o == o && m.ep == ep && m.m == M::Double { n = (n + 1) / 2 } }
        for m in &self.mods { if m.o == o && m.ep == ep { if let M::Prevent(v) = m.m { n += v } } }
        n
    }
    fn combat_damage(&mut self, s: Show) -> R {
        let l = Loc::Bf(s.bf); let mut hits: Vec<(O, i16, P)> = vec![];
        for p in [s.att, 1 - s.att] {
            let mine: Vec<O> = self.my_at(p, l).collect();
            let mut dmg: i16 = mine.iter().filter(|&&o| !self.o(o).stunned && !self.fl(o, chf::NO_COMBAT_DMG)).map(|&o| self.might(o)).sum();
            let ignore = mine.iter().any(|&o| self.fl(o, chf::IGNORE_TANK)) || self.flagged(flag::IGNORE_TANK).any(|x| mine.contains(&x));
            let mut left: Vec<O> = self.my_at(1 - p, l).filter(|&o| !self.fl(o, chf::NO_DAMAGE)).collect();
            if dmg <= 0 || left.is_empty() { continue }
            let class = |g: &G, o: O| -> u8 { if ignore { 1 } else if g.kw(o, Kw::Tank) > 0 { 0 } else if g.kw(o, Kw::Backline) > 0 { 2 } else { 1 } };
            let total: i16 = left.iter().map(|&o| self.need(o)).sum();
            let mut last = NO; let mut done = vec![];
            while dmg > 0 && !left.is_empty() {
                let c = left.iter().map(|&o| class(self, o)).min().unwrap();
                let v: Vec<O> = left.iter().copied().filter(|&o| class(self, o) == c).collect();
                let sum: i16 = v.iter().map(|&o| self.need(o)).sum();
                let o = if dmg >= sum || v.len() == 1 { v[0] } else {
                    let k = self.ask_full(p, Dk::Damage, "Assign combat damage: who takes it next?", self.bfs[s.bf as usize].o, v.iter().map(|&o| Opt::Pick(o)).collect(), done.clone(), 1, 1)?; v[k]
                };
                let n = self.need(o).min(dmg); dmg -= n; hits.push((o, n, p)); left.retain(|&x| x != o); last = o; done.push(o);
            }
            let _ = total;
            if dmg > 0 { self.excess[p] = dmg; if let Some(h) = hits.iter_mut().find(|h| h.0 == last) { h.1 += dmg } }
        }
        for (o, n, p) in hits { self.hit(o, n, p, 8, NO); }
        Ok(())
    }

    // ---- phases ----
    fn set_phase(&mut self, p: Ph) { self.phase = p; self.sub = 0; self.dirty = true }
    fn phase_note(&mut self, s: &'static str) { let p = self.active; self.note("phase", p, NO, |n| n.s = s) }
    fn phase_step(&mut self) -> R {
        let p = self.active;
        match self.phase {
            Ph::Setup => { self.phase = Ph::Mulligan(0); Ok(()) }
            Ph::Mulligan(k) => {
                let q = if k == 0 { self.first } else { 1 - self.first };
                let h = self.pl[q].hand.clone();
                let v = self.pick(q, "Mulligan: choose up to 2 cards to replace", NO, &h, 0, 2)?;
                for &o in &v { self.pl[q].hand.retain(|&x| x != o) }
                self.draw(q, v.len()); self.pl[q].drawn = 0;
                for &o in &v { self.pl[q].hand.push(o) }
                self.recycle(&v);
                if k == 0 { self.phase = Ph::Mulligan(1) } else { self.turn = 1; self.begin_turn() }
                self.chain.clear(); Ok(())
            }
            Ph::Awaken => {
                self.phase_note("awaken");
                let v: Vec<O> = self.board.iter().copied().filter(|&o| self.ctrl(o) == p).chain(self.pl[p].legends.clone()).chain(self.pl[p].runes.clone()).collect();
                let stuck = self.sources().any(|x| self.c(x).s.flag2 & flag2::NO_UNIT_AWAKEN != 0);
                for o in v { if self.c(o).s.flag & flag::NO_AWAKEN == 0 && !(stuck && self.is_unit(o)) { self.ready_by(o, 254) } }
                self.set_phase(Ph::Begin); Ok(())
            }
            Ph::Begin => {
                if self.sub == 0 { self.sub = 1; self.phase_note("beginning"); self.emit(Ev::Begin(p)); self.dirty = true; return Ok(()) }
                self.set_phase(Ph::Score); Ok(())
            }
            Ph::Score => {
                if self.sub == 0 {
                    self.sub = 1; self.dirty = true;
                    for b in 0..self.bfs.len() { if self.bfs[b].ctrl as P == p && !self.bfs[b].scored[p] { self.score_bf(p, b, false) } }
                    return Ok(());
                }
                self.set_phase(Ph::Channel); Ok(())
            }
            Ph::Channel => {
                self.phase_note("channel");
                let n = if self.flagged(flag::ONE_CHANNEL).any(|o| self.at_bf(o)) { 1 } else { 2 } + (self.pl[p].turns == 1 && p != self.first) as usize;
                self.channel(p, n, false); self.set_phase(Ph::Draw); Ok(())
            }
            Ph::Draw => {
                self.phase_note("draw");
                if !self.has_flag(p, flag::SKIP_DRAW) { self.draw(p, 1) }
                self.set_phase(Ph::MainStart); Ok(())
            }
            Ph::MainStart => {
                self.phase_note("main"); self.pl[0].pool.clear(); self.pl[1].pool.clear();
                self.emit(Ev::Main(p)); self.set_phase(Ph::Main); Ok(())
            }
            Ph::Main => {
                if self.auto & 4 != 0 && self.ans.len() == self.cur { self.ask(p, Dk::Main, "Your turn", NO, vec![Opt::EndTurn])?; }
                let acts = self.actions(p, Timing::Main);
                let mut o = vec![Opt::EndTurn]; o.extend(acts);
                let k = self.ask(p, Dk::Main, "Your turn", NO, o.clone())?;
                if k == 0 { self.set_phase(Ph::End); return Ok(()) }
                self.do_action(p, o[k], Timing::Main)
            }
            Ph::End => {
                if self.sub == 0 { self.sub = 1; self.phase_note("ending"); self.pmods.retain(|m| m.2 != Dur::NextEnd(p as u8)); self.emit(Ev::End(p));
                    let v: Vec<O> = self.mods.iter().filter(|m| m.m == M::EndKill && self.on_board(m.o) && self.o(m.o).ep == m.ep).map(|m| m.o).collect(); if !v.is_empty() { self.kill_r(&v, 255)?; } self.dirty = true; return Ok(()) }
                self.set_phase(Ph::Expire); Ok(())
            }
            Ph::Expire => {
                for o in self.units().collect::<Vec<_>>() { self.heal(o); self.om(o).stunned = false; self.om(o).hurt = false; self.om(o).dby = 0 }
                self.mods.retain(|m| m.d != Dur::Turn && m.d != Dur::Combat); self.pmods.retain(|m| m.2 != Dur::Turn); self.delayed.retain(|d| d.d != Dur::Turn && d.d != Dur::Combat);
                self.pl[0].pool.clear(); self.pl[1].pool.clear(); self.dirty = true;
                // things can die or trigger when effects run out, so look twice
                self.sub += 1; if self.sub >= 2 { self.next_turn() } Ok(())
            }
            Ph::Over => Err(Stop::Over),
        }
    }
    fn next_turn(&mut self) {
        self.turn += 1;
        self.active = match self.extra_turns.pop() { Some(p) => p, None => 1 - self.active };
        self.begin_turn();
    }
    fn begin_turn(&mut self) {
        let p = self.active;
        for q in 0..2 {
            let x = &mut self.pl[q];
            x.played = 0; x.played_spells = 0; x.played_kinds = 0; x.discarded = 0; x.drawn = 0; x.chosen_enemy = 0; x.moved = 0; x.gained_xp = false; x.spent_big = false; x.big_spell = false; x.spent_power = 0; x.conq = 0; x.held = 0; x.died = 0;
            x.died_begin = false; x.gear_played = 0; x.gear_abs = 0; x.units_played = 0; x.equip_played = false; x.to_bf = false; x.units_died_enemy = 0;
        }
        self.pl[p].turns += 1; self.died_any = 0;
        for b in &mut self.bfs { b.scored = [false; 2]; b.conq_turn = [false; 2]; b.played = [0; 2]; b.units = [0; 2]; b.died = [0; 2]; b.mem = 0 }
        for o in &mut self.objs { o.mem = 0; o.moves = 0 }
        self.mods.retain(|m| m.d != Dur::Next(p as u8)); self.pmods.retain(|m| m.2 != Dur::Next(p as u8)); self.delayed.retain(|d| d.d != Dur::Next(p as u8));
        let t = self.turn; self.note("turn", p, NO, |n| n.n = t as i16);
        self.set_phase(Ph::Awaken);
    }
}
