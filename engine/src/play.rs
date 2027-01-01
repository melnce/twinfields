//! Playing cards and activating abilities: legal actions, choices, costs, payment, resolution.
use crate::db::*;
use crate::dsl::*;
use crate::g::*;

/// Built-in keyword abilities live on the pseudo card `*keywords`; activated ones are addressed with this offset.
pub const KWAB: u8 = 100;
pub const KW_EQUIP: u8 = 0;
pub const KW_EMPOWER: u8 = 1;
/// Slot of the targets handed to a delayed ability.
pub const OLD: u16 = 999;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Timing { Main, Focus, Priority }

/// What a payment is for. Restricted resources check this.
#[derive(Clone, Copy, Debug)]
pub struct For { pub ty: Option<Ty>, pub unit_ab: bool, pub gear_ab: bool }
pub const EFFECT: For = For { ty: None, unit_ab: false, gear_ab: false };

#[derive(Default, Debug)]
pub struct Plan { pool: Vec<(usize, i16, bool)>, src: Vec<(O, O, u8)>, ex: Vec<O>, rc: Vec<O> }

impl Item {
    /// Targets chosen for a slot.
    pub fn all(&self, slot: u16) -> Vec<O> { self.t.iter().filter(|t| t.slot == slot).map(|t| t.o).collect() }
    pub fn one(&self, slot: u16) -> Option<O> { self.t.iter().find(|t| t.slot == slot).map(|t| t.o) }
    pub fn us(&self) -> Vec<O> { self.all(0) }
    pub fn a(&self) -> Option<O> { self.one(0) }
    pub fn b(&self) -> Option<O> { self.one(1) }
    /// Objects handed over when this delayed ability was created.
    pub fn old(&self) -> Vec<O> { self.all(OLD) }
    pub fn old1(&self) -> Option<O> { self.one(OLD) }
}

impl G {
    // ---- targets ----
    fn zone_of(&self, k: &TK) -> Vec<O> {
        match k {
            TK::Unit => self.units().collect(), TK::Gear => self.gears().collect(), TK::Perm => self.board.clone(),
            TK::Rune => self.pl[0].runes.iter().chain(&self.pl[1].runes).copied().collect(),
            TK::Legend => self.pl[0].legends.iter().chain(&self.pl[1].legends).copied().collect(),
            TK::Chain => self.chain.iter().filter(|i| !i.pending && i.kind != IK::Perm).map(|i| i.id + CHAIN0).collect(),
            TK::Trash => self.pl[0].trash.iter().chain(&self.pl[1].trash).copied().collect(),
            TK::Bf => self.bfs.iter().map(|b| b.o).collect(), TK::Player => vec![PLAYER0, PLAYER0 + 1],
            TK::Own => self.board.iter().copied().chain(self.bfs.iter().flat_map(|b| b.face.iter().copied())).collect(),
            TK::Card => self.bfs.iter().flat_map(|b| b.face.iter().copied()).collect(),
            TK::Dest => self.bfs.iter().map(|b| b.o).chain([PLAYER0, PLAYER0 + 1]).collect(),
            TK::Any => self.board.iter().chain(&self.pl[0].runes).chain(&self.pl[1].runes).chain(&self.pl[0].legends).chain(&self.pl[1].legends).copied().collect(),
        }
    }
    pub fn target_ok(&self, it: &Item, t: &Tg, o: O) -> bool {
        if matches!(t.k, TK::Unit | TK::Perm | TK::Gear) {
            if !self.on_board(o) { return false }
            if it.hid < 3 && !t.free_from_hidden && self.loc(o) != Loc::Bf(it.hid) { return false }
            if self.ctrl(o) != it.p && self.is_unit(o) && self.fl(o, chf::UNTARGET) { return false }
        }
        if matches!(t.k, TK::Any) && self.on_board(o) && self.ctrl(o) != it.p && self.is_unit(o) && self.fl(o, chf::UNTARGET) { return false }
        if matches!(t.k, TK::Bf) && it.hid < 3 && !t.free_from_hidden && self.loc(o) != Loc::Bf(it.hid) { return false }
        if matches!(t.k, TK::Dest) {
            let l = self.as_loc(o);
            // a destination must work for at least one of the units already chosen in the slot before
            let last = it.t.iter().filter(|t| t.slot != OLD && self.on_board(t.o) && self.is_unit(t.o)).map(|t| t.slot).max();
            let prev: Vec<O> = it.t.iter().filter(|t| Some(t.slot) == last).map(|t| t.o).filter(|&x| self.on_board(x) && self.is_unit(x)).collect();
            if !prev.is_empty() && !prev.iter().any(|&u| self.can_move(u, l, it.p)) { return false }
        }
        if matches!(t.k, TK::Chain) && o == it.id + CHAIN0 { return false }
        t.f.iter().all(|f| f(self, it, o))
    }
    pub fn as_loc(&self, o: O) -> Loc { if o >= PLAYER0 { Loc::Base((o - PLAYER0) as u8) } else { self.loc(o) } }
    pub fn candidates(&self, it: &Item, t: &Tg) -> Vec<O> { let mut v = self.zone_of(&t.k); v.retain(|&o| self.target_ok(it, t, o)); v }
    fn costs_more(&self, it: &Item, x: O) -> bool { !self.remake && self.on_board(x) && self.ctrl(x) != it.p && self.kw(x, Kw::Deflect) > 0 }
    fn has_targets(&self, it: &Item, tg: &[Tg]) -> bool {
        // Later slots can depend on earlier ones, so only the first slot and independent ones are checked with an empty item.
        for (k, t) in tg.iter().enumerate() {
            if t.min == 0 || t.soft { continue }
            if k > 0 && (t.dep || matches!(t.k, TK::Dest)) { continue }
            let mut c = self.candidates(it, t);
            if matches!(t.k, TK::Unit | TK::Perm) { c.retain(|&x| !self.costs_more(it, x) || { let mut j = it.clone(); j.t.push(Tgt { o: x, ep: 0, slot: 0, at: Loc::None }); self.can_pay(it.p, &self.total(&j), self.purpose(&j)) }) }
            if c.len() < t.min as usize { return false }
            if t.same_loc && t.min > 1 && !c.iter().any(|&a| c.iter().filter(|&&b| self.loc(b) == self.loc(a)).count() >= t.min as usize) { return false }
        }
        true
    }
    /// Lets the controller choose targets for one list of slots.
    fn choose_targets(&mut self, ix: usize, tg: &'static [Tg], base: u16) -> R {
        let (p, src) = (self.chain[ix].p, self.chain[ix].src);
        for (k, t) in tg.iter().enumerate() {
            let slot = base + k as u16; let mut got: Vec<O> = vec![];
            while got.len() < t.max as usize {
                let it = self.chain[ix].clone();
                // filters of an instruction see only the targets of the same instruction
                let local = local_item(&it, base);
                let mut c = self.candidates(&local, t); c.retain(|x| !got.contains(x));
                if t.same_loc { if let Some(&f) = got.first() { let l = self.loc(f); c.retain(|&x| self.loc(x) == l) } }
                if t.total > 0 { let s: i16 = got.iter().map(|&x| self.might(x)).sum(); c.retain(|&x| s + self.might(x) <= t.total) }
                if t.same_loc && got.is_empty() && t.min > 1 { let c2 = c.clone(); c.retain(|&a| c2.iter().filter(|&&b| self.loc(b) == self.loc(a)).count() >= t.min as usize) }
                // units whose Deflect can't be paid are no real options
                c.retain(|&x| !self.costs_more(&it, x) || { let mut j = it.clone(); j.t.push(Tgt { o: x, ep: 0, slot, at: Loc::None }); self.can_pay(p, &self.total(&j), self.purpose(&j)) });
                // and neither are units that don't bring a discount when one is needed
                if k == 0 && got.is_empty() && base == 0 && !self.remake && !self.can_pay(p, &self.total(&it), self.purpose(&it)) { c.retain(|&x| { let mut j = it.clone(); j.t.push(Tgt { o: x, ep: 0, slot, at: Loc::None }); self.can_pay(p, &self.total(&j), self.purpose(&j)) }) }
                if c.is_empty() { break }
                let mut opts: Vec<Opt> = c.iter().map(|&x| if matches!(t.k, TK::Dest) { Opt::At(self.as_loc(x)) } else if x >= PLAYER0 { Opt::Player((x - PLAYER0) as u8) } else { Opt::Pick(x) }).collect();
                if got.len() >= t.min as usize { opts.push(Opt::Done) }
                let kind = match t.k { TK::Bf => Dk::Battlefield, TK::Dest => Dk::Location, TK::Player => Dk::Player, _ => Dk::Target };
                let n = opts.len();
                let a = self.ask_full(p, kind, if t.prompt.is_empty() { t.auto_prompt() } else { t.prompt }, src, opts, got.clone(), t.min, t.max)?;
                if a == c.len() && n > c.len() { break }
                let o = c[a]; got.push(o);
                let ep = if self.real(o) { self.o(o).ep } else { 0 };
                let at = if self.on_board(o) { self.loc(o) } else { Loc::None }; self.chain[ix].t.push(Tgt { o, ep, slot, at });
            }
            if got.len() < t.min as usize && !t.soft { return Err(Stop::Illegal) }
        }
        Ok(())
    }

    // ---- locations ----
    /// Where a permanent could enter.
    pub fn places(&self, it: &Item, tm: Timing) -> Vec<Loc> {
        let (o, p) = (it.src, it.p); let c = card(it.card); let base = Loc::Base(p as u8);
        if let Some(l) = it.floc { return if self.loc_allowed(it, l) { vec![l] } else { vec![] } }
        if it.hid < 3 { let mut v = if c.ty == Ty::Unit && self.pm(p, |m| *m == Pm::NextUnitAnywhere) { self.all_bfs() } else { vec![Loc::Bf(it.hid)] }; v.retain(|&l| self.loc_allowed(it, l)); return v }
        if c.ty == Ty::Gear {
            if c.kw[Kw::Deploy as usize] > 0 { return self.all_bfs().into_iter().filter(|&l| self.loc_allowed(it, l)).collect() }
            return vec![base];
        }
        let normal = tm == Timing::Main || (tm == Timing::Focus && self.card_kw(o, Kw::Action) + self.card_kw(o, Kw::Reaction) > 0) || (tm == Timing::Priority && self.card_kw(o, Kw::Reaction) > 0);
        let mut v = vec![];
        if normal { v.push(base) }
        for b in 0..self.bfs.len() as u8 {
            let l = Loc::Bf(b);
            let mut ok = normal && self.bfs[b as usize].ctrl as P == p;
            ok |= self.card_kw(o, Kw::Ambush) > 0 && (self.n_at(p, l) > 0 || (c.s.flag2 & flag2::AMBUSH_ENEMY != 0 && self.n_at(1 - p, l) > 0));
            if normal && !ok {
                ok |= self.pm(p, |m| *m == Pm::NextUnitAnywhere);
                if let Some(f) = &c.s.place { ok |= f(self, o, b) }
                if !ok { for s in self.sources() { if self.ctrl(s) == p || self.is_bf(s) { if let Some(f) = &self.c(s).s.give_place { ok |= f(self, s, o, b) } } } }
            }
            if ok { v.push(l) }
        }
        if let Some(l) = it.oloc { if !v.contains(&l) { v.push(l) } }
        v.retain(|&l| self.loc_allowed(it, l));
        v
    }
    fn loc_allowed(&self, it: &Item, l: Loc) -> bool {
        let c = card(it.card);
        if c.ty == Ty::Unit && !self.place_ok(it.p, l) { return false }
        if let Some(f) = &c.s.only_place { if !f(self, it.src, l) { return false } }
        true
    }

    /// Destination chosen with `dest()`.
    pub fn dest(&self, i: &Item) -> Option<Loc> { i.t.iter().rev().find(|t| t.slot != OLD && (t.o >= PLAYER0 || (self.real(t.o) && self.is_bf(t.o)))).map(|t| self.as_loc(t.o)) }
    /// Plays a unit token where the controller wants, or at the battlefield a hidden card came from.
    pub fn token_i(&mut self, i: &Item, c: CardId, ready: bool) -> R<O> { if i.hid < 3 { self.token(i.p, c, Loc::Bf(i.hid), ready) } else { self.token_any(i.p, c, ready) } }
    /// Adds a battlefield to the board.
    pub fn add_bf(&mut self, c: CardId, p: P) -> Loc {
        let o = self.new_obj(c, p, Zone::Field); let l = Loc::Bf(self.bfs.len() as u8); self.om(o).loc = l;
        self.bfs.push(Bf { o, ctrl: 255, cont: 255, face: vec![], scored: [false; 2], under: vec![], conq_turn: [false; 2], played: [0; 2], units: [0; 2], died: [0; 2], mem: 0 });
        self.note("battlefield", p, o, |n| n.lt = l); l
    }

    // ---- costs ----
    pub fn deflect_cost(&self, it: &Item) -> i16 {
        let sf = if it.kind == IK::Spell { card(it.card).s.flag } else { 0 };
        if sf & flag::IGNORE_DEFLECT != 0 { return 0 }
        let mut n = 0;
        for t in &it.t {
            if t.slot == OLD || !self.on_board(t.o) || self.ctrl(t.o) == it.p { continue }
            let d = self.kw(t.o, Kw::Deflect);
            if d > 0 && !self.flagged(flag::HERE_IGNORE_DEFLECT).any(|s| (self.is_bf(s) || self.ctrl(s) == it.p) && self.loc(s) == self.loc(t.o)) { n += d }
        }
        n
    }
    pub fn extras(&self, it: &Item) -> &'static [Extra] { if matches!(it.kind, IK::Spell | IK::Perm) { &card(it.card).s.extra } else { &[] } }
    /// Abilities of chain items: the script entry.
    pub fn ab_of(&self, it: &Item) -> &'static Ab { &card(it.card).s.abs[it.ab as usize] }
    /// Total resource cost after all changes (356).
    pub fn total(&self, it: &Item) -> Cost {
        let c = card(it.card); let mut k;
        let play = matches!(it.kind, IK::Spell | IK::Perm);
        if play {
            k = match it.alt { Alt::Normal | Alt::Less(_) | Alt::LessE(_) => c.cost, Alt::Free => Cost::default(), Alt::FreeEnergy => { let mut x = c.cost; x.e = 0; x } Alt::For(x) => x };
            if c.ty == Ty::Gear && it.from == Zone::Hand && it.alt == Alt::Normal && self.pm(it.p, |m| matches!(m, Pm::GearFree(n) if c.cost.e <= *n)) { k.e = 0 }
            if k.e < 0 { k.e = it.x }
            let less: Vec<&Extra> = self.extras(it).iter().enumerate().filter(|(i, e)| !e.optional || it.paid(*i as u8)).map(|x| x.1).collect();
            if less.iter().any(|e| e.free) { k = Cost::default() }
            let n = it.npaid.max(1);
            let ez = self.has_flag2(it.p, flag2::CHEAP_OPTIONAL);
            for e in &less { for _ in 0..if e.many { n } else { 1 } { let mut x = e.cost; if ez && e.optional { cheaper(&mut x) } k.add(&x) } }
            if it.ready { let mut x = Cost::pw(1, &[if c.dom == 0 { ANY } else { c.dom }]); if ez { cheaper(&mut x) } k.add(&x) }
            let spire = self.sources().filter(|&s| self.c(s).s.flag2 & flag2::REPEAT_LESS != 0 && self.holds(s, it.p)).count() as i16;
            for r in &it.rpaid { let mut x = *r; x.less_e(spire, 0); if ez { cheaper(&mut x) } k.add(&x) }
            let d = self.deflect_cost(it); for _ in 0..d { k.pip(ANY) }
            let pc = Pc { p: it.p, o: it.src, ty: Some(c.ty), item: it };
            if c.ty == Ty::Unit { k.e += self.pmods.iter().filter(|m| m.0 as P == it.p && m.1 == Pm::UnitsCostMore).count() as i16 }
            for e in &less { for _ in 0..if e.many { n } else { 1 } { k.less_e(e.less.e, 0); for &m in e.less.pips() { k.less_pip(m); } } }
            if it.disc { k.less_e(2, 0) }
            match it.alt { Alt::Less(n) | Alt::LessE(n) => k.less_e(n, 0), _ => {} }
            for s in self.sources() { if self.o(s).host == NO { if let Some(f) = &self.c(s).s.cost { f(self, s, &pc, &mut k) } } }
            if let Some(f) = &c.s.self_cost { f(self, it.src, &pc, &mut k) }
            for m in &self.pmods { if m.0 as P == it.p { match m.1 {
                Pm::NextSpellLess(n) if c.ty == Ty::Spell => k.less_e(n, 0),
                Pm::NextCardLess(n, a) => { k.less_e(n, 0); for _ in 0..a { k.less_pip(ANY); } }
                Pm::NextUnitLess(n, a) if c.ty == Ty::Unit => { k.less_e(n, 0); for _ in 0..a { k.less_pip(ANY); } }
                _ => {}
            } } }
        } else {
            let a = self.ab_of(it); k = a.cost;
            if let Some(f) = &a.cost_f { f(self, it, &mut k) }
            let d = self.deflect_cost(it); for _ in 0..d { k.pip(ANY) }
            let pc = Pc { p: it.p, o: it.src, ty: None, item: it };
            for s in self.sources() { if self.o(s).host == NO { if let Some(f) = &self.c(s).s.cost { f(self, s, &pc, &mut k) } } }
        }
        k.e = k.e.max(0);
        k
    }
    pub fn has_flag2(&self, p: P, f: u32) -> bool { self.sources().any(|o| self.ctrl(o) == p && self.o(o).host == NO && self.c(o).s.flag2 & f != 0) }
    pub fn purpose(&self, it: &Item) -> For {
        match it.kind { IK::Spell | IK::Perm => For { ty: Some(card(it.card).ty), unit_ab: false, gear_ab: card(it.card).dual() }, _ => For { ty: None, unit_ab: self.real(it.src) && self.is_unit(it.src), gear_ab: self.real(it.src) && self.is_gear(it.src) } }
    }

    // ---- automatic payment ----
    fn restr_ok(&self, r: u8, f: For) -> bool {
        match r { 0 => true, 1 => f.ty == Some(Ty::Spell), 2 => f.ty == Some(Ty::Gear) || f.gear_ab, 3 => f.ty == Some(Ty::Unit) || f.unit_ab, 4 => self.show.is_some(), 5 => matches!(f.ty, Some(Ty::Unit | Ty::Gear)), _ => false }
    }
    /// Works out how to pay with what the player has, preferring resources that are cheap to give up.
    pub fn plan(&self, p: P, c: &Cost, f: For, spare: &[O]) -> Option<Plan> {
        let mut e = c.e.max(0); let mut pips: Vec<u8> = c.pips().to_vec(); pips.sort_by_key(|m| m.count_ones());
        let mut pl = Plan::default();
        if e == 0 && pips.is_empty() { return Some(pl) }
        let me = &self.pl[p];
        let take = |pips: &mut Vec<u8>, m: u8| -> bool { if let Some(i) = pips.iter().position(|x| x & m != 0) { pips.remove(i); true } else { false } };
        for pass in 0..2 { for (i, q) in me.pool.iter().enumerate() {
            if (q.restr != 0) != (pass == 0) || !self.restr_ok(q.restr, f) { continue }
            let k = q.e.min(e); let w = q.m != 0 && take(&mut pips, q.m);
            if k > 0 || w { e -= k; pl.pool.push((i, k, w)) }
        } }
        if e == 0 && pips.is_empty() { return Some(pl) }
        // abilities that add resources: free exhausts first, Gold before recycling runes, units last
        let mut free = vec![]; let mut gold = vec![]; let mut units = vec![];
        for o in self.sources() {
            if self.ctrl(o) != p || self.is_bf(o) || spare.contains(&o) { continue }
            let host = self.o(o).host;
            for (ix, a) in self.c(o).s.abs.iter().enumerate() {
                let Some(add) = a.add else { continue };
                if a.eff != (host != NO) || a.granted.is_some() || a.cost != Cost::default() || !self.restr_ok(a.restr, f) { continue }
                let me = if host != NO { host } else { o };
                if spare.contains(&me) || self.o(me).exhausted || (a.once && self.o(o).mem & (1 << ix) != 0) { continue }
                if a.cond.as_ref().map_or(false, |c| !c(self, me)) { continue }
                let ent = (me, o, ix as u8, self.add_of(p, o, add));
                if a.x.contains(&X::KillMe) { if a.x.len() == 2 { gold.push(ent) } } else if a.x == [X::Exh] { if self.is_unit(me) { units.push(ent) } else { free.push(ent) } }
            }
        }
        let use_src = |v: &Vec<(O, O, u8, Cost)>, e: &mut i16, pips: &mut Vec<u8>, pl: &mut Plan| {
            for &(me, via, ix, add) in v {
                if *e == 0 && pips.is_empty() { break }
                if pl.src.iter().any(|s| s.0 == me) { continue }
                let mut used = false;
                if add.e > 0 && *e > 0 { *e = (*e - add.e).max(0); used = true }
                for &m in add.pips() { if let Some(i) = pips.iter().position(|x| x & m != 0) { pips.remove(i); used = true } }
                if used { pl.src.push((me, via, ix)) }
            }
        };
        use_src(&free, &mut e, &mut pips, &mut pl);
        let runes: Vec<O> = me.runes.iter().copied().filter(|o| !spare.contains(o)).collect();
        let ready = runes.iter().filter(|&&o| !self.o(o).exhausted).count() as i16;
        if e > ready { use_src(&units, &mut e, &mut pips, &mut pl); }
        if e > ready { gold.sort_by_key(|g| -g.3.e); use_src(&gold, &mut e, &mut pips, &mut pl); if e > ready { return None } gold.retain(|g| !pl.src.iter().any(|s| s.0 == g.0)) }
        // match power to runes
        let dom = |o: O| self.c(o).dom;
        let mut left = vec![]; let mut matched: Vec<(u8, O)> = vec![];
        for &m in &pips {
            let cand = runes.iter().copied().filter(|o| !pl.rc.contains(o) && dom(*o) & m != 0)
                .max_by_key(|&o| (self.o(o).exhausted as i32 * 100) + runes.iter().filter(|&&r| dom(r) == dom(o) && !pl.rc.contains(&r)).count() as i32);
            match cand { Some(o) => { pl.rc.push(o); matched.push((m, o)) } None => left.push(m) }
        }
        let mut gi = gold.into_iter();
        for m in left { match gi.find(|g| g.3.pips().iter().any(|x| x & m != 0)) { Some(g) => { pl.src.push((g.0, g.1, g.2)); e = (e - g.3.e).max(0) } None => {
            if !self.any_recycle_unit(p) { return None } return None } } }
        for g in gi { let Some((m, o)) = matched.pop() else { break }; if g.3.pips().iter().any(|x| x & m != 0) { pl.src.push((g.0, g.1, g.2)); pl.rc.retain(|&x| x != o) } }
        // exhaust runes for energy: the ones about to be recycled first, then the most common domain
        for &o in &pl.rc { if e > 0 && !self.o(o).exhausted { pl.ex.push(o); e -= 1 } }
        while e > 0 {
            let o = runes.iter().copied().filter(|&o| !self.o(o).exhausted && !pl.ex.contains(&o)).max_by_key(|&o| runes.iter().filter(|&&r| dom(r) == dom(o) && !self.o(r).exhausted && !pl.ex.contains(&r)).count())?;
            pl.ex.push(o); e -= 1;
        }
        Some(pl)
    }
    /// What an add ability gives: Gold gives more with Renata Glasc, Chem-Baroness.
    pub fn add_of(&self, p: P, via: O, a: Cost) -> Cost { let mut a = a; if self.o(via).card == db().tok.gold && self.has_flag2(p, flag2::GOLD_PLUS) && self.near(p) { a.e += 1 } a }
    /// The player controls this battlefield card.
    pub fn holds(&self, bf: O, p: P) -> bool { matches!(self.loc(bf), Loc::Bf(b) if self.bfs[b as usize].ctrl as P == p) }
    fn any_recycle_unit(&self, _p: P) -> bool { false }
    /// The player could pay for this card if an effect let them play it this way.
    /// Quick yes: ready runes give the energy, and one rune each matches the power.
    fn runes_pay(&self, p: P, c: &Cost) -> bool {
        let (mut ready, mut n) = (0, [0u8; 8]);
        for &o in &self.pl[p].runes { ready += !self.o(o).exhausted as i16; n[(self.c(o).dom.trailing_zeros() as usize).min(7)] += 1 }
        if c.e > ready { return false }
        for wide in [false, true] { for &m in c.pips() { if (m.count_ones() > 1) == wide { let Some(k) = (0..7).filter(|k| m & 1 << k != 0 && n[*k] > 0).max_by_key(|&k| n[k]) else { return false }; n[k] -= 1 } } }
        true
    }
    pub fn affords(&self, p: P, o: O, alt: Alt) -> bool {
        let c = self.o(o).card; let mut i = Item::new(if card(c).ty == Ty::Spell { IK::Spell } else { IK::Perm }, p, o, c); i.alt = alt; i.from = self.o(o).zone;
        self.can_pay(p, &self.total(&i), self.purpose(&i))
    }
    pub fn can_pay(&self, p: P, c: &Cost, f: For) -> bool { self.runes_pay(p, c) || self.plan(p, c, f, &[]).is_some() }
    pub fn pay(&mut self, p: P, c: &Cost, f: For, spare: &[O]) -> R {
        let pl = self.plan(p, c, f, spare).ok_or(Stop::Illegal)?;
        for &(i, e, w) in &pl.pool { let q = &mut self.pl[p].pool[i]; q.e -= e; if w { q.m = 0 } }
        self.pl[p].pool.retain(|q| q.e > 0 || q.m != 0);
        for &(me, via, ix) in &pl.src {
            let a = &self.c(via).s.abs[ix as usize]; if a.once { self.om(via).mem |= 1 << ix }
            if a.x.contains(&X::KillMe) { self.kill(me, p as u8) } else { self.exhaust(me) }
            self.note("ability", p, me, |_| {});
            if self.real(me) { self.emit(Ev::Used { o: me, p, e: 0, act: true }) }
            // leftover resources stay in the pool
            let add = self.add_of(p, via, a.add.unwrap()); let (mut e, mut pips) = (c.e, c.pips().to_vec()); let _ = (&mut e, &mut pips);
            if add.e > 1 || (add.e > 0 && add.n > 0) { let spare_e = pl.spare(self, p, c); if spare_e > 0 { self.add_pool(p, &Cost::e(spare_e), a.restr) } }
        }
        for &o in &pl.ex { self.om(o).exhausted = true; self.note("rune", p, o, |n| n.s = "exhaust") }
        if !pl.rc.is_empty() { for &o in &pl.rc { self.note("rune", p, o, |n| n.s = "recycle") } self.recycle(&pl.rc) }
        self.pl[p].spent_power = self.pl[p].spent_power.saturating_add(c.n);
        if c.n > 0 && !pl.src.is_empty() { self.dirty = true }
        Ok(())
    }
    pub fn pay_may(&mut self, p: P, c: Cost, prompt: &'static str, src: O) -> R<bool> {
        if !self.can_pay(p, &c, EFFECT) { return Ok(false) }
        if !self.yes(p, prompt, src)? { return Ok(false) }
        self.pay(p, &c, EFFECT, &[])?; Ok(true)
    }

    // ---- other costs ----
    fn x_from(&self, p: P, src: O, x: X) -> Vec<O> {
        let mine = |o: &O| self.ctrl(*o) == p;
        match x {
            X::KillUnit => self.my_units(p).collect(),
            X::KillGear | X::ReturnGear => self.gears().filter(mine).collect(),
            X::KillPerm => self.board.iter().copied().filter(mine).collect(),
            X::KillOtherPerm => self.board.iter().copied().filter(mine).filter(|&o| o != src).collect(),
            X::KillMighty => self.my_units(p).filter(|&o| self.might(o) >= 5).collect(),
            X::KillAnimal => self.my_units(p).filter(|&o| self.animal(o)).collect(),
            X::ExhUnit => self.my_units(p).filter(|&o| !self.o(o).exhausted && o != src).collect(),
            X::ExhOther => { let t: Vec<O> = self.chain.last().map_or(vec![], |i| i.t.iter().map(|t| t.o).collect()); self.my_units(p).filter(|&o| !self.o(o).exhausted && !t.contains(&o)).collect() }
            X::ExhMighty => self.my_units(p).filter(|&o| !self.o(o).exhausted && self.might(o) >= 5 && o != src).collect(),
            X::ReturnUnit => self.my_units(p).collect(),
            X::KillHere => self.my_at(p, self.loc(src)).collect(),
            X::ReturnHere => self.my_at(p, self.loc(src)).collect(),
            X::SpendBuff => self.my_units(p).filter(|&o| self.o(o).buffs > 0).collect(),
            X::Discard(_) => self.pl[p].hand.iter().copied().filter(|&o| o != src).collect(),
            X::DiscardGear => self.pl[p].hand.iter().copied().filter(|&o| o != src && self.is_gear(o)).collect(),
            X::DiscardSpell => self.pl[p].hand.iter().copied().filter(|&o| o != src && self.c(o).ty == Ty::Spell).collect(),
            X::RecycleTrash(_) | X::BanishTrashAny => self.pl[p].trash.iter().copied().filter(|&o| o != src).collect(),
            X::RecycleTrashUnit | X::BanishTrashUnit => self.pl[p].trash.iter().copied().filter(|&o| o != src && self.c(o).ty == Ty::Unit).collect(),
            X::BanishTrashPerm => self.pl[p].trash.iter().copied().filter(|&o| o != src && matches!(self.c(o).ty, Ty::Unit | Ty::Gear)).collect(),
            _ => vec![],
        }
    }
    pub fn x_ok(&self, p: P, src: O, via: O, x: X) -> bool {
        match x {
            X::Exh => !self.o(src).exhausted, X::KillMe => self.on_board(src), X::Disempower => self.o(src).emp > 0, X::SpendMyBuff => self.o(src).buffs > 0,
            X::Xp(n) => self.pl[p].xp >= n, X::BanishMe | X::RecycleMe => { let _ = via; true }
            X::KillShown => self.my_units(p).next().is_some(),
            X::ExhLegend => self.pl[p].legends.iter().any(|&l| !self.o(l).exhausted),
            X::Burn(n) => self.pl[p].deck.len() >= n as usize,
            X::Discard(n) | X::RecycleTrash(n) => self.x_from(p, src, x).len() >= n as usize,
            _ => !self.x_from(p, src, x).is_empty(),
        }
    }
    /// Pays a non-resource cost. What was given up is added to `got`.
    pub fn x_pay(&mut self, p: P, src: O, x: X, got: &mut Vec<O>) -> R {
        if !self.x_ok(p, src, src, x) { return Err(Stop::Illegal) }
        match x {
            X::Exh => { self.exhaust(src); return Ok(()) }
            X::KillMe => { self.kill_r(&[src], p as u8)?; return Ok(()) }
            X::Disempower => { self.disempower(src); return Ok(()) }
            X::SpendMyBuff => { self.unbuff(src); return Ok(()) }
            X::Xp(n) => { self.xp(p, -n); return Ok(()) }
            X::KillShown => { let o = self.chain.iter().find(|i| i.src == src).map_or(NO, |i| i.show); self.kill_r(&[o], p as u8)?; got.push(o); return Ok(()) }
            X::BanishMe => { self.banish(src); return Ok(()) }
            X::RecycleMe => { self.recycle(&[src]); return Ok(()) }
            X::ExhLegend => { if let Some(&l) = self.pl[p].legends.iter().find(|&&l| !self.o(l).exhausted) { self.exhaust(l) } return Ok(()) }
            X::Burn(n) => { let v = self.burn(p, n as usize); got.extend(v); return Ok(()) }
            _ => {}
        }
        let (n, say) = match x {
            X::Discard(n) => (n, "Choose a card to discard"), X::RecycleTrash(n) => (n, "Choose cards in your trash to recycle"), X::RecycleTrashUnit => (1, "Choose a unit in your trash to recycle"),
            X::DiscardGear => (1, "Choose a gear to discard"), X::DiscardSpell => (1, "Choose a spell to discard"),
            X::BanishTrashAny | X::BanishTrashPerm | X::BanishTrashUnit => (1, "Choose a card in your trash to banish"),
            X::ExhUnit | X::ExhMighty | X::ExhOther => (1, "Choose a unit to exhaust"), X::ReturnUnit | X::ReturnGear | X::ReturnHere => (1, "Choose what to return to hand"), X::SpendBuff => (1, "Choose a unit whose buff is spent"),
            _ => (1, "Choose what to kill"),
        };
        let from = self.x_from(p, src, x);
        let v = self.pick(p, say, src, &from, n as usize, n as usize)?;
        if v.len() < n as usize { return Err(Stop::Illegal) }
        match x {
            X::Discard(_) | X::DiscardGear | X::DiscardSpell => { for &o in &v { self.discard_card(p, o) } self.emit(Ev::DiscardGroup(p)) }
            X::RecycleTrash(_) | X::RecycleTrashUnit => self.recycle(&v),
            X::BanishTrashAny | X::BanishTrashPerm | X::BanishTrashUnit => for &o in &v { self.banish(o) },
            X::ExhUnit | X::ExhMighty | X::ExhOther => for &o in &v { self.exhaust(o) },
            X::ReturnUnit | X::ReturnGear | X::ReturnHere => for &o in &v { self.to_hand(o) },
            X::SpendBuff => for &o in &v { self.unbuff(o) },
            _ => { self.kill_r(&v, p as u8)?; }
        }
        got.extend(v); Ok(())
    }

    // ---- what can be done now ----
    fn speed(&self, o: O) -> u8 { if self.card_kw(o, Kw::Reaction) > 0 || self.card_kw(o, Kw::QuickDraw) > 0 { 2 } else if self.card_kw(o, Kw::Action) > 0 { 1 } else { 0 } }
    /// The chain item an action would create.
    pub fn item_for(&self, p: P, a: Opt) -> Option<Item> {
        Some(match a {
            Opt::Play(o) => { let c = self.o(o).card; let mut i = Item::new(if card(c).ty == Ty::Spell { IK::Spell } else { IK::Perm }, p, o, c); i.from = self.o(o).zone; i }
            Opt::Hidden(o) => {
                let c = self.o(o).card; let mut i = Item::new(if card(c).ty == Ty::Spell { IK::Spell } else { IK::Perm }, p, o, c);
                i.from = Zone::Facedown; i.alt = Alt::Free; i.hid = match self.loc(o) { Loc::Bf(b) => b, _ => return None }; i
            }
            Opt::Flow(o) => { let c = self.o(o).card; let mut i = Item::new(IK::Spell, p, o, c); i.from = Zone::Trash; i.alt = Alt::For(self.flow_of(p, o)?); i.after = 1; i }
            Opt::FromTrash(o) => { let c = self.o(o).card; let mut i = Item::new(if card(c).ty == Ty::Spell { IK::Spell } else { IK::Perm }, p, o, c); i.from = self.o(o).zone; if let (Zone::Trash, Some((k, f))) = (i.from, card(c).s.trash_play.as_ref()) { if f(self, o) { i.alt = Alt::For(*k) } } i }
            Opt::Act(me, via, ix) => {
                let c = if ix >= KWAB { db().tok.kw } else { self.o(via).card };
                let mut i = Item::new(IK::Act, p, me, c); i.ab = ix % KWAB; i.via = via; i.ep = self.o(me).ep; i.info.loc = self.loc(me); i
            }
            _ => return None,
        })
    }
    /// [Flow] cost of a card in the trash, printed or given.
    pub fn flow_of(&self, p: P, o: O) -> Option<Cost> { self.c(o).flow.or_else(|| if self.pmods.iter().any(|m| m.0 as P == p && m.1 == Pm::GiveFlow(o, self.o(o).ep)) { Some(self.c(o).cost) } else { None }) }
    /// Seraphine's legend and three units can be exhausted for this spell.
    fn can_sing(&self, it: &Item) -> bool { it.kind == IK::Spell && self.pl[it.p].legends.iter().any(|&l| !self.o(l).exhausted && self.c(l).s.flag2 & flag2::SONG != 0) && self.my_units(it.p).filter(|&u| !self.o(u).exhausted).count() >= 3 }
    fn can_start(&self, it: &Item, tm: Timing) -> bool {
        let p = it.p; let c = card(it.card);
        if matches!(it.kind, IK::Spell | IK::Perm) {
            if self.pm(p, |m| *m == Pm::NoCards || (*m == Pm::NoSpells && c.ty == Ty::Spell) || *m == Pm::CantPlayName(it.card)) { return false }
            if c.ty == Ty::Spell && self.my_units(1 - p).any(|u| self.at_bf(u) && self.c(u).s.flag2 & flag2::NAMED_LOCK != 0 && self.o(u).named == it.card) { return false }
            let fast = it.hid < 3 || match tm { Timing::Main => true, Timing::Focus => self.speed(it.src) >= 1 || c.kw[Kw::Ambush as usize] > 0, Timing::Priority => self.speed(it.src) >= 2 || c.kw[Kw::Ambush as usize] > 0 };
            if !fast { return false }
            if c.s.can_play.as_ref().map_or(false, |f| !f(self, it.src)) { return false }
            if it.hid < 3 && self.sources().any(|s| self.c(s).s.flag2 & flag2::NO_REVEAL != 0 && self.ctrl(s) != p && self.loc(s) == Loc::Bf(it.hid)) { return false }
            if it.kind == IK::Perm && self.places(it, tm).is_empty() { return false }
            for e in &c.s.extra { if !e.optional && e.cond.as_ref().map_or(true, |f| f(self, it.src)) && !e.x.iter().all(|&x| self.x_ok(p, it.src, it.src, x)) { return false } }
            if it.kind == IK::Spell && !(if c.s.modes.is_empty() { self.has_targets(it, &c.s.tg) || self.paid_up(it).map_or(false, |j| self.has_targets(&j, &c.s.tg)) } else { c.s.modes.iter().any(|m| m.cond.as_ref().map_or(true, |f| f(self, it.src)) && self.has_targets(it, &m.tg)) }) { return false }
        } else {
            let a = self.ab_of(it);
            if let Some(f) = &a.cond { if !f(self, it.src) { return false } }
            if a.once && self.o(it.via).mem & (1 << it.ab) != 0 { return false }
            if !a.x.iter().all(|&x| self.x_ok(p, it.src, it.via, x)) { return false }
            if !(if a.modes.is_empty() { self.has_targets(it, &a.tg) } else { a.modes.iter().enumerate().any(|(k, m)| !(a.modes_once && self.o(it.via).mem & (1 << (16 + k)) != 0) && m.cond.as_ref().map_or(true, |f| f(self, it.src)) && self.has_targets(it, &m.tg)) }) { return false }
        }
        let mut k = self.total(it);
        // a mode of paying less can make an otherwise too expensive card playable
        if self.can_pay(p, &k, self.purpose(it)) { return true }
        if self.can_sing(it) { let mut j = it.clone(); j.disc = true; if self.can_pay(p, &self.total(&j), self.purpose(it)) { return true } }
        for (n, e) in self.extras(it).iter().enumerate() {
            if e.optional && e.x.contains(&X::KillShown) { for o in self.my_units(p) { let mut j = it.clone(); j.paid |= 1 << n; j.show = o; if self.can_pay(p, &self.total(&j), self.purpose(it)) { return true } } }
            if !e.optional || !(e.free || e.less != Cost::default()) || e.cond.as_ref().map_or(false, |f| !f(self, it.src)) || !e.x.iter().all(|&x| self.x_ok(p, it.src, it.src, x)) { continue }
            let mut j = it.clone(); j.paid |= 1 << n; if e.many { j.npaid = e.x.iter().map(|&x| self.x_from(p, it.src, x).len()).min().unwrap_or(1).min(9) as u8 }
            k = self.total(&j); if self.can_pay(p, &k, self.purpose(it)) { return true }
        }
        // and so can choosing the right unit
        let tg: &[Tg] = if it.kind == IK::Spell { &c.s.tg } else if it.kind == IK::Act { &self.ab_of(it).tg } else { &[] };
        if let Some(t) = tg.first() { if matches!(t.k, TK::Unit | TK::Trash) { for x in self.candidates(it, t) { if self.ctrl(x) == p { let mut j = it.clone(); j.t.push(Tgt { o: x, ep: 0, slot: 0, at: Loc::None }); if self.can_pay(p, &self.total(&j), self.purpose(it)) { return true } } } } }
        false
    }
    /// The item with every optional cost it could pay, or None if there is none.
    fn paid_up(&self, it: &Item) -> Option<Item> {
        let mut j = it.clone(); for (k, e) in self.extras(it).iter().enumerate() { if e.optional && !e.many && e.cond.as_ref().map_or(true, |f| f(self, it.src)) && e.x.iter().all(|&x| self.x_ok(it.p, it.src, it.src, x)) { j.paid |= 1 << k } }
        if j.paid == it.paid || !self.can_pay(it.p, &self.total(&j), self.purpose(&j)) { None } else { Some(j) }
    }
    /// What opponents must pay to move `n` units there at the same time.
    pub fn move_tax(&self, p: P, to: Loc, n: i16) -> Cost {
        let mut c = Cost::default(); if !matches!(to, Loc::Bf(_)) { return c }
        for s in self.board.iter().copied() { if self.ctrl(s) != p && self.loc(s) == to && self.o(s).host == NO { if let Some(f) = &self.c(s).s.tax { c.add(&f(n)) } } }
        c
    }
    /// Battlefields where a card can be hidden now.
    fn hide_spots(&self, p: P) -> Vec<u8> {
        (0..self.bfs.len() as u8).filter(|&b| { let f = &self.bfs[b as usize]; f.ctrl as P == p && f.face.len() < 1 + self.flagged(flag::EXTRA_HIDE).filter(|&x| self.loc(x) == Loc::Bf(b) && (self.is_bf(x) || self.ctrl(x) == p)).count() }).collect()
    }
    /// What hiding a card can cost: [A], or nothing once after Guerilla Warfare, or [1] instead with Teemo, Swift Scout.
    pub fn hide_costs(&self, p: P) -> Vec<Cost> {
        if self.pm(p, |m| *m == Pm::FreeHide) { return vec![Cost::default()] }
        let mut v = vec![Cost::pw(0, &[ANY])]; if self.has_flag(p, flag::CHEAP_HIDE) { v.push(Cost { e: 1, ..Cost::default() }) }
        v.retain(|c| self.can_pay(p, c, EFFECT)); v
    }
    /// Activated abilities a player could use, before timing and cost checks.
    fn abilities(&self, p: P, lvl: u8, out: &mut Vec<Opt>) {
        for o in self.sources() {
            let host = self.o(o).host; let c = self.c(o);
            if self.ctrl(o) == p || self.is_bf(o) {
                if self.is_bf(o) && self.ctrl(o) != p && !c.s.abs.iter().any(|a| a.anyone) { continue }
                let me = if host != NO { host } else { o };
                for (ix, a) in c.s.abs.iter().enumerate() {
                    if a.act.map_or(true, |x| x < lvl) || a.trash || a.hand || a.eff != (host != NO) { continue }
                    if let Some(f) = &a.granted { for t in self.board.iter().copied().chain(self.pl[p].legends.iter().copied()) { if self.ctrl(t) == p && f(self, o, t) { out.push(Opt::Act(t, o, ix as u8)) } } continue }
                    out.push(Opt::Act(me, o, ix as u8));
                }
                if host == NO && self.on_board(o) {
                    if c.equip.is_some() && lvl == 0 && !self.is_unit(o) { out.push(Opt::Act(o, o, KWAB + KW_EQUIP)) }
                    if c.empower.is_some() && lvl == 0 { out.push(Opt::Act(o, o, KWAB + KW_EMPOWER)) }
                }
                if c.empower.is_some() && lvl == 0 && self.o(o).zone == Zone::Legend { out.push(Opt::Act(o, o, KWAB + KW_EMPOWER)) }
            }
        }
        for m in &self.mods { if let M::Ab(c, ix) = m.m { if self.on_board(m.o) && self.o(m.o).ep == m.ep && self.ctrl(m.o) == p && self.real(m.src) && self.o(m.src).card == c && card(c).s.abs[ix as usize].act.map_or(false, |x| x >= lvl) { let o = Opt::Act(m.o, m.src, ix); if !out.contains(&o) { out.push(o) } } } }
        for h in self.my_units(p) { if self.c(h).s.flag2 & flag2::ALL_EXH != 0 {
            for o in self.sources() { if o != h && self.ctrl(o) == p && !self.is_bf(o) { for (ix, a) in self.c(o).s.abs.iter().enumerate() { if a.act.map_or(false, |x| x >= lvl) && !a.trash && !a.hand && !a.eff && a.granted.is_none() && a.x.contains(&X::Exh) { out.push(Opt::Act(h, o, ix as u8)) } } } }
        } }
        for (v, hand) in [(&self.pl[p].trash, false), (&self.pl[p].hand, true)] { for &o in v { for (ix, a) in self.c(o).s.abs.iter().enumerate() { if a.act.map_or(false, |x| x >= lvl) && (if hand { a.hand } else { a.trash }) { out.push(Opt::Act(o, o, ix as u8)) } } } }
    }
    pub fn actions(&self, p: P, tm: Timing) -> Vec<Opt> { self.frozen(|g| g.actions1(p, tm)) }
    fn actions1(&self, p: P, tm: Timing) -> Vec<Opt> {
        let mut v: Vec<Opt> = vec![]; let me = &self.pl[p];
        let lvl = match tm { Timing::Main => 0, Timing::Focus => 1, Timing::Priority => 2 };
        for &o in me.hand.iter().chain(me.champ.iter()) { v.push(Opt::Play(o)) }
        for b in &self.bfs { for &o in &b.face { if self.o(o).ctrl as P == p && self.o(o).hid_turn < self.turn { v.push(Opt::Hidden(o)) } } }
        let all = self.has_flag(p, flag::PLAY_TRASH);
        for &o in &me.trash { if self.flow_of(p, o).is_some() { v.push(Opt::Flow(o)) } if all || self.c(o).s.trash_play.as_ref().map_or(false, |x| (x.1)(self, o)) { v.push(Opt::FromTrash(o)) } }
        for m in &self.pmods { if let (Pm::PlayBanished(o, ep), true) = (m.1, m.0 as P == p) { if self.o(o).zone == Zone::Banish && self.o(o).ep == ep { v.push(Opt::FromTrash(o)) } } }
        self.abilities(p, lvl, &mut v);
        v.retain(|&a| self.item_for(p, a).map_or(false, |i| self.can_start(&i, tm)));
        if tm == Timing::Main {
            for u in self.my_units(p) { if !self.o(u).exhausted { for l in self.move_dests(u) { v.push(Opt::Move(u, l)) } } }
            let spots = self.hide_spots(p);
            let hide = if spots.is_empty() { vec![] } else { self.hide_costs(p) };
            if !spots.is_empty() { for &o in me.hand.iter().chain(me.champ.iter()) { if self.card_kw(o, Kw::Hidden) > 0 && !hide.is_empty() { for &b in &spots { v.push(Opt::Hide(o, b)) } } } }
        }
        if !v.is_empty() {
            // manual rune use: one entry per domain and state is enough
            let mut seen: Vec<(u16, bool, bool)> = vec![];
            for &o in &me.runes { let k = self.o(o); for rec in [false, true] { if rec || !k.exhausted { let key = (k.card, k.exhausted, rec); if !seen.contains(&key) { seen.push(key); v.push(if rec { Opt::RuneRec(o) } else { Opt::RuneExh(o) }) } } } }
        }
        v
    }
    /// Standard move destinations.
    pub fn move_dests(&self, u: O) -> Vec<Loc> {
        let p = self.ctrl(u); let from = self.loc(u);
        let mut v = vec![];
        for l in self.all_bfs().into_iter().chain([self.home(u)]) {
            if l == from || !self.can_move(u, l, p) { continue }
            if matches!((from, l), (Loc::Bf(_), Loc::Bf(_))) && self.kw(u, Kw::Ganking) == 0 && !self.flagged(flag::ANY_MOVE_HERE).any(|b| self.loc(b) == l) { continue }
            let tax = self.move_tax(p, l, 1); if !tax.zero() && !self.can_pay(p, &tax, EFFECT) { continue }
            v.push(l);
        }
        v
    }

    // ---- doing it ----
    pub fn do_action(&mut self, p: P, a: Opt, tm: Timing) -> R {
        match a {
            Opt::RuneExh(o) => { self.om(o).exhausted = true; self.note("rune", p, o, |n| n.s = "exhaust"); self.add_pool(p, &Cost::e(1), 0); Ok(()) }
            Opt::RuneRec(o) => { let d = self.c(o).dom; self.note("rune", p, o, |n| n.s = "recycle"); self.recycle(&[o]); self.add_pool(p, &Cost::pw(0, &[d]), 0); Ok(()) }
            Opt::Hide(o, b) => {
                let mut v = self.hide_costs(p); let c = if v.len() > 1 && !self.yes(p, "Recycle a rune to hide this? Otherwise pay 1 energy.", o)? { v.remove(1) } else if v.is_empty() { return Err(Stop::Illegal) } else { v.remove(0) }; self.take_pm(p, |m| *m == Pm::FreeHide); self.pay(p, &c, EFFECT, &[])?;
                self.to_zone(o, Zone::Facedown, true); let t = self.turn; let x = self.om(o); x.loc = Loc::Bf(b); x.hid_turn = t; x.ctrl = p as u8; self.bfs[b as usize].face.push(o);
                self.note("hide", p, o, |n| n.lt = Loc::Bf(b)); self.emit(Ev::Hide { o, p, bf: b }); Ok(())
            }
            Opt::Move(u, to) => {
                let mut v = vec![u];
                loop {
                    let c: Vec<O> = self.my_units(p).filter(|&x| !v.contains(&x) && !self.o(x).exhausted && self.move_dests(x).contains(&to)).filter(|_| self.can_pay(p, &self.move_tax(p, to, v.len() as i16 + 1), EFFECT)).collect();
                    if c.is_empty() { break }
                    let mut o: Vec<Opt> = vec![Opt::Done]; o.extend(c.iter().map(|&x| Opt::Pick(x)));
                    let k = self.ask_full(p, Dk::MoveMore, "Move more units along?", u, o, v.clone(), 0, 99)?;
                    if k == 0 { break } v.push(c[k - 1]);
                }
                let tax = self.move_tax(p, to, v.len() as i16); if !tax.zero() { self.pay(p, &tax, EFFECT, &v)? }
                for &x in &v { self.exhaust(x) }
                if v.len() > 1 { self.emit(Ev::ExhGroup(p, v.len() as u8)) }
                for &x in &v { self.mv(x, to, p); }
                Ok(())
            }
            _ => {
                let mut it = self.item_for(p, a).ok_or(Stop::Illegal)?;
                if matches!(it.kind, IK::Spell | IK::Perm) { self.to_zone(it.src, Zone::Chain, true); self.om(it.src).ctrl = p as u8; it.ep = self.o(it.src).ep }
                let empty = self.chain.is_empty();
                self.push(it);
                if empty { self.chain_trig = false }
                let k = self.chain.len() - 1;
                self.finalize(k, tm)
            }
        }
    }

    /// Steps 2 to 6 of playing a card or ability (355-359).
    pub fn finalize(&mut self, ix: usize, tm: Timing) -> R {
        let (p, src, kind, cid) = { let i = &self.chain[ix]; (i.p, i.src, i.kind, i.card) };
        let c = card(cid); let play = matches!(kind, IK::Spell | IK::Perm);
        let mut xs: Vec<X> = vec![];
        let (tg, modes, nmodes): (&'static [Tg], &'static [Mode], u8) = if kind == IK::Spell { (&c.s.tg, &c.s.modes, c.s.nmodes) } else if kind == IK::Perm { (&[], &[], 0) } else { let a = self.ab_of(&self.chain[ix]); (&a.tg, &a.modes, 1) };
        if play {
            if self.pm(p, |m| *m == Pm::NoCards) { return Err(Stop::Illegal) }
            if c.cost.e < 0 { let max = self.pl[p].runes.iter().filter(|&&r| !self.o(r).exhausted).count() as i16 + self.pl[p].pool.iter().map(|q| q.e).sum::<i16>(); let n = self.number(p, "Choose X", src, 0, max)?; self.chain[ix].x = n }
            if let Some(f) = &c.s.show {
                let it = self.chain[ix].clone();
                let v: Vec<O> = self.pl[p].hand.iter().copied().chain(self.my_units(p)).chain(self.gears().filter(|&g| self.ctrl(g) == p)).filter(|&o| o != src && f(self, &it, o)).collect();
                if !v.is_empty() { if let Some(o) = self.pick_may(p, "Show Off: reveal or pick a card?", src, &v)? { if self.o(o).zone == Zone::Hand { self.show_cards(p, &[o]) } let m = self.might(o); self.chain[ix].show = o; self.chain[ix].show_m = m } }
            }
            for (k, e) in c.s.extra.iter().enumerate() {
                if e.cond.as_ref().map_or(false, |f| !f(self, src)) { continue }
                if e.x.contains(&X::KillShown) {
                    let (now, mut v) = (self.chain[ix].clone(), vec![]);
                    for o in self.my_units(p) { let mut j = now.clone(); j.paid |= 1 << k; j.show = o; if self.can_pay(p, &self.total(&j), self.purpose(&j)) { v.push(o) } }
                    let min = if self.can_pay(p, &self.total(&now), self.purpose(&now)) { 0 } else { 1 };
                    if let Some(o) = self.pick(p, e.text, src, &v, min, 1)?.pop() { self.chain[ix].paid |= 1 << k; self.chain[ix].show = o; xs.extend(&e.x) }
                    continue;
                }
                if !e.optional { self.chain[ix].paid |= 1 << k; xs.extend(&e.x); continue }
                let ok = |g: &G, n: u8| -> bool {
                    let mut j = g.chain[ix].clone(); j.paid |= 1 << k; if e.many { j.npaid = n }
                    e.x.iter().all(|&x| if e.many { g.x_from(p, src, x).len() >= n as usize || matches!(x, X::Xp(m) if g.pl[p].xp >= m * n as i16) } else { g.x_ok(p, src, src, x) }) && g.can_pay(p, &g.total(&j), g.purpose(&j))
                };
                if e.many {
                    let hi = (1..=9).rev().find(|&n| ok(self, n)).unwrap_or(0);
                    if hi > 0 { let n = self.number(p, e.text, src, 0, hi as i16)?; if n > 0 { self.chain[ix].paid |= 1 << k; self.chain[ix].npaid = n as u8; for _ in 0..n { xs.extend(&e.x) } } }
                } else if ok(self, 1) {
                    let must = (!self.can_pay(p, &self.total(&self.chain[ix]), self.purpose(&self.chain[ix])) && (e.free || e.less != Cost::default())) || {
                        let j = self.chain[ix].clone(); let mut q = j.clone(); q.paid |= 1 << k; kind == IK::Spell && c.s.modes.is_empty() && !self.has_targets(&j, tg) && self.has_targets(&q, tg) };
                    if must || self.ask(p, Dk::PayOptional, e.text, src, vec![Opt::Yes, Opt::No])? == 0 { self.chain[ix].paid |= 1 << k; xs.extend(&e.x) }
                }
            }
            if c.ty == Ty::Unit {
                if self.card_kw(src, Kw::Accelerate) > 0 || self.pm(p, |m| *m == Pm::NextUnitAccel) || self.grants_accel(p, src) {
                    let mut j = self.chain[ix].clone(); j.ready = true;
                    if self.can_pay(p, &self.total(&j), self.purpose(&j)) && self.ask(p, Dk::PayOptional, "Accelerate: pay more to enter ready?", src, vec![Opt::Yes, Opt::No])? == 0 { self.chain[ix].ready = true }
                }
            }
            if self.can_sing(&self.chain[ix]) && self.total(&self.chain[ix]).e > 0 {
                let now = self.chain[ix].clone(); let mut j = now.clone(); j.disc = true;
                if self.can_pay(p, &self.total(&j), self.purpose(&j)) && (!self.can_pay(p, &self.total(&now), self.purpose(&now)) || self.ask(p, Dk::PayOptional, "Exhaust Seraphine and three units to pay 2 less?", src, vec![Opt::Yes, Opt::No])? == 0) { self.chain[ix].disc = true }
            }
            if kind == IK::Spell {
                let mut r: Vec<(Cost, &[X])> = vec![];
                if c.repeat.is_some() || !c.s.repeat_x.is_empty() { r.push((c.repeat.unwrap_or_default(), &c.s.repeat_x)) }
                for k in &c.s.reps { r.push((*k, &[])) }
                while self.take_rep(p) { r.push((c.cost, &[])) }
                let it = self.chain[ix].clone();
                for s in self.sources() { if let Some(f) = &self.c(s).s.gives_rep { if let Some(k) = f(self, s, &it) { r.push((k, &[])) } } }
                for (k, x) in r {
                    if !x.iter().all(|&x| self.x_ok(p, src, src, x)) { continue }
                    let mut j = self.chain[ix].clone(); j.reps += 1; j.rpaid.push(k);
                    if self.can_pay(p, &self.total(&j), self.purpose(&j)) && self.ask(p, Dk::PayOptional, "Repeat: pay to do this once more?", src, vec![Opt::Yes, Opt::No])? == 0 { self.chain[ix].reps += 1; self.chain[ix].rpaid.push(k); xs.extend(x) }
                }
            }
            if c.s.flag2 & flag2::BARON != 0 && !self.bfs.iter().any(|b| self.o(b.o).card == db().tok.baron) {
                let l = self.add_bf(db().tok.baron, p); self.chain[ix].pit = Some(l);
                // it enters at the Pit wherever it is played, so the place only matters to cards that look at it
                if !self.sources().any(|s| matches!(self.c(s).name.as_str(), "Hunters' Circle" | "Riven, The Exile")) { self.chain[ix].floc = Some(l) }
            }
            if kind == IK::Perm {
                let v = self.places(&self.chain[ix].clone(), tm); if v.is_empty() { return Err(Stop::Illegal) }
                // some places cost more (Dragon Roost)
                let v: Vec<Loc> = v.into_iter().filter(|&l| { let mut j = self.chain[ix].clone(); j.loc = l; self.can_pay(p, &self.total(&j), self.purpose(&j)) }).collect(); if v.is_empty() { return Err(Stop::Illegal) }
                let l = self.pick_loc(p, "Choose where to play it", src, v)?; self.chain[ix].loc = l;
            }
        } else {
            let a = self.ab_of(&self.chain[ix]); let it = self.chain[ix].clone();
            if kind == IK::Trig {
                let key = if self.real(it.via) { it.via } else { src };
                if a.once && self.o(key).mem & (1 << it.ab) != 0 { self.drop_pending(ix); return Ok(()) }
                if let Some(f) = &a.ok { if !f(self, &it) { self.drop_pending(ix); return Ok(()) } }
                if !self.has_targets(&it, tg) { self.drop_pending(ix); return Ok(()) }
                let payable = self.can_pay(p, &self.total(&it), self.purpose(&it)) && a.x.iter().all(|&x| self.x_ok(p, src, it.via, x));
                if !payable { self.drop_pending(ix); return Ok(()) }
                if a.may && self.ask(p, Dk::YesNo, if a.text.is_empty() { "Use this ability?" } else { a.text }, src, vec![Opt::Yes, Opt::No])? == 1 { self.drop_pending(ix); return Ok(()) }
            }
            xs.extend(&a.x);
        }
        for rep in 0..self.chain[ix].reps as u16 {
            if modes.is_empty() { self.choose_targets(ix, tg, rep * 100)?; continue }
            let mut chosen: Vec<u8> = vec![]; let n = if nmodes >= 90 { nmodes - 90 } else { nmodes };
            while chosen.len() < n as usize {
                let it = self.chain[ix].clone(); let once = !play && self.ab_of(&it).modes_once;
                let v: Vec<u8> = (0..modes.len() as u8).filter(|&k| !chosen.contains(&k) && !(play && c.s.flag2 & flag2::UNIQUE_MODES != 0 && it.modes.contains(&k)) && !(once && self.o(it.via).mem & (1 << (16 + k)) != 0) && modes[k as usize].cond.as_ref().map_or(true, |f| f(self, src)) && self.has_targets(&it, &modes[k as usize].tg)).collect();
                if v.is_empty() { if chosen.is_empty() { return Err(Stop::Illegal) } break }
                let mut o: Vec<Opt> = v.iter().map(|&k| Opt::Text(modes[k as usize].text)).collect(); if nmodes >= 90 && !chosen.is_empty() { o.push(Opt::Done) }
                let k = self.ask(p, Dk::Mode, "Choose one", src, o)?; if k >= v.len() { break }
                let m = v[k]; chosen.push(m);
                if once { let via = it.via; self.om(via).mem |= 1 << (16 + m) }
                self.chain[ix].modes.push(m);
                self.choose_targets(ix, &modes[m as usize].tg, rep * 100 + 10 * (m as u16 + 1))?;
            }
        }
        // pay
        let it = self.chain[ix].clone(); let id = it.id; let k = self.total(&it);
        let spare: Vec<O> = if xs.contains(&X::Exh) || xs.contains(&X::KillMe) { vec![src] } else { vec![] };
        self.pay(p, &k, self.purpose(&it), &spare)?;
        if it.disc {
            let u: Vec<O> = self.my_units(p).filter(|&o| !self.o(o).exhausted).collect(); let v = self.pick(p, "Choose three units to exhaust", src, &u, 3, 3)?; if v.len() < 3 { return Err(Stop::Illegal) }
            if let Some(l) = self.pl[p].legends.iter().copied().find(|&l| !self.o(l).exhausted && self.c(l).s.flag2 & flag2::SONG != 0) { self.exhaust(l) } for &o in &v { self.exhaust(o) } self.emit(Ev::ExhGroup(p, 3));
        }
        let mut got = vec![]; for x in xs { self.x_pay(p, src, x, &mut got)? }
        let Some(ix) = self.chain.iter().position(|i| i.id == id) else { return Ok(()) };
        {
            let i = &mut self.chain[ix]; i.spent_e = k.e; i.spent_p = k.n; i.pending = false; i.given = got;
        }
        if kind == IK::Spell && k.e >= 4 { self.pl[p].big_spell = true }
        if k.e >= 7 || k.n >= 3 { self.pl[p].spent_big = true }
        let mut chosen: Vec<O> = it.t.iter().filter(|t| t.slot != OLD && self.real(t.o) && self.on_board(t.o)).map(|t| t.o).collect(); chosen.dedup();
        if !it.t.is_empty() { let l: Vec<O> = it.t.iter().map(|t| t.o).collect(); self.note("target", p, src, |n| n.list = l) }
        if kind == IK::Act {
            if self.real(src) && self.is_gear(src) { self.pl[p].gear_abs += 1 }
            let a = self.ab_of(&it); if a.once { let v = it.via; self.om(v).mem |= 1 << it.ab }
            self.note("ability", p, src, |n| n.card = self_card(it.card, src));
            if a.add.is_some() {
                // Add abilities resolve at once (337.2)
                self.emit(Ev::Used { o: src, p, e: k.e, act: true });
                if let Some(k) = self.chain.iter().position(|i| i.id == it.id) { self.chain.remove(k); } if let Some(f) = &a.run { f(self, &it)? }
                self.dirty = true; return Ok(());
            }
        }
        if kind == IK::Trig { self.note("ability", p, src, |n| n.m = 1); if self.ab_of(&it).once { let key = if self.real(it.via) { it.via } else { src }; self.om(key).mem |= 1 << it.ab } }
        if kind == IK::Spell { while let Some(Pm::BonusNext(n)) = self.take_pm(p, |m| matches!(m, Pm::BonusNext(_))) { self.chain[ix].kx += n } }
        for o in chosen { if self.ctrl(o) != p { self.pl[p].chosen_enemy += 1 } self.emit(Ev::Choose { o, p, spell: kind == IK::Spell }) }
        if play {
            self.pl[p].played += 1; self.pl[p].played_kinds |= match c.ty { Ty::Unit => 1 + 2 * c.dual() as u8, Ty::Gear => 2, _ => 4 }; self.chain[ix].nth = self.pl[p].played;
            if c.gear() { for u in self.my_units(p).filter(|&u| self.at_bf(u) && self.c(u).s.flag2 & flag2::GEAR_LESS != 0).collect::<Vec<_>>() { self.om(u).mem |= 1 << 24 } }
            if c.dual() { self.pl[p].gear_played += 1 }
            match c.ty { Ty::Spell => self.pl[p].played_spells += 1, Ty::Gear => { self.pl[p].gear_played += 1; if c.tag("Equipment") { self.pl[p].equip_played = true } } _ => {} }
            self.use_next(p, c.ty);
            if c.ty == Ty::Gear && it.from == Zone::Hand { self.take_pm(p, |m| matches!(m, Pm::GearFree(n) if c.cost.e <= *n)); }
            let t = self.turn; let x = self.om(src); x.since = t; x.by = 1;
            let (from, lt) = (it.from, it.loc);
            self.note("play", p, src, |n| { n.from = from; n.lt = lt });
            if let Some(f) = &c.s.as_play { let i = self.chain[ix].clone(); f(self, &i)? }
            if kind == IK::Perm { self.enter(ix)?; }
        }
        self.passes = 0; self.dirty = true;
        if let Some(t) = self.chain.iter().rev().find(|i| !i.pending) { self.prio = t.p }
        Ok(())
    }
    /// A permanent leaves the chain and enters the board.
    fn enter(&mut self, ix: usize) -> R {
        let it = self.chain[ix].clone(); let (o, p) = (it.src, it.p); let c = card(it.card);
        let unit = c.ty == Ty::Unit;
        let rdy = !unit || it.ready || it.after & 2 != 0 || self.enters_ready(p, o, it.loc) || c.s.self_ready.as_ref().map_or(false, |f| f(self, o, &it)) || self.take_pm(p, |m| unit && *m == Pm::NextUnitReady).is_some();
        let mut it = it; if let Some(l) = it.pit { it.loc = l }
        let x = self.om(o); x.zone = Zone::Board; x.loc = it.loc; x.exhausted = !rdy || c.s.flag2 & flag2::ENTERS_EXHAUSTED != 0; x.was = if it.hid < 3 { it.hid + 1 } else { 0 };
        self.board.push(o);
        if let Loc::Bf(b) = it.loc { if true { self.pl[p].to_bf = true; if unit { self.bfs[b as usize].units[p] += 1 } } self.bfs[b as usize].played[p] += 1; }
        self.contest(o); self.dirty = true;
        if unit {
            self.pl[p].units_played += 1; if self.take_pm(p, |m| *m == Pm::NextUnitDies).is_some() { self.add_mod(o, M::EndKill, Dur::Turn) }
            if self.take_pm(p, |m| *m == Pm::NextUnitBuff).is_some() { self.buff(o); }
            self.take_pm(p, |m| *m == Pm::NextUnitAnywhere); self.take_pm(p, |m| *m == Pm::NextUnitAccel);
        }
        self.entered.push((o, it.clone()));
        self.emit(Ev::Play { o, p, from: it.from, e: it.spent_e, pw: it.spent_p, tok: false, nth: it.nth });
        if let Some(k) = self.chain.iter().position(|i| i.id == it.id) { self.chain.remove(k); }
        self.chain_closed(); Ok(())
    }
    /// How a permanent was played (optional costs, Show Off), for its own "when you play me".
    pub fn how(&self, o: O) -> Option<&Item> { self.entered.iter().rev().find(|e| e.0 == o && self.o(o).ep == e.1.ep).map(|e| &e.1) }
    fn use_next(&mut self, p: P, ty: Ty) {
        self.take_pm(p, |m| matches!(m, Pm::NextCardLess(..)));
        if ty == Ty::Spell { self.take_pm(p, |m| matches!(m, Pm::NextSpellLess(_))); }
        if ty == Ty::Unit { self.take_pm(p, |m| matches!(m, Pm::NextUnitLess(..))); }
    }
    fn take_rep(&mut self, p: P) -> bool { self.take_pm(p, |m| *m == Pm::RepeatNext).is_some() }
    fn grants_accel(&self, p: P, o: O) -> bool { self.sources().any(|s| self.ctrl(s) == p && self.c(s).s.gives_accel.as_ref().map_or(false, |f| f(self, s, o))) }

    /// Called whenever an item leaves the chain.
    pub fn chain_closed(&mut self) {
        self.dirty = true;
        if self.chain.is_empty() {
            if let Some(s) = &mut self.show { if s.step == 0 && !self.chain_trig { s.focus = 1 - s.focus } }
        } else if let Some(t) = self.chain.iter().rev().find(|i| !i.pending) { self.prio = t.p }
        self.passes = 0;
    }
    /// Resolves the newest item.
    pub fn resolve(&mut self) -> R {
        let ix = self.chain.len() - 1; let mut it = self.chain[ix].clone(); let c = card(it.card);
        self.res = it.id; self.n0("resolve", it.p, it.src);
        let (tg, modes, run): (&'static [Tg], &'static [Mode], Option<&'static Run>) = if it.kind == IK::Spell { (&c.s.tg, &c.s.modes, c.s.run.as_ref()) } else { let a = self.ab_of(&it); (&a.tg, &a.modes, a.run.as_ref()) };
        // targets that became illegal are skipped (359.3.e)
        let n0 = it.t.len();
        let keep: Vec<Tgt> = it.t.iter().copied().filter(|t| {
            if t.slot == OLD { return !self.real(t.o) || self.o(t.o).ep == t.ep }
            let b = t.slot % 100; let list = if b >= 10 { &modes[b as usize / 10 - 1].tg[..] } else { tg };
            let Some(f) = list.get(b as usize % 10) else { return false };
            if self.real(t.o) && self.o(t.o).ep != t.ep { return false }
            if t.o >= CHAIN0 && t.o < PLAYER0 && self.chain_by(t.o).is_none() { return false }
            if matches!(f.k, TK::Dest) { return true }
            if f.stay && self.loc(t.o) != t.at { return false }
            let loc = local_item(&it, t.slot / 100 * 100 + b / 10 * 10);
            // a target is only compared with the others, not with itself
            let mut l2 = loc.clone(); l2.t.retain(|x| x.o != t.o && !f.stay);
            self.target_ok(&l2, f, t.o)
        }).collect();
        it.t = keep;
        // "total Might N or less" is checked for the whole group: if it grew, its controller keeps some of them
        for (k, f) in tg.iter().enumerate().filter(|x| x.1.total > 0) {
            for rep in 0..it.reps as u16 {
                let slot = rep * 100 + k as u16; let all: Vec<O> = it.t.iter().filter(|t| t.slot == slot).map(|t| t.o).collect();
                if all.iter().map(|&o| self.might(o)).sum::<i16>() <= f.total { continue }
                let mut kept: Vec<O> = vec![];
                loop {
                    let s: i16 = kept.iter().map(|&o| self.might(o)).sum();
                    let c: Vec<O> = all.iter().copied().filter(|o| !kept.contains(o) && s + self.might(*o) <= f.total).collect(); if c.is_empty() { break }
                    let mut opts: Vec<Opt> = c.iter().map(|&o| Opt::Pick(o)).collect(); opts.push(Opt::Done);
                    let a = self.ask_full(it.p, Dk::Target, "Their total Might changed: choose which are still affected", it.src, opts, kept.clone(), 0, all.len() as u8)?;
                    if a == c.len() { break } kept.push(c[a]);
                }
                it.t.retain(|t| t.slot != slot || kept.contains(&t.o));
            }
        }
        it.fizzled = n0 > 0 && it.t.is_empty();
        for rep in 0..it.reps {
            // an earlier repeat can have moved a target to another zone
            if rep > 0 { let gone: Vec<Tgt> = it.t.iter().copied().filter(|t| t.slot != OLD && self.real(t.o) && self.o(t.o).ep != t.ep).collect(); it.t.retain(|t| !gone.iter().any(|x| x.o == t.o)) }
            if modes.is_empty() {
                let mut i = local_item(&it, rep as u16 * 100); i.rep = rep;
                if let Some(f) = run { f(self, &i)? }
            } else {
                let per = it.modes.len() / it.reps.max(1) as usize;
                let mine: Vec<u8> = it.modes[rep as usize * per..(rep as usize + 1) * per].to_vec();
                for m in mine { let mut i = local_item(&it, rep as u16 * 100 + 10 * (m as u16 + 1)); i.rep = rep; i.cm = m; (modes[m as usize].run)(self, &i)? }
            }
            if self.winner.is_some() { return Ok(()) }
        }
        if let Some(k) = self.chain.iter().position(|i| i.id == it.id) {
            let after = self.chain[k].after;
            self.chain.remove(k);
            if it.kind == IK::Spell && self.o(it.src).zone == Zone::Chain && self.o(it.src).ep == it.ep { if after & 1 != 0 || c.s.flag & flag::BANISH_SELF != 0 { self.banish(it.src) } else if after & 4 != 0 { self.recycle(&[it.src]) } else { self.to_trash(it.src) } }
            // "when you play a spell" and "when you use an ability" are met once it resolves (359.3.e.10, 377.2.a, 426.1.b)
            if it.kind == IK::Spell { self.emit(Ev::Play { o: it.src, p: it.p, from: it.from, e: it.spent_e, pw: it.spent_p, tok: false, nth: if it.p == it.by { it.nth } else { 0 } }) }
            if it.kind == IK::Act { self.emit(Ev::Used { o: it.src, p: it.by, e: it.spent_e, act: true }) }
        }
        self.chain_closed(); Ok(())
    }
    /// Counters a chain item.
    pub fn counter(&mut self, o: O) -> bool {
        let Some(k) = self.chain.iter().position(|i| i.id + CHAIN0 == o) else { return false };
        let it = self.chain[k].clone();
        if it.kind == IK::Spell && card(it.card).s.flag & flag::NO_COUNTER != 0 { return false }
        if self.flagged(flag::UNCOUNTERABLE_EMP).any(|m| self.ctrl(m) == it.p && self.o(m).emp > 0) { return false }
        self.chain.remove(k); self.n0("counter", it.p, it.src);
        if it.kind == IK::Spell { if it.after & 1 != 0 { self.banish(it.src) } else { self.to_trash(it.src) } }
        self.dirty = true; true
    }
    /// Takes back a pending item that can't be finalized.
    pub fn drop_pending(&mut self, ix: usize) {
        let it = self.chain.remove(ix);
        if matches!(it.kind, IK::Spell | IK::Perm) && self.o(it.src).zone == Zone::Chain { let z = if matches!(it.from, Zone::Gone | Zone::Chain) { Zone::Trash } else { it.from }; if z == Zone::Facedown { self.to_trash(it.src) } else { self.to_zone(it.src, z, true) } }
        self.chain_closed();
    }
    /// "Choose new targets" for an item on the chain.
    pub fn retarget(&mut self, o: O, p: P) -> R {
        let Some(k) = self.chain.iter().position(|i| i.id + CHAIN0 == o) else { return Ok(()) };
        let it = self.chain[k].clone(); let c = card(it.card);
        let (tg, modes): (&'static [Tg], &'static [Mode]) = if it.kind == IK::Spell { (&c.s.tg, &c.s.modes) } else { let a = self.ab_of(&it); (&a.tg, &a.modes) };
        let back = it.p; self.chain[k].t.clear(); self.chain[k].p = p;
        // its costs are paid already, whatever is chosen now (755)
        self.remake = true; let r = self.retarget1(k, &it, tg, modes); self.remake = false; self.chain[k].p = back; r
    }
    fn retarget1(&mut self, k: usize, it: &Item, tg: &'static [Tg], modes: &'static [Mode]) -> R {
        for rep in 0..it.reps as u16 {
            if modes.is_empty() { match self.choose_targets(k, tg, rep * 100) { Err(Stop::Illegal) => self.chain[k].t = it.t.clone(), r => r? } }
            else { for m in &it.modes { self.choose_targets(k, &modes[*m as usize].tg, rep * 100 + 10 * (*m as u16 + 1))? } }
        }
        Ok(())
    }
}
fn self_card(c: CardId, _o: O) -> CardId { c }
/// Ezreal, Prodigy: an optional cost is [1] or [A] less.
pub fn cheaper(c: &mut Cost) { if c.n > 0 { c.less_pip(ANY); } else { c.less_e(1, 0) } }
/// The item as one instruction sees it: only that instruction's targets, slots counted from 0.
fn local_item(it: &Item, base: u16) -> Item {
    let mut i = it.clone();
    i.t = it.t.iter().filter(|t| t.slot == OLD || (t.slot >= base && t.slot < base + 10)).map(|t| Tgt { slot: if t.slot == OLD { OLD } else { t.slot - base }, ..*t }).collect();
    i
}
impl Plan {
    /// Energy left over when a source adds more than was needed.
    fn spare(&self, g: &G, p: P, c: &Cost) -> i16 {
        let pool: i16 = self.pool.iter().map(|x| x.1).sum(); let runes = self.ex.len() as i16;
        let src: i16 = self.src.iter().map(|s| g.add_of(p, s.1, g.c(s.1).s.abs[s.2 as usize].add.unwrap()).e).sum();
        if self.src.len() == 1 { (pool + runes + src - c.e).max(0) } else { 0 }
    }
}
