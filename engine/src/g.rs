//! Game state and the primitive game actions cards are built from.
use crate::db::*;
use crate::dsl::*;

pub type P = usize;
pub type O = u16;
pub const NO: O = u16::MAX;
/// Bit in `Obj::mem`: conquered this turn.
pub const CONQUERED: u32 = 1 << 27;
/// Was in the combat that is ending.
pub const FOUGHT: u32 = 1 << 26;
/// Targets that aren't cards are encoded in the same id space.
pub const CHAIN0: O = 50000;
pub const PLAYER0: O = 60000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stop { Choice, Illegal, Cancel, Over }
pub type R<T = ()> = Result<T, Stop>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Loc { Base(u8), Bf(u8), None }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zone { Deck, Hand, Trash, Banish, RuneDeck, Champion, Board, Chain, Facedown, Legend, Field, Gone }

#[derive(Clone, Copy, Debug)]
pub struct Obj {
    pub card: CardId, pub print: CardId, pub owner: u8, pub ctrl: u8, pub zone: Zone, pub loc: Loc, pub ep: u16,
    pub exhausted: bool, pub stunned: bool, pub token: bool, pub emp: u8, pub buffs: u8, pub damage: i16,
    pub role: u8, pub was: u8, pub host: O, pub moves: u8, pub mem: u32,
    /// Last damage: bit 0-1 player+1, bit 2 by spell, bit 3 in combat.
    pub dby: u8, pub hurt: bool, pub hid_turn: u16, pub mighty: bool, pub big: bool, pub tagx: u8, pub since: u16, pub by: O,
    /// Turned into a unit by an effect (Orianna).
    pub unit: bool,
    /// Index into `Db::tags` named as this was played.
    pub named: u16,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dur { /// Until this player's next Ending Phase.
    NextEnd(u8), Turn, Combat, Perm, While(O, u16), Next(u8) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum M {
    Might(i16), Base(i16), Kw(Kw, i8), NoMove, Untarget, Save, SaveFury, BanishDead, NoMoveP(u8), Prevent(i16), PreventNext, Double,
    /// Unit gains ability `1` of card `0`.
    Ab(u16, u8), AssaultShield, DieKill, GangplankUsed, BuffMore, /// Dies at end of turn.
    EndKill, /// Is a copy because of `src`; holds the card it was before.
    WasCard(CardId),
}
#[derive(Clone, Copy, Debug)]
pub struct Mod { pub o: O, pub ep: u16, pub m: M, pub d: Dur, pub src: O }

/// Player or global effects with a duration.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pm {
    /// Next unit enters ready / all units enter ready.
    NextUnitReady, UnitsReady, NoCards, NoSpells, PreventSpells, BonusNext(i16), NextSpellLess(i16), NextCardLess(i16, u8), NextUnitLess(i16, u8), NextUnitAnywhere, NextUnitBuff, NextUnitReadyBuff, NextUnitAccel, NextUnitDies,
    RepeatNext, RepeatNextBase, FreeHide, UnitsCostMore, NoSkipDraw, GearFree(i16), PlayRunic(O, u16), BuffsBig, DrawUnits(u8), Look, AccelRepeat, CantPlayName(u16), /// May play this banished card.
    PlayBanished(O, u16), /// This spell in the trash has [Flow] for its own cost.
    GiveFlow(O, u16),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Info { pub o: O, pub ep: u16, pub loc: Loc, pub n: i16, pub x: i16, pub p: u8 }
impl Default for Info { fn default() -> Info { Info { o: NO, ep: 0, loc: Loc::None, n: 0, x: 0, p: 255 } } }
impl Info {
    pub fn at(g: &G, o: O) -> Option<Info> { Some(Info { o, ep: g.o(o).ep, loc: g.loc(o), ..Info::default() }) }
    pub fn dead(g: &G, o: O) -> Option<Info> {
        let alone = !g.units().any(|x| x != o && g.loc(x) == g.loc(o) && g.ctrl(x) == g.ctrl(o) && !g.dying.contains(&x));
        Some(Info { o, ep: g.o(o).ep.wrapping_add(1), loc: g.loc(o), n: if g.is_unit(o) { g.might(o) } else { 0 }, x: alone as i16, p: 255 })
    }
}
/// Context of a trigger check.
pub struct Tc<'a> { pub me: O, pub via: O, pub p: P, pub info: &'a Info }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    Play { o: O, p: P, from: Zone, e: i16, pw: u8, tok: bool, nth: u8 }, Attack(O), Defend(O), Conquer { p: P, bf: u8 }, Hold { p: P, bf: u8 },
    Move { o: O, from: Loc, to: Loc, by: u8 }, Die { o: O, by: u8 }, Begin(P), End(P), Main(P), CombatStart { bf: u8, att: P, def: P }, ShowStart(u8),
    Win { p: P, bf: u8 }, CombatEnd(u8), Ready(O, u8), Exhaust(O), Empower(O, P), Discard { o: O, p: P }, DiscardGroup(P), Stun(O, P), Buff(O, P), Choose { o: O, p: P, spell: bool },
    Mighty(O), Attach { g: O, u: O }, Hide { o: O, p: P, bf: u8 }, RuneRecycled(P), Recycled(P), Xp(P, i16), Leave(O), SpendBuff(P), Banish(O), Damage { o: O, by: u8 },
    Used { o: O, p: P, e: i16, act: bool }, Burned { o: O, p: P }, ToHand { o: O, loc: Loc }, Drew { p: P, n: u8, k: u8 }, Weaken { o: O, by: u8 }, Scored(P), Dies(P), ExhGroup(P, u8), AttackGroup { p: P, bf: u8 },
    /// Might became 10 or more.
    Big(O),
}
macro_rules! evbits { ($($n:ident = $i:expr),*) => { $(pub const $n: u64 = 1 << $i;)* } }
evbits!(E_PLAY = 0, E_ATT = 1, E_DEF = 2, E_CONQ = 3, E_HOLD = 4, E_MOVE = 5, E_DIE = 6, E_BEGIN = 7, E_END = 8, E_MAIN = 9, E_COMBAT = 10, E_SHOW = 11, E_WIN = 12, E_CEND = 13,
    E_READY = 14, E_EXH = 15, E_EMP = 16, E_DISC = 17, E_DISCG = 18, E_STUN = 19, E_BUFF = 20, E_CHOOSE = 21, E_MIGHTY = 22, E_ATTACH = 23, E_HIDE = 24, E_RUNE = 25, E_RECYC = 26,
    E_XP = 27, E_LEAVE = 28, E_SPENDBUFF = 29, E_BANISH = 30, E_DAMAGE = 31, E_USED = 32, E_BURN = 33, E_TOHAND = 34, E_DREW = 35, E_WEAKEN = 36, E_SCORED = 37, E_DIES = 38, E_EXHG = 39, E_ATTG = 40, E_BIG = 41);
impl Ev {
    pub fn bit(&self) -> u64 {
        match self {
            Ev::Big(_) => E_BIG, Ev::Play { .. } => E_PLAY, Ev::Attack(_) => E_ATT, Ev::Defend(_) => E_DEF, Ev::Conquer { .. } => E_CONQ, Ev::Hold { .. } => E_HOLD, Ev::Move { .. } => E_MOVE, Ev::Die { .. } => E_DIE,
            Ev::Begin(_) => E_BEGIN, Ev::End(_) => E_END, Ev::Main(_) => E_MAIN, Ev::CombatStart { .. } => E_COMBAT, Ev::ShowStart(_) => E_SHOW, Ev::Win { .. } => E_WIN, Ev::CombatEnd(_) => E_CEND,
            Ev::Ready(..) => E_READY, Ev::Exhaust(_) => E_EXH, Ev::Empower(..) => E_EMP, Ev::Discard { .. } => E_DISC, Ev::DiscardGroup(_) => E_DISCG, Ev::Stun(..) => E_STUN, Ev::Buff(..) => E_BUFF, Ev::Choose { .. } => E_CHOOSE,
            Ev::Mighty(_) => E_MIGHTY, Ev::Attach { .. } => E_ATTACH, Ev::Hide { .. } => E_HIDE, Ev::RuneRecycled(_) => E_RUNE, Ev::Recycled(_) => E_RECYC, Ev::Xp(..) => E_XP, Ev::Leave(_) => E_LEAVE, Ev::SpendBuff(_) => E_SPENDBUFF,
            Ev::Banish(_) => E_BANISH, Ev::Damage { .. } => E_DAMAGE, Ev::Used { .. } => E_USED, Ev::Burned { .. } => E_BURN, Ev::ToHand { .. } => E_TOHAND, Ev::Drew { .. } => E_DREW, Ev::Weaken { .. } => E_WEAKEN, Ev::Scored(_) => E_SCORED,
            Ev::Dies(_) => E_DIES, Ev::ExhGroup(..) => E_EXHG, Ev::AttackGroup { .. } => E_ATTG,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum IK { Spell, Perm, Act, Trig }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Alt { Normal, Free, FreeEnergy, Less(i16), For(Cost), LessE(i16) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tgt { pub o: O, pub ep: u16, pub slot: u16, /** Where it was when chosen. */ pub at: Loc }

/// Something on the chain.
#[derive(Clone, Debug)]
pub struct Item {
    /// `by` played it, `p` controls it now.
    pub id: u16, pub kind: IK, pub by: P, pub p: P, pub src: O, pub ep: u16, pub via: O, pub card: CardId, pub ab: u8, pub pending: bool,
    pub t: Vec<Tgt>, pub modes: Vec<u8>, pub reps: u8, pub rep: u8, pub cm: u8, pub paid: u8, pub npaid: u8, pub x: i16, pub info: Info,
    pub from: Zone, pub hid: u8, pub loc: Loc, pub alt: Alt, pub pit: Option<Loc>, pub floc: Option<Loc>, pub oloc: Option<Loc>, pub show: O, pub show_m: i16, pub spent_e: i16, pub spent_p: u8,
    /// Seraphine and three units are exhausted to pay 2 less.
    pub disc: bool, pub nth: u8, pub after: u8, pub ready: bool, pub ghost: CardId, pub kx: i16, pub free_reps: u8, pub given: Vec<O>, pub fizzled: bool,
    /// Paid [Repeat] costs.
    pub rpaid: Vec<Cost>,
}
impl Item {
    pub fn new(kind: IK, p: P, src: O, card: CardId) -> Item {
        Item { id: 0, kind, by: p, p, src, ep: 0, via: src, card, ab: 0, pending: true, t: vec![], modes: vec![], reps: 1, rep: 0, cm: 0, paid: 0, npaid: 0, x: 0, info: Info::default(), from: Zone::Hand, hid: 255,
            loc: Loc::None, alt: Alt::Normal, floc: None, pit: None, oloc: None, show: NO, show_m: 0, spent_e: 0, spent_p: 0, disc: false, nth: 0, after: 0, ready: false, ghost: 0, kx: 0, free_reps: 0, given: vec![], fizzled: false, rpaid: vec![] }
    }
    pub fn opp(&self) -> P { 1 - self.p }
    /// Optional additional cost number `k` was paid.
    pub fn paid(&self, k: u8) -> bool { self.paid & (1 << k) != 0 }
}

#[derive(Clone, Debug)]
pub struct Delayed { pub card: CardId, pub ab: u8, pub p: P, pub src: O, pub info: Info, pub t: Vec<O>, pub d: Dur, pub once: bool }

#[derive(Clone, Copy, Debug)]
pub struct Pool { pub e: i16, pub m: u8, pub restr: u8 }

#[derive(Clone, Debug, Default)]
pub struct Player {
    pub deck: Vec<O>, pub hand: Vec<O>, pub trash: Vec<O>, pub banish: Vec<O>, pub rdeck: Vec<O>, pub runes: Vec<O>,
    pub champ: Option<O>, pub legends: Vec<O>, pub extra: Vec<CardId>, pub score: i16, pub xp: i16, pub pool: Vec<Pool>,
    // this turn
    pub played: u8, pub played_spells: u8, pub played_kinds: u8, pub discarded: u8, pub drawn: u8, pub chosen_enemy: u8, pub moved: u8, pub gained_xp: bool, pub spent_big: bool, pub big_spell: bool, pub spent_power: u8, pub conq: u8, pub held: u8, pub died: u8, pub died_begin: bool, pub turns: u8, pub gear_played: u8, pub gear_abs: u8, pub units_played: u8, pub equip_played: bool, pub to_bf: bool, pub units_died_enemy: u8,
}

#[derive(Clone, Debug)]
pub struct Bf { pub o: O, pub ctrl: u8, pub cont: u8, pub face: Vec<O>, pub scored: [bool; 2], pub under: Vec<O>, pub conq_turn: [bool; 2], pub played: [u8; 2], pub units: [u8; 2], pub died: [u8; 2], pub mem: u32 }

#[derive(Clone, Copy, Debug)]
pub struct Show { pub bf: u8, pub combat: bool, pub focus: P, pub passes: u8, pub att: P, pub step: u8, pub recalled: bool }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ph { Setup, Mulligan(u8), Awaken, Begin, Score, Channel, Draw, MainStart, Main, End, Expire, Over }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dk { Main, Priority, Focus, Mulligan, MoveMore, Target, Location, Mode, PayOptional, YesNo, Damage, Order, Number, ChooseCard, Battlefield, Player, Name }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Opt {
    Pass, EndTurn, Play(O), Hidden(O), Flow(O), FromTrash(O), Hide(O, u8), Move(O, Loc), Act(O, O, u8), RuneExh(O), RuneRec(O), Pick(O), At(Loc), Yes, No, Done, Cancel, Num(i16), Mode(u8), Card(CardId), Tag(u16), Kind(u8), Player(u8), Text(&'static str),
}
#[derive(Clone, Debug)]
pub struct Dec { pub p: P, pub kind: Dk, pub prompt: &'static str, pub src: O, pub opts: Vec<Opt>, pub picked: Vec<O>, pub min: u8, pub max: u8, pub legal: Vec<u16> }

/// Notification for the screen and the log.
#[derive(Clone, Debug)]
pub struct Note { pub ty: &'static str, pub p: u8, pub o: O, pub a: O, pub n: i16, pub m: i16, pub from: Zone, pub to: Zone, pub lf: Loc, pub lt: Loc, pub s: &'static str, pub list: Vec<O>, pub card: CardId }

#[derive(Clone, Copy, Default)]
pub struct Ch { pub might: i16, pub kw: [i8; NKW], pub fl: u32 }
pub mod chf {
    pub const UNTARGET: u32 = 1; // can't be chosen by enemy spells and abilities
    pub const NO_COMBAT_DMG: u32 = 2;
    pub const NO_MOVE: u32 = 4;
    pub const NO_BASE: u32 = 8;
    pub const NO_DAMAGE: u32 = 16;
    pub const NO_READY: u32 = 32;
    pub const NO_ENEMY_MOVE: u32 = 64;
    pub const MECH: u32 = 128;
    pub const PREVENT_ENEMY: u32 = 256;
    pub const IGNORE_TANK: u32 = 512;
    pub const DOUBLE_GEAR: u32 = 1024;
    pub const HOLD_CONQ: u32 = 2048; // hold effects are conquer effects and the other way round
}

#[derive(Clone)]
pub struct G {
    pub objs: Vec<Obj>, pub pl: [Player; 2], pub board: Vec<O>, pub bfs: Vec<Bf>, pub mods: Vec<Mod>, pub pmods: Vec<(u8, Pm, Dur)>, pub delayed: Vec<Delayed>, pub chain: Vec<Item>,
    pub chain_trig: bool, pub prio: P, pub passes: u8, pub show: Option<Show>, pub show_ended: bool,
    pub turn: u16, pub active: P, pub first: P, pub phase: Ph, pub sub: u8, pub extra_turns: Vec<P>, pub dirty: bool, pub winner: Option<P>, pub reason: &'static str,
    pub rng: u64, pub next_id: u16, pub dying: Vec<O>, pub excess: [i16; 2], pub conq_open: bool, pub died_any: u8, pub named: u16, pub chosen_sf: [O; 2],
    /// Chosen Champions, by card. Cards dying right now. A conquer that only asks the units there (Reckoner's Arena).
    pub chosen: [CardId; 2], pub doomed: Vec<O>, pub echo: bool,
    /// "Banished with this": (source, its incarnation, card, its incarnation).
    pub kept: Vec<(O, u16, O, u16)>,
    /// Legends added while a unit is on the board: legend, unit, its ep.
    pub lent: Vec<(O, O, u16)>,
    // choice machinery
    pub ans: Vec<u16>, pub cur: usize, pub act_at: Option<usize>, pub dec: Option<Dec>, pub ban: Vec<u16>, pub fizz: bool, pub notes: Vec<Note>, pub quiet: bool, /** Players who never respond (bit per player), and 4 to skip working out the options of a main phase, for quick simulations. */ pub remake: bool, pub auto: u8, pub order: bool,
    pub depth: std::cell::Cell<u8>, pub memo_on: std::cell::Cell<bool>, pub memo: std::cell::RefCell<Vec<Option<Ch>>>, pub halt: u16, pub res: u16, pub toll: (u16, u8), pub lvl: u8, pub entered: Vec<(O, Item)>,
}

pub const TAGS4: [&str; 4] = ["Bird", "Cat", "Dog", "Poro"];

impl G {
    // ---- lookups ----
    #[inline] pub fn o(&self, o: O) -> &Obj { &self.objs[o as usize] }
    #[inline] pub fn om(&mut self, o: O) -> &mut Obj { &mut self.objs[o as usize] }
    #[inline] pub fn c(&self, o: O) -> &'static Card { card(self.o(o).card) }
    pub fn real(&self, o: O) -> bool { (o as usize) < self.objs.len() }
    #[inline] pub fn loc(&self, o: O) -> Loc { self.o(o).loc }
    #[inline] pub fn is_unit(&self, o: O) -> bool { self.c(o).ty == Ty::Unit || self.o(o).unit }
    pub fn is_gear(&self, o: O) -> bool { self.c(o).gear() }
    pub fn is_bf(&self, o: O) -> bool { self.o(o).zone == Zone::Field }
    pub fn is_equipment(&self, o: O) -> bool { self.is_gear(o) && (self.c(o).tag("Equipment") || self.c(o).equip.is_some()) }
    pub fn on_board(&self, o: O) -> bool { self.real(o) && self.o(o).zone == Zone::Board }
    pub fn at_bf(&self, o: O) -> bool { self.on_board(o) && matches!(self.loc(o), Loc::Bf(_)) }
    /// Controller. Battlefields answer with their controller, or the turn player when uncontrolled (190.6.b).
    pub fn ctrl(&self, o: O) -> P {
        let x = self.o(o);
        if x.zone == Zone::Field { if let Loc::Bf(b) = x.loc { let c = self.bfs[b as usize].ctrl; return if c < 2 { c as P } else { self.active } } }
        x.ctrl as P
    }
    pub fn ctrl_any(&self, o: O) -> P {
        if o >= PLAYER0 { (o - PLAYER0) as P } else if let Some(i) = self.chain_by(o) { i.p } else if self.real(o) { self.ctrl(o) } else { 9 }
    }
    pub fn chain_by(&self, o: O) -> Option<&Item> { if (CHAIN0..PLAYER0).contains(&o) { self.chain.iter().find(|i| i.id + CHAIN0 == o) } else { None } }
    pub fn units(&self) -> impl Iterator<Item = O> + '_ { self.board.iter().copied().filter(move |&o| self.is_unit(o)) }
    pub fn gears(&self) -> impl Iterator<Item = O> + '_ { self.board.iter().copied().filter(move |&o| self.is_gear(o)) }
    pub fn my_units(&self, p: P) -> impl Iterator<Item = O> + '_ { self.units().filter(move |&o| self.ctrl(o) == p) }
    pub fn units_at(&self, l: Loc) -> impl Iterator<Item = O> + '_ { self.units().filter(move |&o| self.loc(o) == l) }
    pub fn my_at(&self, p: P, l: Loc) -> impl Iterator<Item = O> + '_ { self.units_at(l).filter(move |&o| self.ctrl(o) == p) }
    pub fn n_at(&self, p: P, l: Loc) -> usize { self.my_at(p, l).count() }
    pub fn attached(&self, u: O) -> impl Iterator<Item = O> + '_ { self.board.iter().copied().filter(move |&o| self.o(o).host == u) }
    pub fn friends(&self, a: O, b: O) -> bool { self.ctrl(a) == self.ctrl(b) }
    pub fn alone(&self, o: O) -> bool { self.n_at(self.ctrl(o), self.loc(o)) == 1 }
    pub fn tag(&self, o: O, t: &str) -> bool {
        if self.c(o).tag(t) { return true }
        let x = self.o(o);
        if x.tagx > 0 && TAGS4[x.tagx as usize - 1] == t { return true }
        t == "Mech" && x.zone == Zone::Board && self.attached(o).any(|e| self.c(e).s.flag2 & flag2::MAKES_MECH != 0)
    }
    /// The player controls a unit with this tag.
    pub fn has_tag(&self, p: P, t: &str) -> bool { self.my_units(p).any(|o| self.tag(o, t)) }
    pub fn tags4(&self, p: P) -> i16 { TAGS4.iter().filter(|t| self.has_tag(p, t)).count() as i16 }
    pub fn animal(&self, o: O) -> bool { TAGS4.iter().any(|t| self.tag(o, t)) }
    pub fn n_bf(&self, p: P) -> i16 { self.bfs.iter().filter(|b| b.ctrl as P == p).count() as i16 }
    pub fn n_gear(&self, p: P) -> i16 { self.gears().filter(|&o| self.ctrl(o) == p).count() as i16 }
    pub fn n_runes(&self, p: P) -> i16 { self.pl[p].runes.len() as i16 }
    pub fn face_down(&self, p: P) -> bool { self.bfs.iter().any(|b| b.face.iter().any(|&o| self.ctrl(o) == p)) }
    pub fn legion(&self, p: P, me: O) -> bool { let n = self.pl[p].played; if self.real(me) && self.o(me).since == self.turn && self.o(me).by == 1 { n >= 2 } else { n >= 1 } }
    pub fn victory(&self) -> i16 { 8 + self.flagged(flag::MORE_POINTS).count() as i16 }
    /// "if an opponent's score is within 3 points of the Victory Score"
    pub fn near(&self, p: P) -> bool { self.pl[p].score >= self.victory() - 3 }
    pub fn sources(&self) -> impl Iterator<Item = O> + '_ {
        self.board.iter().copied().chain(self.bfs.iter().map(|b| b.o)).chain(self.pl[0].legends.iter().copied()).chain(self.pl[1].legends.iter().copied())
    }
    /// Objects on the board whose active rules text carries a flag.
    pub fn flagged(&self, f: u32) -> impl Iterator<Item = O> + '_ { self.sources().filter(move |&o| self.c(o).s.flag & f != 0 && self.o(o).host == NO) }
    pub fn has_flag(&self, p: P, f: u32) -> bool { self.flagged(f).any(|o| self.ctrl(o) == p) }
    pub fn pm(&self, p: P, f: impl Fn(&Pm) -> bool) -> bool { self.pmods.iter().any(|x| x.0 as P == p && f(&x.1)) }
    pub fn take_pm(&mut self, p: P, f: impl Fn(&Pm) -> bool) -> Option<Pm> { let i = self.pmods.iter().position(|x| x.0 as P == p && f(&x.1))?; Some(self.pmods.remove(i).1) }
    pub fn add_pm(&mut self, p: P, m: Pm) { self.pmods.push((p as u8, m, Dur::Turn)) }
    /// Location an item calls "here".
    pub fn here(&self, i: &Item) -> Loc {
        if self.real(i.src) && matches!(self.o(i.src).zone, Zone::Board | Zone::Field) && (self.o(i.src).ep == i.ep || self.is_bf(i.src)) { self.loc(i.src) } else { i.info.loc }
    }
    /// The source is still the same object on the board.
    pub fn me(&self, i: &Item) -> Option<O> { if self.on_board(i.src) && self.o(i.src).ep == i.ep { Some(i.src) } else { None } }
    pub fn alive(&self, n: &Info) -> Option<O> { if n.o != NO && self.on_board(n.o) && self.o(n.o).ep == n.ep { Some(n.o) } else { None } }
    pub fn in_combat(&self, o: O) -> bool { self.show.map_or(false, |s| s.combat && self.loc(o) == Loc::Bf(s.bf)) && self.o(o).role != 0 }

    // ---- characteristics (rule 475, layers) ----
    pub fn ch(&self, o: O) -> Ch {
        if !self.memo_on.get() || self.depth.get() != 0 { return self.ch1(o) }
        if let Some(Some(c)) = self.memo.borrow().get(o as usize) { return *c }
        let c = self.ch1(o); let mut m = self.memo.borrow_mut(); if m.len() <= o as usize { m.resize(self.objs.len().max(o as usize + 1), None) } m[o as usize] = Some(c); c
    }
    /// Runs something that only reads the state, and works out each object's characteristics once.
    pub fn frozen<T>(&self, f: impl FnOnce(&G) -> T) -> T {
        if self.memo_on.get() { return f(self) }
        self.memo.borrow_mut().clear(); self.memo_on.set(true); let r = f(self); self.memo_on.set(false); self.memo.borrow_mut().clear(); r
    }
    fn ch1(&self, o: O) -> Ch {
        let x = self.o(o); let c = card(x.card);
        let mut r = Ch { might: c.might, kw: c.kw, fl: 0 };
        if x.unit && c.ty != Ty::Unit { r.might = c.cost.e }
        if x.zone != Zone::Board { return r }
        let d = self.depth.get();
        if d >= 3 { return r }
        self.depth.set(d + 1);
        for m in &self.mods {
            if m.o == o && m.ep == x.ep { match m.m {
                M::Base(n) => r.might = n, M::Kw(k, n) => r.kw[k as usize] += n, M::NoMove => r.fl |= chf::NO_MOVE, M::Untarget => r.fl |= chf::UNTARGET, _ => {}
            } }
        }
        let unit = self.is_unit(o);
        let mut late = false;
        for s in self.sources() {
            let host = self.o(s).host; let sc = &self.c(s).s;
            if host == NO {
                if let Some(f) = &sc.stat { f(self, s, o, &mut r) }
                late |= sc.stat2.is_some();
            } else {
                if let Some(f) = &sc.estat { f(self, host, o, &mut r) }
                if sc.flag2 & flag2::COPY_TEXT != 0 { if let Some(f) = &self.c(host).s.stat { f(self, host, o, &mut r) } }
            }
        }
        if unit {
            for s in self.board.iter().copied() {
                if self.o(s).host == o { let g = self.c(s); r.might += g.bonus; for k in 0..NKW { r.kw[k] += g.ekw[k] } if g.s.flag2 & flag2::COPY_TEXT != 0 { for k in 0..NKW { r.kw[k] += c.kw[k] } } }
            }
            r.might += x.buffs as i16;
            if x.buffs > 0 { for m in &self.pmods { if m.1 == Pm::BuffsBig && m.0 == x.ctrl { r.might += x.buffs as i16 } } }
            let (mut up, mut dn, mut ash) = (0, 0, false);
            for m in &self.mods { if m.o == o && m.ep == x.ep { match m.m { M::Might(n) => if n > 0 { up += n } else { dn += n }, M::AssaultShield => ash = true, _ => {} } } }
            r.might += up + dn;
            if r.fl & chf::DOUBLE_GEAR != 0 { for s in self.attached(o) { r.might += self.c(s).bonus } }
            if late { for s in self.sources() { if self.o(s).host == NO { if let Some(f) = &self.c(s).s.stat2 { f(self, s, o, &mut r) } } } }
            if ash { r.kw[Kw::Assault as usize] += r.kw[Kw::Shield as usize] }
            if x.role == 1 { r.might += r.kw[Kw::Assault as usize] as i16 }
            if x.role == 2 { r.might += r.kw[Kw::Shield as usize] as i16 }
        }
        self.depth.set(d);
        r
    }
    /// Might without combat-only bonuses, used while building characteristics.
    pub fn might_raw(&self, o: O) -> i16 { if self.o(o).zone == Zone::Board { self.ch(o).might } else { self.c(o).might } }
    /// Current Might, never below 0 when referenced (143.2.c).
    pub fn might(&self, o: O) -> i16 { if !self.real(o) { return 0 } self.might_raw(o).max(0) }
    pub fn kw(&self, o: O, k: Kw) -> i16 { if self.o(o).zone == Zone::Board { self.ch(o).kw[k as usize] as i16 } else { self.card_kw(o, k) } }
    /// Keywords of a card that isn't on the board, including what it is granted there.
    pub fn card_kw(&self, o: O, k: Kw) -> i16 {
        let base = self.c(o).kw[k as usize] as i16;
        if base > 0 { return base }
        let p = self.o(o).ctrl as P;
        match k {
            Kw::QuickDraw if self.is_equipment(o) => self.flag_name(p, "Jax, Unmatched") as i16,
            Kw::Reaction if self.c(o).ty == Ty::Spell => self.my_units(p).any(|u| self.c(u).name == "Kai'Sa, Rebel" && self.show.map_or(false, |s| self.loc(u) == Loc::Bf(s.bf))) as i16,
            Kw::Action if self.c(o).ty == Ty::Gear && self.c(o).kw[Kw::Deploy as usize] > 0 => self.flag_name(p, "Jarvan IV, Martial Paragon") as i16,
            _ => 0,
        }
    }
    pub fn flag_name(&self, p: P, n: &str) -> bool { self.my_units(p).any(|u| self.c(u).name == n) }
    pub fn fl(&self, o: O, f: u32) -> bool { self.ch(o).fl & f != 0 }

    // ---- randomness, notes, choices ----
    pub fn rand(&mut self, n: usize) -> usize {
        let mut x = self.rng; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.rng = x;
        ((x.wrapping_mul(0x2545F4914F6CDD1D) >> 33) as usize) % n.max(1)
    }
    pub fn shuffle(&mut self, v: &mut Vec<O>) { for i in (1..v.len()).rev() { let j = self.rand(i + 1); v.swap(i, j) } }
    pub fn note(&mut self, ty: &'static str, p: P, o: O, f: impl FnOnce(&mut Note)) {
        if self.quiet { return }
        let card = if self.real(o) { self.o(o).card } else { 0 };
        let mut n = Note { ty, p: p as u8, o, a: NO, n: 0, m: 0, from: Zone::Gone, to: Zone::Gone, lf: Loc::None, lt: Loc::None, s: "", list: vec![], card };
        f(&mut n); self.notes.push(n);
    }
    pub fn n0(&mut self, ty: &'static str, p: P, o: O) { self.note(ty, p, o, |_| {}) }

    /// Asks a player to pick one option. Returns at once when the answer is already known.
    pub fn ask_full(&mut self, p: P, kind: Dk, prompt: &'static str, src: O, opts: Vec<Opt>, picked: Vec<O>, min: u8, max: u8) -> R<usize> {
        if opts.is_empty() { return Err(Stop::Illegal) }
        let action = matches!(kind, Dk::Main | Dk::Priority | Dk::Focus);
        let bans = if action && self.act_at.is_none() { self.ban.len() } else { 0 };
        if opts.len() - bans == 1 { 
            let i = (0..opts.len() as u16).find(|i| bans == 0 || !self.ban.contains(i)).unwrap() as usize;
            if action && !matches!(opts[i], Opt::Pass | Opt::EndTurn) { self.act_at = Some(self.cur) }
            if !matches!(opts[i], Opt::EndTurn) { return Ok(i) }
        }
        let can_cancel = self.act_at.is_some() && self.lvl == 0;
        if self.cur < self.ans.len() {
            let a = self.ans[self.cur] as usize;
            if a == opts.len() && can_cancel { return Err(Stop::Cancel) }
            if action { self.act_at = Some(self.cur) }
            self.cur += 1;
            return Ok(a.min(opts.len() - 1));
        }
        let mut opts = opts;
        let legal = (0..opts.len() as u16).filter(|i| bans == 0 || !self.ban.contains(i)).chain(if can_cancel { Some(opts.len() as u16) } else { None }).collect();
        if can_cancel { opts.push(Opt::Cancel) }
        self.dec = Some(Dec { p, kind, prompt, src, opts, picked, min, max, legal });
        Err(Stop::Choice)
    }
    pub fn ask(&mut self, p: P, kind: Dk, prompt: &'static str, src: O, opts: Vec<Opt>) -> R<usize> { self.ask_full(p, kind, prompt, src, opts, vec![], 1, 1) }
    pub fn yes(&mut self, p: P, prompt: &'static str, src: O) -> R<bool> { Ok(self.ask(p, Dk::YesNo, prompt, src, vec![Opt::Yes, Opt::No])? == 0) }
    /// Picks between `min` and `max` cards, one at a time.
    pub fn pick(&mut self, p: P, prompt: &'static str, src: O, from: &[O], min: usize, max: usize) -> R<Vec<O>> {
        let mut got: Vec<O> = vec![];
        let kind = Dk::ChooseCard;
        while got.len() < max {
            let mut left: Vec<Opt> = from.iter().filter(|x| !got.contains(x)).map(|&x| Opt::Pick(x)).collect();
            if left.is_empty() { break }
            if got.len() >= min { left.push(Opt::Done) }
            // identical cards in hidden zones are interchangeable
            let k = self.ask_full(p, kind, prompt, src, left.clone(), got.clone(), min as u8, max as u8)?;
            match left[k] { Opt::Pick(o) => got.push(o), _ => break }
        }
        Ok(got)
    }
    pub fn pick1(&mut self, p: P, prompt: &'static str, src: O, from: &[O]) -> R<Option<O>> { Ok(self.pick(p, prompt, src, from, 1, 1)?.pop()) }
    pub fn pick_may(&mut self, p: P, prompt: &'static str, src: O, from: &[O]) -> R<Option<O>> { Ok(self.pick(p, prompt, src, from, 0, 1)?.pop()) }
    pub fn number(&mut self, p: P, prompt: &'static str, src: O, lo: i16, hi: i16) -> R<i16> { let v: Vec<Opt> = (lo..=hi).map(Opt::Num).collect(); let k = self.ask(p, Dk::Number, prompt, src, v)?; Ok(lo + k as i16) }
    pub fn choose_text(&mut self, p: P, prompt: &'static str, src: O, t: &[&'static str]) -> R<usize> { self.ask(p, Dk::Mode, prompt, src, t.iter().map(|x| Opt::Text(x)).collect()) }
    pub fn pick_loc(&mut self, p: P, prompt: &'static str, src: O, l: Vec<Loc>) -> R<Loc> { let k = self.ask(p, Dk::Location, prompt, src, l.iter().map(|&x| Opt::At(x)).collect())?; Ok(l[k]) }

    // ---- zones ----
    pub fn remove_from_zone(&mut self, o: O) {
        let x = *self.o(o); let w = x.owner as usize;
        fn del(v: &mut Vec<O>, o: O) { if let Some(i) = v.iter().rposition(|&x| x == o) { v.remove(i); } }
        match x.zone {
            Zone::Deck => del(&mut self.pl[w].deck, o), Zone::Hand => del(&mut self.pl[w].hand, o), Zone::Trash => del(&mut self.pl[w].trash, o), Zone::Banish => del(&mut self.pl[w].banish, o),
            Zone::RuneDeck => del(&mut self.pl[w].rdeck, o), Zone::Champion => self.pl[w].champ = None,
            Zone::Board => { del(&mut self.board, o); del(&mut self.pl[x.ctrl as usize].runes, o); }
            Zone::Facedown => for b in &mut self.bfs { del(&mut b.face, o) },
            _ => {}
        }
    }
    /// Moves a card between zones. It becomes a new object (124).
    pub fn to_zone(&mut self, o: O, z: Zone, top: bool) {
        let from = self.o(o).zone;
        if from == Zone::Board {
            self.emit(Ev::Leave(o));
            let at: Vec<O> = self.attached(o).collect();
            for g in at { self.detach(g) }
            if self.o(o).host != NO { self.uncopy(o) }
            self.om(o).host = NO;
        }
        self.remove_from_zone(o);
        let lf = self.loc(o);
        let x = self.om(o);
        *x = Obj { card: x.print, print: x.print, owner: x.owner, ctrl: x.owner, zone: z, loc: Loc::None, ep: x.ep.wrapping_add(1), exhausted: false, stunned: false, token: x.token, emp: 0, buffs: 0, damage: 0, role: 0, was: 0, host: NO,
            moves: 0, mem: 0, dby: 0, hurt: false, hid_turn: 0, mighty: false, big: false, tagx: 0, since: 0, by: 0, unit: false, named: 0 };
        if x.token && !matches!(z, Zone::Board | Zone::Chain) { x.zone = Zone::Gone; self.dirty = true; self.note("zone", 0, o, |n| { n.from = from; n.to = Zone::Gone; n.lf = lf }); return }
        let w = self.o(o).owner as usize;
        match z {
            Zone::Deck => if top { self.pl[w].deck.push(o) } else { self.pl[w].deck.insert(0, o) },
            Zone::Hand => self.pl[w].hand.push(o), Zone::Trash => self.pl[w].trash.push(o), Zone::Banish => self.pl[w].banish.push(o),
            Zone::RuneDeck => self.pl[w].rdeck.insert(0, o), Zone::Champion => self.pl[w].champ = Some(o), _ => {}
        }
        self.dirty = true;
        if !matches!(z, Zone::Board | Zone::Chain) && !(from == Zone::Deck && z == Zone::Hand) { self.note("zone", w, o, |n| { n.from = from; n.to = z; n.lf = lf }) }
    }
    /// To the trash, or wherever replacement effects send it.
    pub fn to_trash(&mut self, o: O) {
        let w = self.o(o).owner as P;
        if self.o(o).zone != Zone::Deck && self.has_flag(w, flag::TRASH_BANISH) { self.banish(o) } else { self.to_zone(o, Zone::Trash, true) }
    }
    pub fn banish(&mut self, o: O) { self.to_zone(o, Zone::Banish, true); self.emit(Ev::Banish(o)) }
    pub fn to_hand(&mut self, o: O) {
        let l = self.loc(o); let b = self.o(o).zone == Zone::Board;
        if b { if let Some(i) = self.chain.iter().find(|i| i.id == self.res && !i.pending && i.t.iter().any(|t| t.o == o)).cloned() { if self.gangplank(&i, o) { return } } }
        if b { self.emit(Ev::ToHand { o, loc: l }) }
        self.to_zone(o, Zone::Hand, true);
    }
    pub fn recycle(&mut self, v: &[O]) {
        let mut v: Vec<O> = v.to_vec(); self.shuffle(&mut v);
        let (mut who, mut rw) = ([false; 2], [false; 2]);
        for o in v {
            let w = self.o(o).owner as P;
            if self.c(o).ty == Ty::Rune { self.to_zone(o, Zone::RuneDeck, false); rw[w] = true } else { self.to_zone(o, Zone::Deck, false); who[w] = true }
        }
        for p in 0..2 { if who[p] { self.emit(Ev::Recycled(p)) } if rw[p] { self.emit(Ev::RuneRecycled(p)) } }
    }

    // ---- draw, deck ----
    fn burn_out(&mut self, p: P) {
        self.n0("burnout", p, NO);
        let t: Vec<O> = self.pl[p].trash.clone();
        for &o in &t { self.to_zone(o, Zone::Deck, false) }
        let mut d = std::mem::take(&mut self.pl[p].deck); self.shuffle(&mut d); self.pl[p].deck = d;
        self.gain(1 - p, 1, "burn out");
        // 432.3.c: with nothing left to draw this repeats until the game ends
        if self.pl[p].deck.is_empty() { let v = self.victory(); if self.pl[1 - p].score < v { self.pl[1 - p].score = v } if self.pl[1 - p].score > self.pl[p].score { self.win(1 - p, "burn out") } else { self.pl[1 - p].score = self.pl[p].score + 1; self.win(1 - p, "burn out") } }
    }
    pub fn draw(&mut self, p: P, n: usize) {
        let mut k = 0;
        for _ in 0..n {
            if self.pl[p].deck.is_empty() { self.burn_out(p); if self.winner.is_some() { return } }
            if let Some(&o) = self.pl[p].deck.last() { self.to_zone(o, Zone::Hand, true); self.note("draw", p, o, |_| {}); self.pl[p].drawn += 1; k += 1; }
        }
        if k > 0 { let d = self.pl[p].drawn; self.emit(Ev::Drew { p, n: d, k }) }
    }
    pub fn burn(&mut self, p: P, n: usize) -> Vec<O> {
        let mut r = vec![];
        for _ in 0..n {
            if self.pl[p].deck.is_empty() { self.burn_out(p); if self.winner.is_some() { return r } }
            if let Some(&o) = self.pl[p].deck.last() { self.to_trash(o); r.push(o); self.emit(Ev::Burned { o, p }) }
        }
        r
    }
    pub fn top(&self, p: P, n: usize) -> Vec<O> { self.pl[p].deck.iter().rev().take(n).copied().collect() }
    /// Reveals the top cards (they stay in the deck).
    pub fn reveal(&mut self, p: P, n: usize) -> R<Vec<O>> {
        if self.flag_name(p, "Void Hatchling") {
            if let Some(&o) = self.top(p, 1).first() { if self.pick_may(p, "Recycle the top card before revealing?", o, &[o])?.is_some() { self.recycle(&[o]) } }
        }
        let v = self.top(p, n); self.show_cards(p, &v); let v = self.seen_top(p, v)?;
        for &o in &v { if self.c(o).name == "Undertitan" { self.add_pool(p, &Cost::e(2), 0) } }
        Ok(v)
    }
    /// Nocturne can be banished and played when seen on top of the deck. Returns what is left of the cards seen.
    fn seen_top(&mut self, p: P, v: Vec<O>) -> R<Vec<O>> {
        let mut out = vec![];
        for o in v {
            if self.c(o).s.flag2 & flag2::NOCTURNE != 0 && self.yes(p, "Banish Nocturne, Horrifying from your deck?", o)? {
                self.banish(o); let c = Cost::pw(0, &[ANY]);
                if self.can_pay(p, &c, crate::play::EFFECT) && self.yes(p, "Play Nocturne, Horrifying for 1 power?", o)? { self.play(p, o, Alt::For(c), None); }
            } else { out.push(o) }
        }
        Ok(out)
    }
    /// "Look at the top n cards. You may banish one that fits, then play it. Recycle the rest."
    pub fn dig_play(&mut self, i: &Item, n: usize, alt: Alt, f: impl Fn(&G, O) -> bool) -> R {
        let v = self.top(i.p, n); let v = self.seen_top(i.p, v)?;
        let ok: Vec<O> = v.iter().copied().filter(|&o| f(self, o)).collect();
        let got = if ok.is_empty() { None } else { self.pick_may(i.p, "Choose a card to play", i.src, &ok)? };
        if let Some(o) = got { self.banish(o) }
        let rest: Vec<O> = v.into_iter().filter(|&o| Some(o) != got).collect(); if !rest.is_empty() { self.recycle(&rest) }
        if let Some(o) = got { self.play(i.p, o, alt, None); } Ok(())
    }
    pub fn show_cards(&mut self, p: P, v: &[O]) { let l = v.to_vec(); self.note("reveal", p, NO, |n| n.list = l) }
    pub fn predict(&mut self, p: P, n: usize) -> R {
        let v = self.top(p, n); let v = self.seen_top(p, v)?;
        if v.is_empty() { return Ok(()) }
        let r = self.pick(p, "Predict: choose cards to recycle", NO, &v, 0, v.len())?;
        let keep: Vec<O> = v.iter().copied().filter(|x| !r.contains(x)).collect();
        if !r.is_empty() { self.recycle(&r) }
        self.reorder(p, &keep)
    }
    /// Puts cards back on top in an order the player picks.
    pub fn reorder(&mut self, p: P, keep: &[O]) -> R {
        if keep.len() < 2 { return Ok(()) }
        let ord = self.pick(p, "Put back: choose the card to draw first, then next", NO, keep, keep.len() - 1, keep.len() - 1)?;
        let mut all = ord; for &k in keep { if !all.contains(&k) { all.push(k) } }
        let d = &mut self.pl[p].deck; let l = d.len() - keep.len(); d.truncate(l);
        for &o in all.iter().rev() { d.push(o) }
        Ok(())
    }
    /// "Look at the top n cards. You may reveal/draw one that fits. Recycle the rest."
    pub fn dig(&mut self, p: P, n: usize, src: O, may: bool, f: impl Fn(&G, O) -> bool) -> R<Option<O>> {
        let v = self.top(p, n); let v = self.seen_top(p, v)?;
        let ok: Vec<O> = v.iter().copied().filter(|&o| f(self, o)).collect();
        // the player sees all the cards even when none fits
        let got = if ok.is_empty() { None } else if may { self.pick_may(p, "Choose a card to draw", src, &ok)? } else { self.pick1(p, "Choose a card to draw", src, &ok)? };
        let rest: Vec<O> = v.into_iter().filter(|&o| Some(o) != got).collect();
        if let Some(o) = got { self.draw_card(p, o) }
        if !rest.is_empty() { self.recycle(&rest) }
        Ok(got)
    }
    pub fn draw_card(&mut self, p: P, o: O) { self.to_zone(o, Zone::Hand, true); self.n0("draw", p, o); self.pl[p].drawn += 1; let d = self.pl[p].drawn; self.emit(Ev::Drew { p, n: d, k: 1 }) }
    pub fn discard(&mut self, p: P, n: usize) -> R<Vec<O>> {
        let h = self.pl[p].hand.clone(); let n = n.min(h.len());
        let v = self.pick(p, "Choose a card to discard", NO, &h, n, n)?;
        for &o in &v { self.discard_card(p, o) }
        if !v.is_empty() { self.emit(Ev::DiscardGroup(p)) }
        Ok(v)
    }
    pub fn discard_card(&mut self, p: P, o: O) { self.to_trash(o); self.pl[p].discarded += 1; self.emit(Ev::Discard { o, p }) }

    // ---- runes ----
    pub fn channel(&mut self, p: P, n: usize, exhausted: bool) -> usize {
        let extra = self.flagged(flag::EXTRA_CHANNEL).filter(|&o| self.ctrl(o) == p).count();
        let mut k = 0;
        for i in 0..n + extra {
            let Some(o) = self.pl[p].rdeck.pop() else { break };
            let ex = exhausted || i >= n;
            let x = self.om(o); x.zone = Zone::Board; x.loc = Loc::Base(p as u8); x.exhausted = ex; x.ctrl = p as u8; x.ep = x.ep.wrapping_add(1);
            self.pl[p].runes.push(o); if i < n { k += 1 } self.dirty = true;
            self.note("channel", p, o, |m| m.n = ex as i16);
        }
        k
    }
    pub fn ready_runes(&mut self, p: P, n: usize) {
        // Which runes get readied matters only through their domains: ready the domain with the fewest ready runes first.
        for _ in 0..n {
            let ex: Vec<O> = self.pl[p].runes.iter().copied().filter(|&o| self.o(o).exhausted).collect();
            let Some(&b) = ex.iter().min_by_key(|&&o| self.pl[p].runes.iter().filter(|&&r| !self.o(r).exhausted && self.o(r).card == self.o(o).card).count()) else { break };
            self.om(b).exhausted = false; self.n0("ready", p, b);
        }
    }
    pub fn add_pool(&mut self, p: P, c: &Cost, restr: u8) {
        if c.e > 0 { self.pl[p].pool.push(Pool { e: c.e, m: 0, restr }) }
        for &m in c.pips() { self.pl[p].pool.push(Pool { e: 0, m, restr }) }
        self.note("add", p, NO, |n| { n.n = c.e; n.m = c.n as i16 });
    }

    // ---- points ----
    pub fn win(&mut self, p: P, why: &'static str) { if self.winner.is_none() { self.winner = Some(p); self.reason = why; self.phase = Ph::Over; self.note("gameOver", p, NO, |n| n.s = why) } }
    pub fn gain(&mut self, p: P, n: i16, why: &'static str) {
        if self.has_flag_bf(1 - p, flag::NO_POINTS_OPP) { return }
        self.pl[p].score += n; let t = self.pl[p].score; self.dirty = true;
        self.note("score", p, NO, |m| { m.n = n; m.m = t; m.s = why });
        if !matches!(why, "conquer" | "hold" | "burn out") { self.emit(Ev::Scored(p)) }
    }
    /// Controls a flagged unit that is at a battlefield.
    pub fn has_flag_bf(&self, p: P, f: u32) -> bool { self.flagged(f).any(|o| self.ctrl(o) == p && matches!(self.loc(o), Loc::Bf(_))) }
    pub fn xp(&mut self, p: P, n: i16) { if n == 0 { return } self.pl[p].xp += n; if n > 0 { self.pl[p].gained_xp = true; } let t = self.pl[p].xp; self.note("xp", p, NO, |m| { m.n = n; m.m = t }); self.dirty = true; self.emit(Ev::Xp(p, n)) }

    // ---- modifiers ----
    pub fn add_mod(&mut self, o: O, m: M, d: Dur) { if !self.on_board(o) { return } let ep = self.o(o).ep; self.mods.push(Mod { o, ep, m, d, src: NO }); self.dirty = true }
    /// Becomes a copy of another card (446). Statuses and damage stay.
    pub fn become_copy(&mut self, o: O, of: O) { if self.on_board(o) && self.real(of) { let c = self.o(of).card; self.om(o).card = c; self.dirty = true; self.note("copy", 0, o, |n| n.a = of) } }
    /// Replaces a battlefield with a token; what happened there stays (439).
    pub fn replace_bf(&mut self, l: Loc, c: CardId) {
        let Loc::Bf(b) = l else { return }; let b = b as usize; let old = self.bfs[b].o; let p = self.o(old).owner as P;
        let o = self.new_obj(c, p, Zone::Field); self.om(o).loc = l; self.om(old).zone = Zone::Gone; self.om(old).loc = Loc::None;
        self.bfs[b].under.push(old); self.bfs[b].o = o; self.dirty = true; self.note("battlefield", p, o, |n| { n.lt = l; n.a = old });
    }
    /// Puts back a battlefield that was replaced.
    pub fn swap_back(&mut self, l: Loc) -> R {
        let Loc::Bf(b) = l else { return Ok(()) }; let b = b as usize; let v = self.bfs[b].under.clone(); let now = self.bfs[b].o;
        let Some(o) = self.pick1(self.active, "Choose the battlefield to bring back", now, &v)? else { return Ok(()) };
        self.bfs[b].under.clear(); self.om(now).zone = Zone::Gone; self.om(now).loc = Loc::None; self.om(o).zone = Zone::Field; self.om(o).loc = l; self.bfs[b].o = o; self.dirty = true;
        let p = self.o(o).owner as P; self.note("battlefield", p, o, |n| { n.lt = l; n.a = now }); Ok(())
    }
    /// Gives a unit an ability of a card; `src` is an object of that card.
    pub fn give_ab(&mut self, o: O, src: O, ab: u8, d: Dur) { if !self.on_board(o) { return } let (ep, c) = (self.o(o).ep, self.o(src).card); self.mods.push(Mod { o, ep, m: M::Ab(c, ab), d, src }); self.dirty = true }
    /// +n or -n Might this turn.
    pub fn give(&mut self, o: O, n: i16) { self.give_by(o, n, 255, Dur::Turn) }
    pub fn give_by(&mut self, o: O, n: i16, by: u8, d: Dur) {
        if n == 0 || !self.on_board(o) || !self.is_unit(o) { return }
        self.add_mod(o, M::Might(n), d); self.note("might", 0, o, |m| m.n = n);
        if n < 0 { self.emit(Ev::Weaken { o, by }) }
    }
    /// -n Might this turn to a minimum (the limit is remembered, 479.4.b).
    pub fn weaken(&mut self, i: &Item, o: O, n: i16, min: i16) {
        if self.gangplank(i, o) { return }
        let extra = if !i.t.iter().any(|t| t.o == o) { 0 } else { self.my_units(i.p).filter(|&u| self.c(u).name == "Mel, Newly Awakened" && self.o(u).emp > 0).count() as i16 };
        let m = self.might_raw(o); let k = (n + extra).min((m - min).max(0));
        self.give_by(o, -k, i.p as u8, Dur::Turn);
    }
    /// Swaps the Might of two chosen units this turn: one gets +, the other gets - (and replacements see that).
    pub fn swap_might(&mut self, i: &Item, a: O, b: O) { let d = self.might(b) - self.might(a); let (up, dn) = if d > 0 { (a, b) } else { (b, a) }; if d != 0 { self.give(up, d.abs()); self.weaken(i, dn, d.abs(), -99) } }
    pub fn give_kw(&mut self, o: O, k: Kw, n: i8) { self.add_mod(o, M::Kw(k, n), Dur::Turn) }
    fn gangplank(&mut self, i: &Item, o: O) -> bool {
        if self.on_board(o) && self.c(o).name == "Gangplank, Naval" && self.o(o).emp > 0 && i.t.iter().any(|t| t.o == o) { self.give(o, 3); true } else { false }
    }
    pub fn buff(&mut self, o: O) -> bool {
        if !self.on_board(o) || !self.is_unit(o) { return false }
        if self.o(o).buffs > 0 && self.c(o).s.flag & flag::MULTI_BUFF == 0 { return false }
        self.om(o).buffs += 1; self.dirty = true; self.n0("buff", 0, o); let p = self.ctrl(o); self.emit(Ev::Buff(o, p)); true
    }
    pub fn unbuff(&mut self, o: O) { if self.o(o).buffs > 0 { self.om(o).buffs -= 1; self.dirty = true; let p = self.ctrl(o); self.note("buff", p, o, |n| n.n = -1); self.emit(Ev::SpendBuff(p)) } }
    pub fn stun(&mut self, i: &Item, o: O) {
        if !self.on_board(o) || self.o(o).stunned || self.gangplank(i, o) { return }
        self.om(o).stunned = true; self.dirty = true; self.n0("stun", i.p, o); self.emit(Ev::Stun(o, i.p));
    }
    pub fn ready(&mut self, o: O) { self.ready_by(o, 255) }
    pub fn ready_by(&mut self, o: O, by: u8) {
        if !self.real(o) || !self.o(o).exhausted { return }
        if self.on_board(o) {
            if self.fl(o, chf::NO_READY) { return }
            let p = self.ctrl(o);
            if self.c(o).ty != Ty::Rune && self.flagged(flag::OPP_BASE_ONLY).any(|w| self.ctrl(w) != p && self.at_bf(w)) && by != 254 { return }
        }
        self.om(o).exhausted = false; self.n0("ready", 0, o); self.emit(Ev::Ready(o, by));
    }
    pub fn exhaust(&mut self, o: O) { if self.real(o) && !self.o(o).exhausted { self.om(o).exhausted = true; self.n0("exhaust", 0, o); self.emit(Ev::Exhaust(o)) } }
    pub fn empower(&mut self, o: O, p: P) {
        if !self.real(o) { return }
        let max = if self.c(o).s.flag & flag::MULTI_EMP3 != 0 { 3 } else { 1 };
        if self.o(o).emp >= max { return }
        self.om(o).emp += 1; self.dirty = true; self.n0("empower", p, o); self.emit(Ev::Empower(o, p));
    }
    pub fn disempower(&mut self, o: O) { if self.real(o) && self.o(o).emp > 0 { self.om(o).emp -= 1; self.dirty = true; self.note("empower", 0, o, |n| n.n = -1) } }
    pub fn heal(&mut self, o: O) { if self.o(o).damage > 0 { self.om(o).damage = 0; self.n0("heal", 0, o) } }

    // ---- damage and death ----
    pub fn bonus(&self, i: &Item, o: O) -> i16 {
        let mut b = i.kx;
        for s in self.sources() { let sc = &self.c(s).s; if let Some(f) = &sc.bonus { let m = if self.o(s).host != NO { self.o(s).host } else if self.is_equipment(s) { continue } else { s }; b += f(self, m, i, o) } }
        b.max(0)
    }
    /// Damage dealt by a spell or ability.
    pub fn deal(&mut self, i: &Item, o: O, n: i16) -> bool { if n <= 0 || !self.on_board(o) { return false } let b = self.bonus(i, o); self.hit(o, n + b, i.p, 4 | ((i.kind == IK::Spell) as u8) << 4, i.src) }
    /// Damage dealt by a unit because a spell or ability told it to.
    pub fn strike(&mut self, by: O, o: O, n: i16, i: &Item) -> bool { if n <= 0 || !self.on_board(o) || !self.real(by) { return false } let p = self.ctrl(by); self.hit(o, n, p, 32 | 4 | ((i.kind == IK::Spell) as u8) << 4, by) }
    /// flags: 4 spell or ability, 8 combat, 16 spell, 32 dealt by a unit that a spell or ability names
    pub fn hit(&mut self, o: O, mut n: i16, p: P, fl: u8, src: O) -> bool {
        if n <= 0 || !self.on_board(o) { return false }
        let ch = self.ch(o);
        if ch.fl & chf::NO_DAMAGE != 0 { return false }
        if fl & 36 == 4 && (self.pmods.iter().any(|m| m.1 == Pm::PreventSpells) || (ch.fl & chf::PREVENT_ENEMY != 0 && p != self.ctrl(o))) { return false }
        let ep = self.o(o).ep;
        // prevention first, then doubling: always the better order for the unit's controller, who picks it
        let mut k = 0;
        while k < self.mods.len() {
            let m = self.mods[k];
            if m.o == o && m.ep == ep { match m.m {
                M::PreventNext => { self.mods.remove(k); return false }
                M::Prevent(v) => { let c = v.min(n); n -= c; if v - c <= 0 { self.mods.remove(k); } else { self.mods[k].m = M::Prevent(v - c) } if n <= 0 { return false } continue }
                _ => {}
            } }
            k += 1;
        }
        for m in &self.mods { if m.o == o && m.ep == ep && m.m == M::Double { n *= 2 } }
        let x = self.om(o); x.damage += n; x.dby = (p as u8 + 1) | fl; x.hurt = true; self.dirty = true;
        self.note("damage", p, o, |m| { m.n = n; m.a = src; m.m = (fl & 8 != 0) as i16 });
        self.emit(Ev::Damage { o, by: p as u8 });
        if self.mods.iter().any(|m| m.o == o && m.ep == ep && m.m == M::DieKill) { self.kill(o, p as u8) }
        true
    }
    pub fn lethal(&self, o: O) -> bool {
        let x = self.o(o);
        if x.damage <= 0 { return false }
        x.damage >= self.might_raw(o) || (x.dby & 3 != 0 && { let p = (x.dby & 3) as P - 1; p != self.ctrl(o) && self.has_flag(p, flag::LETHAL_ANY) })
    }
    pub fn dying_now(&self, o: O) -> bool { self.doomed.contains(&o) || self.dying.contains(&o) }
    /// A dying unit was killed by a spell of this player.
    pub fn by_spell(&self, o: O, p: P) -> bool {
        let d = self.o(o).dby; (d & 16 != 0 && (d & 3) as P == p + 1) || self.chain_by(self.res + CHAIN0).map_or(false, |i| i.kind == IK::Spell && i.p == p && !i.pending)
    }
    /// Two units deal damage equal to their Might to each other.
    pub fn fight(&mut self, i: &Item, a: O, b: O) { let (x, y) = (self.might(a), self.might(b)); self.strike(a, b, x, i); self.strike(b, a, y, i); }
    /// Splits damage among the chosen units, at least 1 each.
    pub fn split(&mut self, i: &Item, total: i16, v: &[O]) -> R { for (o, x) in self.shares(i.p, total, v)? { self.deal(i, o, x); } Ok(()) }
    pub fn shares(&mut self, p: P, total: i16, v: &[O]) -> R<Vec<(O, i16)>> {
        let mut left = total; let n = v.len() as i16; let mut out = vec![];
        for (k, &o) in v.iter().enumerate() {
            let rest = n - 1 - k as i16; if left <= 0 { break }
            let x = if rest == 0 { left } else { self.number(p, "How much damage to this unit?", o, 1, (left - rest).max(1))? };
            left -= x; out.push((o, x));
        }
        Ok(out)
    }
    /// Asks the units at a battlefield for their conquer effects, without a conquer.
    pub fn conquer_effects(&mut self, p: P, l: Loc) { if let Loc::Bf(b) = l { self.echo = true; self.emit(Ev::Conquer { p, bf: b }); self.echo = false } }
    /// Save a dying unit: heal, exhaust, recall.
    pub fn save(&mut self, o: O) { self.heal(o); self.om(o).damage = 0; self.exhaust(o); self.recall(o) }
    pub fn kill(&mut self, o: O, by: u8) { self.kill_all(&[o], by) }
    /// Kills permanents at the same time. Replacement effects that need a choice are asked through `kill_r`.
    pub fn kill_all(&mut self, v: &[O], by: u8) { let _ = self.kill_r(v, by); }
    pub fn kill_r(&mut self, v: &[O], by: u8) -> R<Vec<O>> {
        let mut dead = vec![];
        let outer = std::mem::replace(&mut self.doomed, v.to_vec());
        for &o in v {
            if !self.on_board(o) || dead.contains(&o) { continue }
            if self.replaced(o)? { continue }
            dead.push(o);
        }
        self.doomed = outer;
        self.dying = dead.clone();
        let mut who = [false; 2];
        for &o in &dead { if let Loc::Bf(b) = self.loc(o) { if self.is_unit(o) && !self.o(o).token { let c = self.ctrl(o); self.bfs[b as usize].died[c] += 1 } } }
        for &o in &dead {
            let b = if by < 2 { by } else { let d = self.o(o).dby & 3; if d > 0 { d - 1 } else { 255 } };
            self.n0("kill", self.ctrl(o), o); self.emit(Ev::Die { o, by: b });
            if self.is_unit(o) { let c = self.ctrl(o); who[c] = true; self.pl[c].died += 1; self.pl[1 - c].units_died_enemy += 1; if self.phase == Ph::Begin || self.phase == Ph::Score { if self.active == c { self.pl[c].died_begin = true } } }
            self.died_any |= 1 << self.ctrl(o);
        }
        for &o in &dead {
            if !self.on_board(o) { continue }
            let ep = self.o(o).ep;
            if self.mods.iter().any(|m| m.o == o && m.ep == ep && m.m == M::BanishDead) { self.banish(o) } else { self.to_trash(o) }
        }
        self.dying.clear();
        for p in 0..2 { if who[p] { self.emit(Ev::Dies(p)) } }
        Ok(dead)
    }
    fn replaced(&mut self, o: O) -> R<bool> {
        let ep = self.o(o).ep;
        if let Some(k) = self.mods.iter().position(|m| m.o == o && m.ep == ep && matches!(m.m, M::Save | M::SaveFury)) {
            let m = self.mods[k].m; let p = self.ctrl(o);
            if m == M::Save { self.mods.remove(k); self.save(o); return Ok(true) }
            if self.pay_may(p, Cost::pw(0, &[FURY]), "Pay to save this unit?", o)? { if let Some(k) = self.mods.iter().position(|m| m.o == o && m.ep == ep && m.m == M::SaveFury) { self.mods.remove(k); } self.save(o); return Ok(true) }
        }
        let src: Vec<O> = self.sources().collect();
        for s in src {
            if !self.on_board(s) && !matches!(self.o(s).zone, Zone::Field | Zone::Legend) { continue }
            if let Some(f) = &self.c(s).s.save {
                let h = self.o(s).host; let eq = self.is_equipment(s);
                if eq && h == NO { continue }
                if f(self, if eq { h } else { s }, s, o)? { return Ok(true) }
            }
        }
        Ok(false)
    }

    // ---- movement ----
    pub fn set_loc(&mut self, o: O, l: Loc) {
        self.om(o).loc = l;
        let a: Vec<O> = self.attached(o).collect(); for g in a { self.om(g).loc = l }
        self.contest(o); self.dirty = true;
    }
    /// A unit that arrives at a battlefield its controller doesn't control contests it (190.3).
    pub fn contest(&mut self, o: O) {
        if let Loc::Bf(b) = self.loc(o) { if self.on_board(o) && self.is_unit(o) { let p = self.o(o).ctrl; let f = &mut self.bfs[b as usize]; if f.ctrl != p && f.cont == 255 { f.cont = p; self.show_ended = false } } }
    }
    pub fn can_move(&self, o: O, to: Loc, by: P) -> bool {
        if !self.on_board(o) || self.loc(o) == to { return false }
        let c = self.ch(o);
        if c.fl & chf::NO_MOVE != 0 || (c.fl & chf::NO_ENEMY_MOVE != 0 && by != self.ctrl(o)) { return false }
        if let Loc::Base(p) = to {
            if p as P != self.ctrl(o) || c.fl & chf::NO_BASE != 0 || self.flagged(flag::NO_MOVE_BASE).next().is_some() { return false }
            if self.flagged(flag::NO_LEAVE_TO_BASE).any(|b| self.loc(b) == self.loc(o)) { return false }
        }
        if self.mods.iter().any(|m| m.o == o && m.ep == self.o(o).ep && m.m == M::NoMoveP(by as u8)) { return false }
        true
    }
    pub fn mv(&mut self, o: O, to: Loc, by: P) -> bool {
        if !self.can_move(o, to, by) { return false }
        let from = self.loc(o);
        self.om(o).moves += 1; let p = self.ctrl(o); self.pl[p].moved += 1;
        self.note("move", p, o, |n| { n.lf = from; n.lt = to; n.s = "move" });
        self.set_loc(o, to);
        self.emit(Ev::Move { o, from, to, by: by as u8 }); true
    }
    /// A move that a spell or ability tells player `by` to make. Gravity Field makes that player pay once for it, or nothing moves.
    pub fn go(&mut self, o: O, to: Loc, by: P) -> R<bool> {
        if !self.can_move(o, to, by) { return Ok(false) }
        if let Loc::Bf(b) = to {
            let c = self.move_tax(by, to, 1); let free = c.e == 0 && c.pips().is_empty();
            if !free && self.toll != (self.res, b) { if !self.pay_may(by, c, "Pay to move to this battlefield?", o)? { return Ok(false) } self.toll = (self.res, b) }
        }
        Ok(self.mv(o, to, by))
    }
    pub fn home(&self, o: O) -> Loc { Loc::Base(self.o(o).ctrl) }
    pub fn to_base(&mut self, o: O, by: P) -> bool { let h = self.home(o); self.mv(o, h, by) }
    pub fn recall(&mut self, o: O) { let h = self.home(o); let from = self.loc(o); if self.on_board(o) && from != h { self.note("move", 0, o, |n| { n.lf = from; n.lt = h; n.s = "recall" }); self.om(o).role = 0; self.set_loc(o, h) } }
    pub fn all_bfs(&self) -> Vec<Loc> { (0..self.bfs.len() as u8).map(Loc::Bf).collect() }
    /// Destinations a unit could be moved to by an effect.
    pub fn dests(&self, o: O, by: P) -> Vec<Loc> { let mut v = self.all_bfs(); v.push(self.home(o)); v.retain(|&l| self.can_move(o, l, by)); v }
    /// "Move a unit": asks for the destination.
    pub fn move_any(&mut self, i: &Item, o: O) -> R<bool> {
        let v = self.dests(o, i.p); if v.is_empty() { return Ok(false) }
        let l = self.pick_loc(i.p, "Choose where to move it", o, v)?; self.go(o, l, i.p)
    }
    pub fn change_control(&mut self, o: O, p: P) { self.om(o).ctrl = p as u8; self.om(o).role = 0; self.contest(o); self.dirty = true }

    // ---- equipment ----
    /// Shady Spectacles: the unit stops being a copy.
    fn uncopy(&mut self, g: O) {
        let h = self.o(g).host; let Some(k) = self.mods.iter().position(|m| m.o == h && m.src == g && m.ep == self.o(h).ep && matches!(m.m, M::WasCard(_))) else { return };
        if let M::WasCard(c) = self.mods.remove(k).m { self.om(h).card = c; self.dirty = true; self.note("copy", 0, h, |n| n.a = h) }
    }
    pub fn detach(&mut self, g: O) { if self.o(g).host != NO { self.uncopy(g); let h = self.o(g).host; self.om(g).host = NO; self.dirty = true; self.note("detach", 0, g, |n| n.a = h) } }
    pub fn attach(&mut self, g: O, u: O) -> bool {
        if !self.on_board(g) || !self.on_board(u) || !self.is_unit(u) || self.is_unit(g) || self.o(g).host == u { return false }
        self.detach(g);
        let l = self.loc(u); let t = self.turn; let x = self.om(g); x.host = u; x.loc = l; x.since = t; x.hid_turn = t; self.dirty = true;
        self.note("attach", 0, g, |n| n.a = u); self.emit(Ev::Attach { g, u }); true
    }

    // ---- tokens and playing from effects ----
    pub fn new_obj(&mut self, c: CardId, p: P, z: Zone) -> O {
        let token = card(c).token;
        // reuse slots of tokens that stopped existing so long games stay small
        let x = Obj { card: c, print: c, owner: p as u8, ctrl: p as u8, zone: z, loc: Loc::None, ep: 0, exhausted: false, stunned: false, token, emp: 0, buffs: 0, damage: 0, role: 0, was: 0, host: NO, moves: 0, mem: 0, dby: 0, hurt: false, hid_turn: 0, mighty: false, big: false, tagx: 0, since: 0, by: 0, unit: false, named: 0 };
        self.objs.push(x); (self.objs.len() - 1) as O
    }
    /// Plays a token. Resolved at once: tokens have no cost and no choices beyond the location.
    pub fn token(&mut self, p: P, c: CardId, loc: Loc, ready: bool) -> R<O> {
        let (mut c, mut n) = (c, 1);
        if card(c).ty == Ty::Unit {
            if c != db().tok.mech { if self.my_units(p).any(|u| self.at_bf(u) && self.c(u).name == "Heimerdinger, Academy Instructor") && self.yes(p, "Play a 3 Might Mech instead?", NO)? { c = db().tok.mech } }
            let z: Option<O> = self.my_units(p).find(|&u| self.at_bf(u) && self.c(u).name == "Zilean, Time Mage" && self.o(u).mem & 1 == 0);
            if let Some(z) = z { if self.yes(p, "Zilean: play an additional copy?", z)? { self.om(z).mem |= 1; n = 2 } }
        }
        let mut last = NO;
        for _ in 0..n { last = self.token1(p, c, loc, ready) }
        Ok(last)
    }
    fn token1(&mut self, p: P, c: CardId, loc: Loc, ready: bool) -> O {
        let o = self.new_obj(c, p, Zone::Board);
        let unit = card(c).ty == Ty::Unit;
        let rdy = ready || (unit && (self.has_flag(p, flag::TOKENS_READY) || self.enters_ready(p, o, loc)));
        let t = self.turn; let x = self.om(o); x.loc = loc; x.exhausted = !rdy; x.since = t; x.by = 1;
        if !unit && !ready { x.exhausted = false }
        self.board.push(o);
        self.note("token", p, o, |n| n.lt = loc);
        if unit { self.pl[p].units_played += 1 }
        if let Loc::Bf(b) = loc { self.pl[p].to_bf = true; self.bfs[b as usize].played[p] += 1 }
        self.contest(o); self.dirty = true;
        self.emit(Ev::Play { o, p, from: Zone::Gone, e: 0, pw: 0, tok: true, nth: 0 });
        o
    }
    pub fn enters_ready(&self, p: P, o: O, l: Loc) -> bool {
        if self.pm(p, |m| matches!(m, Pm::UnitsReady)) { return true }
        let mut it = Item::new(IK::Perm, p, o, self.o(o).card); it.loc = l;
        self.sources().any(|s| self.o(s).host == NO && self.c(s).s.ready.as_ref().map_or(false, |f| f(self, s, o, &it)))
    }
    pub fn gold(&mut self, p: P, n: usize) -> R { for _ in 0..n { let o = self.token(p, db().tok.gold, Loc::Base(p as u8), true)?; if !self.has_flag(p, flag::TOKENS_READY) { self.om(o).exhausted = true; } } Ok(()) }
    /// Remembers a card banished with the source of an item, and finds those cards again.
    pub fn keep(&mut self, src: O, ep: u16, o: O) { if self.real(o) && self.o(o).zone == Zone::Banish { let e = self.o(o).ep; self.kept.push((src, ep, o, e)) } }
    pub fn kept_by(&self, src: O, ep: u16) -> Vec<O> { self.kept.iter().filter(|k| k.0 == src && k.1 == ep && self.o(k.2).zone == Zone::Banish && self.o(k.2).ep == k.3).map(|k| k.2).collect() }
    /// Locations a unit token can be played to when the effect doesn't say.
    pub fn token_loc(&mut self, p: P, c: CardId) -> R<Loc> {
        let mut v = vec![Loc::Base(p as u8)];
        if card(c).ty == Ty::Unit { for b in 0..self.bfs.len() { if self.bfs[b].ctrl as P == p && self.place_ok(p, Loc::Bf(b as u8)) { v.push(Loc::Bf(b as u8)) } } }
        self.pick_loc(p, "Choose where to play the token", NO, v)
    }
    pub fn token_any(&mut self, p: P, c: CardId, ready: bool) -> R<O> { let l = self.token_loc(p, c)?; self.token(p, c, l, ready) }
    /// Nothing forbids playing units there.
    pub fn place_ok(&self, p: P, l: Loc) -> bool {
        match l { Loc::Bf(_) => !self.flagged(flag::NO_PLAY_HERE).any(|b| self.loc(b) == l) && !self.has_flag_bf(1 - p, flag::OPP_BASE_ONLY), _ => true }
    }
    /// Plays a card as part of an effect: it goes on the chain as a pending item (354.3).
    pub fn play(&mut self, p: P, o: O, alt: Alt, loc: Option<Loc>) -> &mut Item {
        let from = self.o(o).zone; let c = self.o(o).card;
        self.to_zone(o, Zone::Chain, true);
        self.om(o).ctrl = p as u8;
        let kind = if card(c).ty == Ty::Spell { IK::Spell } else { IK::Perm };
        let mut it = Item::new(kind, p, o, c); it.from = from; it.alt = alt; it.floc = loc; it.ep = self.o(o).ep;
        self.push(it); self.chain.last_mut().unwrap()
    }
    pub fn push(&mut self, mut it: Item) -> u16 {
        if self.chain.is_empty() { self.chain_trig = it.kind == IK::Trig }
        self.next_id = self.next_id % 9000 + 1; it.id = self.next_id; let id = it.id; self.chain.push(it); self.dirty = true; id
    }
    /// Registers ability `ab` of the item's card to fire later.
    pub fn delay(&mut self, i: &Item, ab: u8, info: Info, t: Vec<O>, d: Dur, once: bool) { self.delayed.push(Delayed { card: i.card, ab, p: i.p, src: i.src, info, t, d, once }) }
    /// "Do this:" creates ability `ab` of the item's card on the chain right away (reflexive trigger).
    pub fn do_this(&mut self, i: &Item, ab: u8, info: Info) { let mut it = Item::new(IK::Trig, i.p, i.src, i.card); it.ab = ab; it.info = info; it.ep = i.ep; it.via = i.via; it.hid = i.hid; self.push(it); }

    // ---- triggers ----
    pub fn emit(&mut self, e: Ev) {
        let bit = e.bit();
        let mut hits: Vec<Item> = vec![];
        {
            let g: &G = self;
            let mut check = |me: O, via: O, cid: CardId, ix: usize, a: &Ab, p: P| {
                let mut e = e;
                if g.echo && !(g.on_board(me) && g.is_unit(me) && matches!(e, Ev::Conquer { bf, .. } if g.loc(me) == Loc::Bf(bf))) { return }
                if a.mask & bit == 0 {
                    // Skyfall of Areion
                    if bit & (E_CONQ | E_HOLD) == 0 || a.mask & (E_CONQ | E_HOLD) == 0 || !g.on_board(me) || !g.is_unit(me) || !g.fl(me, chf::HOLD_CONQ) { return }
                    e = match e { Ev::Conquer { p, bf } => Ev::Hold { p, bf }, Ev::Hold { p, bf } => Ev::Conquer { p, bf }, x => x };
                }
                let Some(f) = &a.on else { return };
                if a.cond.as_ref().map_or(false, |c| !c(g, me)) { return }
                let key = if g.real(via) { via } else { me };
                if a.once && g.o(key).mem & (1 << ix) != 0 { return }
                let none = Info::default();
                if let Some(mut info) = f(g, &Tc { me, via, p, info: &none }, &e) {
                    let p = if info.p < 2 { info.p as P } else { p };
                    if info.loc == Loc::None { info.loc = g.loc(me) }
                    let mut it = Item::new(IK::Trig, p, me, cid); it.ab = ix as u8; it.via = via; it.info = info; it.ep = g.o(me).ep;
                    if let Ev::Play { o, .. } = e { if o == me && g.o(me).was > 0 { it.hid = g.o(me).was - 1 } }
                    let mut n = 1;
                    match e {
                        Ev::Die { o, .. } if o == me => {
                            n += g.flagged(flag::EXTRA_DEATHKNELL).filter(|&x| g.ctrl(x) == g.ctrl(me)).count();
                            n += g.flagged(flag::EXTRA_DK_HERE).filter(|&x| g.ctrl(x) == g.ctrl(me) && g.loc(x) == g.loc(me) && g.at_bf(x)).count();
                        }
                        Ev::Conquer { p: q, bf } if p == q => n += g.flagged(flag::EXTRA_CONQUER).filter(|&x| g.ctrl(x) == q && g.loc(x) == Loc::Bf(bf)).count(),
                        Ev::Hold { p: q, bf } if p == q => n += g.flagged(flag::EXTRA_HOLD).filter(|&x| g.ctrl(x) == q && g.loc(x) == Loc::Bf(bf)).count(),
                        _ => {}
                    }
                    for _ in 0..n { hits.push(it.clone()) }
                }
            };
            let wide = if bit & (E_CONQ | E_HOLD) != 0 { E_CONQ | E_HOLD } else { bit };
            let kwc = db().tok.kw;
            for o in g.sources() {
                let c = g.c(o); let host = g.o(o).host;
                let (me, p) = if host != NO { (host, g.ctrl(host)) } else { (o, g.ctrl(o)) };
                if host != NO && c.s.flag2 & flag2::COPY_TEXT != 0 { let h = g.c(host); if h.s.mask & wide != 0 { for (ix, a) in h.s.abs.iter().enumerate() { if !a.delayed && !a.trash && !a.hand && !a.eff && a.granted.is_none() { check(host, o, g.o(host).card, ix, a, p) } } } }
                if c.s.mask & wide != 0 {
                    for (ix, a) in c.s.abs.iter().enumerate() {
                        if a.delayed || a.trash || a.hand || (a.eff != (host != NO)) { continue }
                        if let Some(gr) = &a.granted { for t in g.board.iter().copied() { if gr(g, o, t) { check(t, t, g.o(o).card, ix, a, g.ctrl(t)) } } continue }
                        check(me, o, g.o(o).card, ix, a, p);
                    }
                }
                // attached gear keeps only what it was granted: Temporary still works (718.2, 135.4)
                if host != NO && g.mods.iter().any(|m| m.o == o && m.ep == g.o(o).ep && matches!(m.m, M::Kw(Kw::Temporary, _))) { let (ix, a) = (2, &card(kwc).s.abs[2]); if a.mask & wide != 0 { check(o, o, kwc, ix, a, g.ctrl(o)) } }
                if host == NO && g.o(o).zone == Zone::Board { let k = card(kwc); if k.s.mask & wide != 0 { for (ix, a) in k.s.abs.iter().enumerate() { check(o, o, kwc, ix, a, p) } } }
            }
            for m in &g.mods { if let M::Ab(c, ix) = m.m { if g.on_board(m.o) && g.o(m.o).ep == m.ep { check(m.o, m.o, c, ix as usize, &card(c).s.abs[ix as usize], g.ctrl(m.o)) } } }
            for p in 0..2 {
                for (v, hand) in [(&g.pl[p].trash, false), (&g.pl[p].hand, true)] { for &o in v.iter() { let c = g.c(o); if c.s.mask & bit != 0 { for (ix, a) in c.s.abs.iter().enumerate() { if (!hand && a.trash) || (hand && a.hand) { check(o, o, g.o(o).card, ix, a, p) } } } } }
            }
            // cards in the trash see what died with them, and their own death
            if let Ev::Die { .. } = e { for &o in &g.dying { let c = g.c(o); if !g.o(o).token && c.s.mask & bit != 0 { for (ix, a) in c.s.abs.iter().enumerate() { if a.trash { check(o, o, g.o(o).card, ix, a, g.o(o).owner as P) } } } } }
            // cards that watch for their own discard
            if let Ev::Discard { o, p } = e { let c = g.c(o); for (ix, a) in c.s.abs.iter().enumerate() { if !a.trash && !a.hand { check(o, o, g.o(o).card, ix, a, p) } } }
            if matches!(e, Ev::Play { .. }) { if let Ev::Play { o, p, .. } = e { if g.c(o).ty == Ty::Spell { let c = g.c(o); if c.s.mask & bit != 0 { for (ix, a) in c.s.abs.iter().enumerate() { if !a.trash && !a.delayed && !a.hand { check(o, o, g.o(o).card, ix, a, p) } } } } } }
        }
        let mut k = 0;
        while k < self.delayed.len() {
            let d = self.delayed[k].clone(); let a = &card(d.card).s.abs[d.ab as usize];
            let mut fire = None;
            if a.mask & bit != 0 { if let Some(f) = &a.on { fire = f(self, &Tc { me: d.src, via: d.src, p: d.p, info: &d.info }, &e) } }
            if let Some(info) = fire {
                let mut it = Item::new(IK::Trig, d.p, d.src, d.card); it.ab = d.ab; it.info = info; it.ep = self.o(d.src).ep;
                it.t = d.t.iter().map(|&o| Tgt { o, ep: if self.real(o) { self.o(o).ep } else { 0 }, slot: crate::play::OLD, at: Loc::None }).collect();
                hits.push(it);
                if d.once { self.delayed.remove(k); continue }
            }
            k += 1;
        }
        if hits.is_empty() { return }
        let first = match (e, self.show) { (Ev::Attack(_) | Ev::Defend(_), Some(s)) => s.att, _ => self.active };
        for q in [first, 1 - first] { for it in &hits { if it.p == q { self.push(it.clone()); } } }
    }
}

/// Builds a new game state ready for the mulligan.
pub fn setup(decks: [&Deck; 2], seed: u64, first: Option<P>) -> Result<G, String> {
    let mut g = G {
        objs: Vec::with_capacity(160), pl: Default::default(), board: vec![], bfs: vec![], mods: vec![], pmods: vec![], delayed: vec![], chain: vec![], chain_trig: false, prio: 0, passes: 0, show: None, show_ended: false,
        turn: 0, active: 0, first: 0, phase: Ph::Setup, sub: 0, extra_turns: vec![], dirty: false, winner: None, reason: "", rng: seed.wrapping_mul(0x9E3779B97F4A7C15) ^ 0xD1B54A32D192ED03, next_id: 0, dying: vec![], excess: [0; 2], conq_open: false, died_any: 0, named: 0, chosen_sf: [NO; 2], chosen: [0; 2], doomed: vec![], echo: false, kept: vec![],
        ans: vec![], cur: 0, remake: false, auto: 0, toll: (0, 0), lent: vec![], act_at: None, dec: None, ban: vec![], fizz: false, notes: vec![], quiet: false, order: false, depth: Default::default(), memo_on: Default::default(), memo: Default::default(), halt: 0, res: 0, lvl: 0, entered: vec![],
    };
    if g.rng == 0 { g.rng = 1 }
    for _ in 0..8 { g.rand(2); }
    let id = |n: &str| find(n).ok_or_else(|| format!("unknown card: {n}"));
    for p in 0..2 {
        let d = decks[p];
        let l = g.new_obj(id(&d.legend)?, p, Zone::Legend); g.pl[p].legends.push(l);
        // three at most, all different from each other and from the starting legend (Neeko)
        for n in &d.extra { let c = id(n)?; if card(c).ty != Ty::Legend { return Err(format!("not a legend: {n}")) } if *n == d.legend || g.pl[p].extra.contains(&c) { return Err(format!("extra legend twice: {n}")) } g.pl[p].extra.push(c) }
        if g.pl[p].extra.len() > 3 { return Err("more than 3 extra legends".into()) }
        let champ = id(&d.champion)?; let mut placed = false; g.chosen[p] = champ;
        for (n, k) in &d.main { let c = id(n)?; for _ in 0..*k { if c == champ && !placed { placed = true; let o = g.new_obj(c, p, Zone::Champion); g.pl[p].champ = Some(o) } else { let o = g.new_obj(c, p, Zone::Deck); g.pl[p].deck.push(o) } } }
        if !placed { let o = g.new_obj(champ, p, Zone::Champion); g.pl[p].champ = Some(o) }
        for (n, k) in &d.runes { let c = id(n)?; for _ in 0..*k { let o = g.new_obj(c, p, Zone::RuneDeck); g.pl[p].rdeck.push(o) } }
        let mut v = std::mem::take(&mut g.pl[p].deck); g.shuffle(&mut v); g.pl[p].deck = v;
        let mut v = std::mem::take(&mut g.pl[p].rdeck); g.shuffle(&mut v); g.pl[p].rdeck = v;
    }
    for p in 0..2 {
        let b = &decks[p].battlefields; if b.is_empty() { return Err("deck has no battlefields".into()) }
        let k = g.rand(b.len()); let o = g.new_obj(id(&b[k])?, p, Zone::Field); g.om(o).loc = Loc::Bf(p as u8);
        g.bfs.push(Bf { o, ctrl: 255, cont: 255, face: vec![], scored: [false; 2], under: vec![], conq_turn: [false; 2], played: [0; 2], units: [0; 2], died: [0; 2], mem: 0 });
    }
    g.first = match first { Some(p) => p, None => g.rand(2) }; g.active = g.first;
    for p in 0..2 { g.draw(p, 4); g.pl[p].drawn = 0 }
    g.phase = Ph::Mulligan(0);
    Ok(g)
}
