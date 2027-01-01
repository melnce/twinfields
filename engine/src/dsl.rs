//! Building blocks for card scripts. A script is plain data plus closures; the engine in `g`, `play`
//! and `flow` interprets it. Closures run against the live state and may ask for choices with `?`.
use crate::db::*;
use crate::g::*;

pub type Trig = Box<dyn Fn(&G, &Tc, &Ev) -> Option<Info> + Send + Sync>;
pub type Run = Box<dyn Fn(&mut G, &Item) -> R + Send + Sync>;
pub type Filt = Box<dyn Fn(&G, &Item, O) -> bool + Send + Sync>;
pub type Cond = Box<dyn Fn(&G, O) -> bool + Send + Sync>;
pub type Stat = Box<dyn Fn(&G, O, O, &mut Ch) + Send + Sync>;

/// Non-resource costs.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum X {
    /// Exhaust the source. 
    Exh, KillMe, Disempower, SpendMyBuff, Discard(u8), DiscardGear, DiscardSpell, Xp(i16), RecycleTrash(u8), RecycleTrashUnit, BanishTrashPerm,
    BanishTrashUnit, KillUnit, KillGear, KillPerm, KillMighty, KillAnimal, ExhUnit, ExhMighty, ReturnUnit, ReturnGear, SpendBuff, BanishMe, RecycleMe, ExhLegend, Burn(u8), ExhOther, KillShown, KillOtherPerm, BanishTrashAny, ReturnHere, KillHere,
}

pub enum TK { Own, Unit, Gear, Perm, Rune, Legend, Chain, Trash, Bf, Player, Card, Dest, Any }
pub struct Tg { pub min: u8, pub max: u8, pub k: TK, pub f: Vec<Filt>, pub same_loc: bool, pub prompt: &'static str, pub total: i16, pub free_from_hidden: bool, pub dep: bool, pub soft: bool, pub stay: bool }

/// Target builder: `u().enemy().bf()`.
pub fn tg(k: TK) -> Tg { Tg { min: 1, max: 1, k, f: vec![], same_loc: false, prompt: "", total: 0, free_from_hidden: false, dep: false, soft: false, stay: false } }
pub fn u() -> Tg { tg(TK::Unit) }
pub fn eu() -> Tg { u().enemy() }
pub fn fu() -> Tg { u().friendly() }
pub fn gear() -> Tg { tg(TK::Gear) }
pub fn perm() -> Tg { tg(TK::Perm) }
pub fn rune() -> Tg { tg(TK::Rune).friendly() }
pub fn spell() -> Tg { tg(TK::Chain).f(|g, _, o| g.chain_by(o).map_or(false, |x| x.kind == IK::Spell)) }
pub fn spell_or_ab() -> Tg { tg(TK::Chain) }
pub fn bf() -> Tg { tg(TK::Bf) }
pub fn trash() -> Tg { tg(TK::Trash) }
pub fn player() -> Tg { tg(TK::Player) }
pub fn legend() -> Tg { tg(TK::Legend) }
/// Anything that can be exhausted: permanents, runes, legends.
pub fn anything() -> Tg { tg(TK::Any) }
pub fn facedown() -> Tg { tg(TK::Card) }
/// Where the units chosen before go. Read it with `G::dest`.
pub fn dest() -> Tg { tg(TK::Dest).say("Choose where to move") }
impl Tg {
    pub fn f(mut self, f: impl Fn(&G, &Item, O) -> bool + Send + Sync + 'static) -> Tg { self.f.push(Box::new(f)); self }
    pub fn enemy(self) -> Tg { self.f(|g, i, o| g.ctrl_any(o) != i.p) }
    pub fn friendly(self) -> Tg { self.f(|g, i, o| g.ctrl_any(o) == i.p) }
    pub fn bf(self) -> Tg { self.f(|g, _, o| g.at_bf(o)) }
    pub fn base(self) -> Tg { self.f(|g, _, o| !g.at_bf(o)) }
    pub fn here(self) -> Tg { self.f(|g, i, o| g.loc(o) == g.here(i)) }
    pub fn other(self) -> Tg { self.f(|_, i, o| o != i.src) }
    pub fn mm(self, n: i16) -> Tg { self.f(move |g, _, o| g.might(o) <= n) }
    pub fn token(self) -> Tg { self.f(|g, _, o| g.o(o).token) }
    pub fn tag(self, t: &'static str) -> Tg { self.f(move |g, _, o| g.tag(o, t)) }
    pub fn kwd(self, k: Kw) -> Tg { self.f(move |g, _, o| g.kw(o, k) > 0) }
    pub fn mighty(self) -> Tg { self.f(|g, _, o| g.might(o) >= 5) }
    pub fn exhausted(self) -> Tg { self.f(|g, _, o| g.o(o).exhausted) }
    pub fn attacking(self) -> Tg { self.f(|g, _, o| g.o(o).role == 1) }
    pub fn equipment(self) -> Tg { self.f(|g, _, o| g.is_equipment(o)) }
    pub fn ty(self, t: Ty) -> Tg { self.f(move |g, _, o| g.c(o).is(t)) }
    pub fn ecost(self, n: i16) -> Tg { self.f(move |g, _, o| g.c(o).cost.e <= n) }
    /// "with cost no more than [n] and no more than [A]"
    pub fn cheap(self, n: i16) -> Tg { self.f(move |g, _, o| g.c(o).cost.e <= n && g.c(o).cost.n <= 1) }
    pub fn mine(self) -> Tg { self.f(|g, i, o| g.o(o).owner as P == i.p) }
    pub fn upto(mut self, n: u8) -> Tg { self.min = 0; self.max = n; self }
    pub fn any(self) -> Tg { self.upto(99) }
    pub fn n(mut self, n: u8) -> Tg { self.min = n; self.max = n; self }
    /// Chosen only if there is something to choose; the rest of the effect still happens.
    /// Each target must still be where it was chosen.
    pub fn stay(mut self) -> Tg { self.stay = true; self }
    pub fn soft(mut self) -> Tg { self.soft = true; self }
    pub fn same(mut self) -> Tg { self.same_loc = true; self }
    pub fn total(mut self, n: i16) -> Tg { self.total = n; self }
    /// The filter looks at targets chosen before this one.
    pub fn dep(mut self) -> Tg { self.dep = true; self }
    /// Not limited to the battlefield when played from Hidden.
    pub fn free(mut self) -> Tg { self.free_from_hidden = true; self }
    pub fn auto_prompt(&self) -> &'static str { match self.k { TK::Unit => "Choose a unit", TK::Gear => "Choose a gear", TK::Perm | TK::Own => "Choose a permanent", TK::Rune => "Choose a rune", TK::Legend => "Choose a legend", TK::Chain => "Choose a spell or ability", TK::Trash => "Choose a card in a trash", TK::Bf => "Choose a battlefield", TK::Player => "Choose a player", TK::Card => "Choose a facedown card", TK::Dest => "Choose where to move", TK::Any => "Choose a card on the board" } }
    pub fn say(mut self, s: &'static str) -> Tg { self.prompt = s; self }
    /// Differs from the targets already chosen for earlier slots.
    pub fn distinct(self) -> Tg { self.dep().f(|_, i, o| !i.t.iter().any(|t| t.o == o)) }
}

pub struct Ab {
    pub on: Option<Trig>, pub mask: u64,
    /// Activated: 0 = main phase only, 1 = Action, 2 = Reaction.
    pub act: Option<u8>,
    pub may: bool, pub tg: Vec<Tg>, pub cost: Cost, pub x: Vec<X>, pub cond: Option<Cond>,
    pub once: bool, pub eff: bool, pub trash: bool, pub hand: bool, pub delayed: bool, pub granted: Option<Box<dyn Fn(&G, O, O) -> bool + Send + Sync>>,
    pub run: Option<Run>, pub modes: Vec<Mode>, pub modes_once: bool, pub text: &'static str,
    /// Simple resource ability usable by the automatic payer.
    pub add: Option<Cost>, pub restr: u8,
    pub cost_f: Option<Box<dyn Fn(&G, &Item, &mut Cost) + Send + Sync>>,
    pub empower: bool, pub equip: bool, pub repeat: Option<Cost>, pub anyone: bool,
    /// Checked when a trigger is finalized, with its info.
    pub ok: Option<Box<dyn Fn(&G, &Item) -> bool + Send + Sync>>,
}
pub struct Mode { pub text: &'static str, pub tg: Vec<Tg>, pub run: Run, pub cond: Option<Cond> }
pub fn mode(text: &'static str, tg: Vec<Tg>, run: impl Fn(&mut G, &Item) -> R + Send + Sync + 'static) -> Mode { Mode { text, tg, run: Box::new(run), cond: None } }

pub fn ab() -> Ab {
    Ab { on: None, mask: 0, act: None, may: false, tg: vec![], cost: Cost::default(), x: vec![], cond: None, once: false, eff: false, trash: false, hand: false, delayed: false,
        granted: None, run: None, modes: vec![], modes_once: false, text: "", add: None, restr: 0, cost_f: None, empower: false, equip: false, repeat: None, anyone: false, ok: None }
}
/// Triggered ability.
pub fn on(t: (u64, Trig)) -> Ab { Ab { mask: t.0, on: Some(t.1), ..ab() } }
/// Activated abilities: main phase, [Action], [Reaction].
pub fn act() -> Ab { Ab { act: Some(0), ..ab() } }
pub fn action() -> Ab { Ab { act: Some(1), ..ab() } }
pub fn reaction() -> Ab { Ab { act: Some(2), ..ab() } }
/// A delayed ability, only created by `G::delay`.
pub fn delayed(t: (u64, Trig)) -> Ab { Ab { mask: t.0, on: Some(t.1), delayed: true, ..ab() } }
/// "[Equip]" with a cost that isn't only resources.
pub fn equips() -> Ab { let mut a = act().t(u().friendly().say("Choose a unit to equip")).text("Equip").run(|g, i| { if let (Some(e), Some(u)) = (g.me(i), i.a()) { g.attach(e, u); } Ok(()) }); a.equip = true; a }
/// "[Empower]" with a cost that isn't only resources.
pub fn empowers() -> Ab { let mut a = act().when(|g, o| g.o(o).emp == 0).text("Empower").run(|g, i| { if g.o(i.src).ep == i.ep { g.empower(i.src, i.p) } Ok(()) }); a.empower = true; a }
/// Exhaust: add resources.
pub fn adds(c: Cost) -> Ab { Ab { act: Some(2), x: vec![X::Exh], add: Some(c), run: Some(Box::new(move |g, i| { g.add_pool(i.p, &c, 0); Ok(()) })), ..ab() } }
impl Ab {
    pub fn may(mut self) -> Ab { self.may = true; self }
    pub fn t(mut self, t: Tg) -> Ab { self.tg.push(t); self }
    pub fn cost(mut self, e: i16, p: &[u8]) -> Ab { self.cost = Cost::pw(e, p); self }
    pub fn x(mut self, x: X) -> Ab { self.x.push(x); self }
    pub fn exh(self) -> Ab { self.x(X::Exh) }
    pub fn when(mut self, f: impl Fn(&G, O) -> bool + Send + Sync + 'static) -> Ab {
        self.cond = Some(match self.cond.take() { None => Box::new(f), Some(c) => Box::new(move |g, o| c(g, o) && f(g, o)) }); self
    }
    pub fn at_bf(self) -> Ab { self.when(|g, o| g.at_bf(o)) }
    pub fn empd(self) -> Ab { self.when(|g, o| g.o(o).emp > 0) }
    pub fn level(self, n: i16) -> Ab { self.when(move |g, o| g.pl[g.ctrl(o)].xp >= n) }
    pub fn legion(self) -> Ab { if self.on.is_none() { return self.when(|g, o| g.pl[g.ctrl(o)].played >= 1) } self.when(|g, o| g.legion(g.ctrl(o), o)) }
    pub fn ok(mut self, f: impl Fn(&G, &Item) -> bool + Send + Sync + 'static) -> Ab { self.ok = Some(Box::new(f)); self }
    pub fn anyone(mut self) -> Ab { self.anyone = true; self }
    pub fn once(mut self) -> Ab { self.once = true; self }
    /// Belongs to the effect text of an Equipment: active while attached, "me" is the unit.
    pub fn eff(mut self) -> Ab { self.eff = true; self }
    pub fn in_trash(mut self) -> Ab { self.trash = true; self }
    pub fn in_hand(mut self) -> Ab { self.hand = true; self }
    pub fn grant(mut self, f: impl Fn(&G, O, O) -> bool + Send + Sync + 'static) -> Ab { self.granted = Some(Box::new(f)); self }
    pub fn run(mut self, f: impl Fn(&mut G, &Item) -> R + Send + Sync + 'static) -> Ab { self.run = Some(Box::new(f)); self }
    pub fn modes(mut self, m: Vec<Mode>) -> Ab { self.modes = m; self }
    /// "choose one that hasn't been chosen this turn"
    pub fn fresh_modes(mut self, m: Vec<Mode>) -> Ab { self.modes = m; self.modes_once = true; self }
    pub fn text(mut self, t: &'static str) -> Ab { self.text = t; self }
    pub fn restr(mut self, r: u8) -> Ab { self.restr = r; if let Some(c) = self.add { self.run = Some(Box::new(move |g, i| { g.add_pool(i.p, &c, r); Ok(()) })) } self }
    pub fn costf(mut self, f: impl Fn(&G, &Item, &mut Cost) + Send + Sync + 'static) -> Ab { self.cost_f = Some(Box::new(f)); self }
}

/// An additional cost of playing a card, paid during finalization.
pub struct Extra { pub optional: bool, pub cost: Cost, pub x: Vec<X>, pub free: bool, pub less: Cost, pub cond: Option<Cond>, pub text: &'static str, pub many: bool, pub kind: ExK }
#[derive(PartialEq, Clone, Copy)]
pub enum ExK { Normal, Ready }
pub fn opt(text: &'static str) -> Extra { Extra { optional: true, cost: Cost::default(), x: vec![], free: false, less: Cost::default(), cond: None, text, many: false, kind: ExK::Normal } }
pub fn must(text: &'static str) -> Extra { Extra { optional: false, ..opt(text) } }
impl Extra {
    pub fn cost(mut self, e: i16, p: &[u8]) -> Extra { self.cost = Cost::pw(e, p); self }
    pub fn x(mut self, x: X) -> Extra { self.x.push(x); self }
    /// Paying it removes the base cost.
    pub fn free(mut self) -> Extra { self.free = true; self }
    /// Paying it reduces the cost.
    pub fn less(mut self, e: i16, p: &[u8]) -> Extra { self.less = Cost::pw(e, p); self }
    /// Can be paid any number of times.
    pub fn many(mut self) -> Extra { self.many = true; self }
    pub fn when(mut self, f: impl Fn(&G, O) -> bool + Send + Sync + 'static) -> Extra { self.cond = Some(Box::new(f)); self }
}

/// What is being paid for, seen by cost modifiers.
pub struct Pc<'a> { pub p: P, pub o: O, pub ty: Option<Ty>, pub item: &'a Item }

#[derive(Default)]
pub struct Script {
    pub abs: Vec<Ab>, pub mask: u64,
    /// Effect of a spell.
    pub tg: Vec<Tg>, pub run: Option<Run>, pub modes: Vec<Mode>, pub nmodes: u8,
    /// Continuous effects of a permanent, legend or battlefield on any unit or gear. (g, me, target, characteristics)
    pub stat: Option<Stat>, 
    /// Like `stat`, applied last: may look at the target's Might.
    pub stat2: Option<Stat>,
    /// Like `stat`, from effect text while attached; "me" is the unit.
    pub estat: Option<Stat>,
    pub cost: Option<Box<dyn Fn(&G, O, &Pc, &mut Cost) + Send + Sync>>,
    pub self_cost: Option<Box<dyn Fn(&G, O, &Pc, &mut Cost) + Send + Sync>>,
    pub extra: Vec<Extra>,
    pub ready: Option<Box<dyn Fn(&G, O, O, &Item) -> bool + Send + Sync>>,
    pub self_ready: Option<Box<dyn Fn(&G, O, &Item) -> bool + Send + Sync>>,
    pub place: Option<Box<dyn Fn(&G, O, u8) -> bool + Send + Sync>>,
    pub give_place: Option<Box<dyn Fn(&G, O, O, u8) -> bool + Send + Sync>>,
    pub only_place: Option<Box<dyn Fn(&G, O, Loc) -> bool + Send + Sync>>,
    pub can_play: Option<Cond>,
    pub bonus: Option<Box<dyn Fn(&G, O, &Item, O) -> i16 + Send + Sync>>,
    pub save: Option<Box<dyn Fn(&mut G, O, O, O) -> R<bool> + Send + Sync>>,
    pub show: Option<Filt>, pub as_play: Option<Run>, pub repeat_x: Vec<X>,
    /// Play this from the trash for a cost when the condition holds.
    pub trash_play: Option<(Cost, Cond)>,
    /// Extra [Repeat] costs: printed ones beyond the first, or given to spells by a permanent. (g, me, item)
    /// What opponents pay to move n units to this battlefield at the same time.
    pub tax: Option<fn(i16) -> Cost>,
    pub reps: Vec<Cost>, pub gives_rep: Option<Box<dyn Fn(&G, O, &Item) -> Option<Cost> + Send + Sync>>,
    pub flag: u32, pub flag2: u32,
    pub gives_accel: Option<Box<dyn Fn(&G, O, O) -> bool + Send + Sync>>,
}
pub mod flag2 {
    pub const AMBUSH_ENEMY: u32 = 1;
    pub const CHEAP_OPTIONAL: u32 = 2;
    pub const ENTERS_EXHAUSTED: u32 = 4;
    pub const BARON: u32 = 8; // adds the Baron Pit and enters there
    pub const NO_REVEAL: u32 = 16; // enemy Hidden cards can't be played here
    pub const ALL_EXH: u32 = 32; // Heimerdinger, Inventor
    pub const NOCTURNE: u32 = 64;
    pub const TIE_RECALL: u32 = 128; // Symbol of the Solari
    pub const UNIQUE_MODES: u32 = 256; // Curtain Call
    pub const GOLD_PLUS: u32 = 512; // Renata Glasc, Chem-Baroness
    pub const MAKES_MECH: u32 = 1024; // Experimental Hexplate
    pub const COPY_TEXT: u32 = 2048; // Svellsongur
    pub const REPEAT_LESS: u32 = 4096; // Marai Spire
    pub const DRAW_FOR_POINT: u32 = 1 << 13; // Otterpus
    pub const NO_UNIT_AWAKEN: u32 = 1 << 14; // Firebrand Raider
    pub const NAMED_LOCK: u32 = 1 << 15; // Fallen Feline
    pub const GEAR_LESS: u32 = 1 << 16; // Orianna, Mechanical Marvel
    pub const SONG: u32 = 1 << 17; // Seraphine, Starry-Eyed Songstress
    pub const COPIER: u32 = 1 << 18; // Shady Spectacles
}
/// Rules switches looked up by the engine.
pub mod flag {
    pub const NO_POINTS_OPP: u32 = 1; // Tianna
    pub const NO_PLAY_HERE: u32 = 2; // Rockfall Path
    pub const OPP_BASE_ONLY: u32 = 4; // Mageseeker Warden
    pub const NO_MOVE_BASE: u32 = 8; // Minotaur Reckoner
    pub const NO_LEAVE_TO_BASE: u32 = 16; // Vilemaw's Lair
    pub const ANY_MOVE_HERE: u32 = 32; // Baron Pit
    pub const NO_SCORE_EARLY: u32 = 64; // Forgotten Monument
    pub const MORE_POINTS: u32 = 128; // Aspirant's Climb
    pub const LETHAL_ANY: u32 = 256; // Elder Dragon
    pub const EXTRA_DEATHKNELL: u32 = 512; // Karthus
    pub const EXTRA_CONQUER: u32 = 1024; // Red Brambleback
    pub const EXTRA_HOLD: u32 = 2048; // Blue Sentinel
    pub const EXTRA_DK_HERE: u32 = 4096; // Detonation Amplifier
    pub const NO_TEMP_HERE: u32 = 8192; // LeBlanc, Everywhere
    pub const IGNORE_DEFLECT: u32 = 1 << 14; // on spells
    pub const NO_COUNTER: u32 = 1 << 15;
    pub const SKIP_DRAW: u32 = 1 << 16;
    pub const PLAY_TRASH: u32 = 1 << 17;
    pub const TRASH_BANISH: u32 = 1 << 18;
    pub const NO_AWAKEN: u32 = 1 << 19;
    pub const EARLY_DRAW: u32 = 1 << 20; // Otterpus
    pub const BANISH_SELF: u32 = 1 << 21; // spells that banish themselves
    pub const EXTRA_HIDE: u32 = 1 << 22;
    pub const MULTI_BUFF: u32 = 1 << 23;
    pub const CHEAP_HIDE: u32 = 1 << 24;
    pub const MULTI_EMP3: u32 = 1 << 25;
    pub const ONE_CHANNEL: u32 = 1 << 26;
    pub const EXTRA_CHANNEL: u32 = 1 << 27;
    pub const TOKENS_READY: u32 = 1 << 28;
    pub const HERE_IGNORE_DEFLECT: u32 = 1 << 29;
    pub const UNCOUNTERABLE_EMP: u32 = 1 << 30; // Mel, Newly Awakened
    pub const IGNORE_TANK: u32 = 1 << 31; // Dune Surfer
}

/// Starts a permanent, legend or battlefield script.
pub fn s() -> Script { Script::default() }
/// Starts a spell script with one effect.
pub fn sp(tg: Vec<Tg>, run: impl Fn(&mut G, &Item) -> R + Send + Sync + 'static) -> Script { Script { tg, run: Some(Box::new(run)), ..s() } }
pub fn sp_modes(n: u8, modes: Vec<Mode>) -> Script { Script { modes, nmodes: n, ..s() } }
impl Script {
    pub fn a(mut self, a: Ab) -> Script { self.mask |= a.mask; self.abs.push(a); self }
    pub fn stat(mut self, f: impl Fn(&G, O, O, &mut Ch) + Send + Sync + 'static) -> Script { self.stat = Some(Box::new(f)); self }
    pub fn stat2(mut self, f: impl Fn(&G, O, O, &mut Ch) + Send + Sync + 'static) -> Script { self.stat2 = Some(Box::new(f)); self }
    pub fn estat(mut self, f: impl Fn(&G, O, O, &mut Ch) + Send + Sync + 'static) -> Script { self.estat = Some(Box::new(f)); self }
    /// Continuous effect on itself only.
    pub fn me(self, f: impl Fn(&G, O, &mut Ch) + Send + Sync + 'static) -> Script { self.stat(move |g, m, t, c| if m == t { f(g, m, c) }) }
    pub fn eme(self, f: impl Fn(&G, O, &mut Ch) + Send + Sync + 'static) -> Script { self.estat(move |g, m, t, c| if m == t { f(g, m, c) }) }
    pub fn cost(mut self, f: impl Fn(&G, O, &Pc, &mut Cost) + Send + Sync + 'static) -> Script { self.cost = Some(Box::new(f)); self }
    pub fn my_cost(mut self, f: impl Fn(&G, O, &Pc, &mut Cost) + Send + Sync + 'static) -> Script { self.self_cost = Some(Box::new(f)); self }
    pub fn extra(mut self, e: Extra) -> Script { self.extra.push(e); self }
    /// Units that enter ready because of this permanent. (g, me, unit, item)
    pub fn ready(mut self, f: impl Fn(&G, O, O, &Item) -> bool + Send + Sync + 'static) -> Script { self.ready = Some(Box::new(f)); self }
    pub fn i_ready(mut self, f: impl Fn(&G, O, &Item) -> bool + Send + Sync + 'static) -> Script { self.self_ready = Some(Box::new(f)); self }
    /// Extra battlefields this unit may be played to.
    pub fn place(mut self, f: impl Fn(&G, O, u8) -> bool + Send + Sync + 'static) -> Script { self.place = Some(Box::new(f)); self }
    pub fn give_place(mut self, f: impl Fn(&G, O, O, u8) -> bool + Send + Sync + 'static) -> Script { self.give_place = Some(Box::new(f)); self }
    pub fn only_place(mut self, f: impl Fn(&G, O, Loc) -> bool + Send + Sync + 'static) -> Script { self.only_place = Some(Box::new(f)); self }
    pub fn can_play(mut self, f: impl Fn(&G, O) -> bool + Send + Sync + 'static) -> Script { self.can_play = Some(Box::new(f)); self }
    /// Bonus Damage. (g, me, item dealing it, damaged unit)
    pub fn bonus(mut self, f: impl Fn(&G, O, &Item, O) -> i16 + Send + Sync + 'static) -> Script { self.bonus = Some(Box::new(f)); self }
    /// Death replacement. (g, me, via, dying) returns true if the death was replaced.
    pub fn save(mut self, f: impl Fn(&mut G, O, O, O) -> R<bool> + Send + Sync + 'static) -> Script { self.save = Some(Box::new(f)); self }
    pub fn show(mut self, f: impl Fn(&G, &Item, O) -> bool + Send + Sync + 'static) -> Script { self.show = Some(Box::new(f)); self }
    pub fn as_play(mut self, f: impl Fn(&mut G, &Item) -> R + Send + Sync + 'static) -> Script { self.as_play = Some(Box::new(f)); self }
    pub fn repeat_x(mut self, x: X) -> Script { self.repeat_x.push(x); self }
    pub fn trash_play(mut self, e: i16, p: &[u8], f: impl Fn(&G, O) -> bool + Send + Sync + 'static) -> Script { self.trash_play = Some((Cost::pw(e, p), Box::new(f))); self }
    pub fn tax(mut self, f: fn(i16) -> Cost) -> Script { self.tax = Some(f); self }
    pub fn reps(mut self, e: i16, p: &[u8]) -> Script { self.reps.push(Cost::pw(e, p)); self }
    pub fn gives_rep(mut self, f: impl Fn(&G, O, &Item) -> Option<Cost> + Send + Sync + 'static) -> Script { self.gives_rep = Some(Box::new(f)); self }
    pub fn flag2(mut self, f: u32) -> Script { self.flag2 |= f; self }
    pub fn gives_accel(mut self, f: impl Fn(&G, O, O) -> bool + Send + Sync + 'static) -> Script { self.gives_accel = Some(Box::new(f)); self }
    pub fn flag(mut self, f: u32) -> Script { self.flag |= f; self }
}

// ---- trigger conditions ----
macro_rules! trig { ($m:expr, $f:expr) => { ev($m, $f) } }
/// Any event matching a closure.
pub fn ev(mask: u64, f: impl Fn(&G, &Tc, &Ev) -> Option<Info> + Send + Sync + 'static) -> (u64, Trig) { (mask, Box::new(f)) }
fn inf() -> Option<Info> { Some(Info::default()) }
/// "When you play me"
pub fn play_me() -> (u64, Trig) { trig!(E_PLAY, |g, c, e| if let Ev::Play { o, .. } = *e { if o == c.me { Info::at(g, o) } else { None } } else { None }) }
pub fn attack() -> (u64, Trig) { trig!(E_ATT, |g, c, e| if matches!(*e, Ev::Attack(o) if o == c.me) { Info::at(g, c.me) } else { None }) }
pub fn defend() -> (u64, Trig) { trig!(E_DEF, |g, c, e| if matches!(*e, Ev::Defend(o) if o == c.me) { Info::at(g, c.me) } else { None }) }
pub fn att_def() -> (u64, Trig) { trig!(E_ATT | E_DEF, |g, c, e| if matches!(*e, Ev::Attack(o) | Ev::Defend(o) if o == c.me) { Info::at(g, c.me) } else { None }) }
/// "When I conquer"
pub fn conquer() -> (u64, Trig) { trig!(E_CONQ, |g, c, e| if let Ev::Conquer { p, bf } = *e { if p == c.p && g.loc(c.me) == Loc::Bf(bf) { Info::at(g, c.me) } else { None } } else { None }) }
pub fn hold() -> (u64, Trig) { trig!(E_HOLD, |g, c, e| if let Ev::Hold { p, bf } = *e { if p == c.p && g.loc(c.me) == Loc::Bf(bf) { Info::at(g, c.me) } else { None } } else { None }) }
pub fn conq_hold() -> (u64, Trig) { trig!(E_CONQ | E_HOLD, |g, c, e| match *e { Ev::Hold { p, bf } | Ev::Conquer { p, bf } if p == c.p && g.loc(c.me) == Loc::Bf(bf) => Info::at(g, c.me), _ => None }) }
/// "When you conquer / hold" (legends, gear)
pub fn you_conquer() -> (u64, Trig) { trig!(E_CONQ, |_, c, e| match *e { Ev::Conquer { p, bf } if p == c.p => Some(Info { loc: Loc::Bf(bf), ..Info::default() }), _ => None }) }
pub fn you_hold() -> (u64, Trig) { trig!(E_HOLD, |_, c, e| match *e { Ev::Hold { p, bf } if p == c.p => Some(Info { loc: Loc::Bf(bf), ..Info::default() }), _ => None }) }
pub fn you_conq_hold() -> (u64, Trig) { trig!(E_CONQ | E_HOLD, |_, c, e| match *e { Ev::Conquer { p, bf } | Ev::Hold { p, bf } if p == c.p => Some(Info { loc: Loc::Bf(bf), ..Info::default() }), _ => None }) }
/// "When you conquer / hold here" (battlefields and [Deploy] gear)
pub fn conquer_here() -> (u64, Trig) { trig!(E_CONQ, |g, c, e| match *e { Ev::Conquer { p, bf } if g.loc(c.me) == Loc::Bf(bf) && (g.is_bf(c.me) || p == c.p) => Some(Info { loc: Loc::Bf(bf), p: p as u8, ..Info::default() }), _ => None }) }
pub fn hold_here() -> (u64, Trig) { trig!(E_HOLD, |g, c, e| match *e { Ev::Hold { p, bf } if g.loc(c.me) == Loc::Bf(bf) && (g.is_bf(c.me) || p == c.p) => Some(Info { loc: Loc::Bf(bf), p: p as u8, ..Info::default() }), _ => None }) }
/// "When you defend here" for battlefields.
pub fn defend_here() -> (u64, Trig) { trig!(E_COMBAT, |g, c, e| match *e { Ev::CombatStart { bf, def, .. } if g.loc(c.me) == Loc::Bf(bf) => Some(Info { loc: Loc::Bf(bf), p: def as u8, ..Info::default() }), _ => None }) }
/// "When I move" and "When I move to a battlefield". Info.loc is the origin.
pub fn moved() -> (u64, Trig) { trig!(E_MOVE, |g, c, e| match *e { Ev::Move { o, from, to, .. } if o == c.me => Some(Info { loc: from, o, ep: g.o(o).ep, x: if let Loc::Bf(b) = to { b as i16 } else { -1 }, ..Info::default() }), _ => None }) }
pub fn moved_bf() -> (u64, Trig) { trig!(E_MOVE, |g, c, e| match *e { Ev::Move { o, from, to: Loc::Bf(_), .. } if o == c.me => Some(Info { loc: from, o, ep: g.o(o).ep, ..Info::default() }), _ => None }) }
/// "When a unit moves from here" (battlefields). Info.o is the unit.
pub fn moved_from_here() -> (u64, Trig) { trig!(E_MOVE, |g, c, e| match *e { Ev::Move { o, from, .. } if g.loc(c.me) == from => Some(Info { loc: from, o, ep: g.o(o).ep, p: g.ctrl(o) as u8, ..Info::default() }), _ => None }) }
/// "At the start of each player's first Beginning Phase"
pub fn first_begin() -> (u64, Trig) { trig!(E_BEGIN, |g, _, e| match *e { Ev::Begin(p) if g.pl[p].turns == 1 => Some(Info { p: p as u8, ..Info::default() }), _ => None }) }
/// "When you stun an enemy unit"
pub fn you_stun() -> (u64, Trig) { trig!(E_STUN, |g, c, e| match *e { Ev::Stun(o, p) if p == c.p && g.ctrl(o) != c.p => Info::at(g, o), _ => None }) }
/// "When you play a card" (not tokens).
pub fn you_card(f: impl Fn(&G, &Tc, O, &Ev) -> bool + Send + Sync + 'static) -> (u64, Trig) { you_play(move |g, c, o, e| matches!(e, Ev::Play { tok: false, .. }) && f(g, c, o, e)) }
/// [Deathknell]. Info.n is the last Might, Info.x is 1 if it died alone.
pub fn die() -> (u64, Trig) { trig!(E_DIE, |g, c, e| match *e { Ev::Die { o, .. } if o == c.me => Info::dead(g, o), _ => None }) }
/// The object in the info dies ("When it dies this turn").
pub fn that_dies() -> (u64, Trig) { trig!(E_DIE, |g, c, e| match *e { Ev::Die { o, .. } if o == c.info.o && g.o(o).ep == c.info.ep => Info::dead(g, o), _ => None }) }
/// "At end of turn" for delayed abilities; keeps the info.
pub fn at_end() -> (u64, Trig) { trig!(E_END, |_, c, _| Some(*c.info)) }
/// "At the start of your next Main Phase" for delayed abilities; keeps the info.
pub fn next_main() -> (u64, Trig) { trig!(E_MAIN, |_, c, e| match *e { Ev::Main(p) if p == c.p => Some(*c.info), _ => None }) }
/// "When (another) friendly unit dies"
pub fn friend_dies() -> (u64, Trig) { trig!(E_DIE, |g, c, e| match *e { Ev::Die { o, .. } if o != c.me && g.ctrl(o) == c.p && g.is_unit(o) => Info::dead(g, o), _ => None }) }
pub fn begin() -> (u64, Trig) { trig!(E_BEGIN, |_, c, e| if matches!(*e, Ev::Begin(p) if p == c.p) { inf() } else { None }) }
pub fn end_turn() -> (u64, Trig) { trig!(E_END, |_, c, e| if matches!(*e, Ev::End(p) if p == c.p) { inf() } else { None }) }
pub fn any_end() -> (u64, Trig) { trig!(E_END, |_, _, _| inf()) }
pub fn start_main() -> (u64, Trig) { trig!(E_MAIN, |_, c, e| if matches!(*e, Ev::Main(p) if p == c.p) { inf() } else { None }) }
/// "When you play a ..." Info.o is the card.
pub fn you_play(f: impl Fn(&G, &Tc, O, &Ev) -> bool + Send + Sync + 'static) -> (u64, Trig) {
    trig!(E_PLAY, move |g, c, e| match *e { Ev::Play { o, p, .. } if p == c.p && f(g, c, o, e) => Info::at(g, o), _ => None })
}
pub fn you_play_unit() -> (u64, Trig) { you_play(|g, _, o, _| g.is_unit(o)) }
pub fn you_play_spell() -> (u64, Trig) { you_play(|g, _, o, _| g.c(o).ty == Ty::Spell) }
pub fn win_combat() -> (u64, Trig) { trig!(E_WIN, |g, c, e| match *e { Ev::Win { p, bf } if p == c.p && g.loc(c.me) == Loc::Bf(bf) && g.o(c.me).role != 0 => Info::at(g, c.me), _ => None }) }
pub fn you_win_combat() -> (u64, Trig) { trig!(E_WIN, |_, c, e| match *e { Ev::Win { p, bf } if p == c.p => Some(Info { loc: Loc::Bf(bf), ..Info::default() }), _ => None }) }
pub fn readied_me() -> (u64, Trig) { trig!(E_READY, |g, c, e| if matches!(*e, Ev::Ready(o, _) if o == c.me) { Info::at(g, c.me) } else { None }) }
pub fn exhausted_me() -> (u64, Trig) { trig!(E_EXH, |g, c, e| if matches!(*e, Ev::Exhaust(o) if o == c.me) { Info::at(g, c.me) } else { None }) }
pub fn empowered_me() -> (u64, Trig) { trig!(E_EMP, |g, c, e| if matches!(*e, Ev::Empower(o, _) if o == c.me) { Info::at(g, c.me) } else { None }) }
pub fn discarded_me() -> (u64, Trig) { trig!(E_DISC, |g, c, e| if matches!(*e, Ev::Discard { o, .. } if o == c.me) { Info::at(g, c.me) } else { None }) }
