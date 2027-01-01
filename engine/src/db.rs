//! Static card data, parsed once from the embedded JSON.
use crate::dsl::Script;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

pub type CardId = u16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ty { Unit, Gear, Spell, Legend, Battlefield, Rune }

/// Power pips are bit masks of the domains that can pay them: fury 1, calm 2, mind 4, body 8, chaos 16, order 32.
pub const ANY: u8 = 63;
pub const DOMAINS: [&str; 6] = ["fury", "calm", "mind", "body", "chaos", "order"];
pub const FURY: u8 = 1;
pub const CALM: u8 = 2;
pub const MIND: u8 = 4;
pub const BODY: u8 = 8;
pub const CHAOS: u8 = 16;
pub const ORDER: u8 = 32;

/// A cost in energy and power pips. Fixed size so it can be copied freely.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Cost { pub e: i16, pub n: u8, pub p: [u8; 10] }
impl Cost {
    pub fn e(e: i16) -> Cost { Cost { e, ..Default::default() } }
    pub fn pw(e: i16, p: &[u8]) -> Cost { let mut c = Cost::e(e); for &x in p { c.pip(x) } c }
    pub fn pip(&mut self, m: u8) { if (self.n as usize) < 10 { self.p[self.n as usize] = m; self.n += 1; } }
    pub fn add(&mut self, o: &Cost) { self.e += o.e; for i in 0..o.n as usize { self.pip(o.p[i]) } }
    pub fn pips(&self) -> &[u8] { &self.p[..self.n as usize] }
    /// Removes one pip a discount of `m` may reduce. [A] discounts take any pip.
    pub fn less_pip(&mut self, m: u8) -> bool {
        for i in 0..self.n as usize {
            if self.p[i] & m != 0 {
                for j in i..self.n as usize - 1 { self.p[j] = self.p[j + 1] }
                self.n -= 1;
                return true;
            }
        }
        false
    }
    pub fn less_e(&mut self, n: i16, min: i16) { if self.e > min { self.e = (self.e - n).max(min) } }
    pub fn zero(&self) -> bool { self.e <= 0 && self.n == 0 }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Kw { Accelerate, Action, Ambush, Assault, Backline, Deflect, Deploy, Disarm, Ganking, Hidden, Hunt, QuickDraw, Reaction, Shield, Tank, Temporary, Unique, Vision, Weaponmaster }
pub const NKW: usize = 19;
pub const KW_NAMES: [&str; NKW] = ["Accelerate", "Action", "Ambush", "Assault", "Backline", "Deflect", "Deploy", "Disarm", "Ganking", "Hidden", "Hunt", "Quick-Draw", "Reaction", "Shield", "Tank", "Temporary", "Unique", "Vision", "Weaponmaster"];

#[derive(Deserialize, Default)]
struct RawCost { e: i16, p: Vec<u8> }
impl RawCost { fn c(&self) -> Cost { Cost::pw(self.e, &self.p) } }

#[derive(Deserialize)]
struct Raw {
    id: String, name: String, ty: String, sup: String, dom: u8, e: i16, p: Vec<u8>, m: i16, b: i16,
    tags: Vec<String>, kw: HashMap<String, i8>, rest: Vec<String>, text: String, banned: bool,
    #[serde(default)] equip: Option<RawCost>, #[serde(default)] repeat: Option<RawCost>,
    #[serde(default)] flow: Option<RawCost>, #[serde(default)] empower: Option<RawCost>,
    #[serde(default)] ekw: HashMap<String, i8>, #[serde(default)] erest: Vec<String>, #[serde(default)] etext: String,
}

pub struct Card {
    pub id: String, pub name: String, pub ty: Ty, pub champion: bool, pub signature: bool, pub token: bool,
    pub dom: u8, pub cost: Cost, pub might: i16, pub bonus: i16, pub tags: Vec<String>,
    pub kw: [i8; NKW], pub ekw: [i8; NKW], pub text: String, pub etext: String, pub banned: bool,
    pub equip: Option<Cost>, pub repeat: Option<Cost>, pub flow: Option<Cost>, pub empower: Option<Cost>,
    /// Lines of rules text that need a script.
    pub rest: Vec<String>,
    pub supported: bool,
    pub s: Script,
}
impl Card {
    /// Patched Porobot is the only card printed as both a unit and a gear (rule 178); the card data lists one type.
    pub fn dual(&self) -> bool { self.id == "VEN-058" }
    pub fn gear(&self) -> bool { self.ty == Ty::Gear || self.dual() }
    pub fn is(&self, t: Ty) -> bool { self.ty == t || (t == Ty::Gear && self.dual()) }
    pub fn tag(&self, t: &str) -> bool { self.tags.iter().any(|x| x == t) } }

#[derive(Deserialize, Clone, Debug)]
pub struct Deck {
    #[serde(default)] pub id: String, #[serde(default)] pub name: String,
    pub legend: String, pub champion: String, pub battlefields: Vec<String>,
    pub runes: Vec<(String, u8)>, pub main: Vec<(String, u8)>, #[serde(default)] pub side: Vec<(String, u8)>,
    /// Up to 3 more legends, chosen with the deck for Neeko, Blending In.
    #[serde(default)] pub extra: Vec<String>,
    #[serde(default)] pub source: String, #[serde(default)] pub event: String, #[serde(default)] pub placement: String,
}

pub struct Db { pub cards: Vec<Card>, pub by_name: HashMap<String, CardId>, pub decks: Vec<Deck>, pub tok: Tokens, pub tags: Vec<String> }

/// Ids of the tokens the rules refer to (rule 187).
#[derive(Default, Clone, Copy)]
pub struct Tokens { pub recruit: u16, pub sprite: u16, pub soldier: u16, pub mech: u16, pub gold: u16, pub reflection: u16, pub bird: u16, pub brush: u16, pub baron: u16, pub tentacle: u16, pub clone: u16, pub bomb: u16, pub kw: u16 }

fn kws(m: &HashMap<String, i8>) -> [i8; NKW] {
    let mut r = [0; NKW];
    for (k, v) in m { if let Some(i) = KW_NAMES.iter().position(|x| x == k) { r[i] = *v } }
    r
}

static DB: OnceLock<Db> = OnceLock::new();

pub fn db() -> &'static Db { DB.get_or_init(load) }
#[inline] pub fn card(c: CardId) -> &'static Card { &db().cards[c as usize] }
pub fn find(name: &str) -> Option<CardId> { db().by_name.get(name).copied() }

fn load() -> Db {
    let raw: Vec<Raw> = serde_json::from_str(include_str!("../data/cards.json")).expect("cards.json");
    let decks: Vec<Deck> = serde_json::from_str(include_str!("../data/decks.json")).expect("decks.json");
    let mut scripts = crate::cards::all();
    let mut cards = vec![];
    for r in raw {
        let s = scripts.remove(r.name.as_str());
        let plain = r.rest.is_empty() && r.erest.is_empty();
        let supported = plain || s.is_some();
        cards.push(Card {
            ty: match r.ty.as_str() { "unit" => Ty::Unit, "gear" => Ty::Gear, "spell" => Ty::Spell, "legend" => Ty::Legend, "battlefield" => Ty::Battlefield, _ => Ty::Rune },
            champion: r.sup == "champion", signature: r.sup == "signature", token: r.sup == "token",
            dom: r.dom, cost: Cost::pw(r.e, &r.p), might: r.m, bonus: r.b, tags: r.tags, kw: kws(&r.kw), ekw: kws(&r.ekw),
            text: r.text, etext: r.etext, banned: r.banned,
            equip: r.equip.map(|c| c.c()), repeat: r.repeat.map(|c| c.c()), flow: r.flow.map(|c| c.c()), empower: r.empower.map(|c| c.c()),
            rest: r.rest.into_iter().chain(r.erest).collect(), supported, s: s.unwrap_or_default(), id: r.id, name: r.name,
        });
    }
    let mut tok = Tokens::default();
    {
        let mut t = |name: &str, id: &str, ty: Ty, might: i16, tags: &[&str], kw: &[(Kw, i8)], text: &str| -> u16 {
            if let Some(i) = cards.iter().position(|c: &Card| c.name == name) { cards[i].token = true; return i as u16; }
            let mut k = [0; NKW]; for (a, b) in kw { k[*a as usize] = *b }
            let s = scripts.remove(name);
            cards.push(Card { id: id.into(), name: name.into(), ty, champion: false, signature: false, token: true, dom: 0, cost: Cost::default(), might, bonus: 0,
                tags: tags.iter().map(|x| x.to_string()).collect(), kw: k, ekw: [0; NKW], text: text.into(), etext: String::new(), banned: false,
                equip: None, repeat: None, flow: None, empower: None, rest: vec![], supported: true, s: s.unwrap_or_default() });
            cards.len() as u16 - 1
        };
        tok.recruit = t("Recruit", "T-RECRUIT", Ty::Unit, 1, &["Recruit"], &[], "");
        tok.sprite = t("Sprite", "T-SPRITE", Ty::Unit, 3, &["Fae"], &[(Kw::Temporary, 1)], "[Temporary]");
        tok.soldier = t("Sand Soldier", "T-SOLDIER", Ty::Unit, 2, &["Shurima"], &[], "");
        tok.mech = t("Mech", "T-MECH", Ty::Unit, 3, &["Mech"], &[], "");
        tok.gold = t("Gold", "T-GOLD", Ty::Gear, 0, &[], &[], "");
        tok.reflection = t("Reflection", "T-REFLECTION", Ty::Unit, 0, &[], &[], "");
        tok.bird = t("Bird", "T-BIRD", Ty::Unit, 1, &["Bird"], &[(Kw::Deflect, 1)], "[Deflect]");
        tok.brush = t("Brush", "T-BRUSH", Ty::Battlefield, 0, &[], &[], "");
        tok.baron = t("Baron Pit", "T-BARON", Ty::Battlefield, 0, &[], &[], "");
        tok.tentacle = t("Tentacle", "T-TENTACLE", Ty::Unit, 1, &["Bilgewater"], &[], "");
        tok.clone = t("Shadow Clone", "T-CLONE", Ty::Unit, 0, &[], &[], "When I attack, you may banish a unit from your trash. If you do, give me [Assault 4] this turn.");
        tok.bomb = t("Bomb", "T-BOMB", Ty::Gear, 0, &["Bomb"], &[(Kw::Deploy, 1)], "[Deploy]\n[Deathknell][>] Deal 2 to an enemy unit here and kill all other Bombs you control here.");
        tok.kw = t("*keywords", "*", Ty::Spell, 0, &[], &[], "");
    }
    if !scripts.is_empty() { panic!("scripts for unknown cards: {:?}", scripts.keys().collect::<Vec<_>>()) }
    let by_name = cards.iter().enumerate().map(|(i, c)| (c.name.clone(), i as u16)).collect();
    let mut tags: Vec<String> = cards.iter().filter(|c| c.ty == Ty::Unit).flat_map(|c| c.tags.clone()).collect(); tags.sort(); tags.dedup();
    Db { cards, by_name, decks, tok, tags }
}
