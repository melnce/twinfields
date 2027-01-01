//! JSON for the screen: the state as one player sees it, decisions, and events. See docs/INTERFACE.md.
use crate::{bot, db::*, g::*, game::*};
use serde_json::{json, Map, Value};

fn ty(t: Ty) -> &'static str { match t { Ty::Unit => "unit", Ty::Gear => "gear", Ty::Spell => "spell", Ty::Legend => "legend", Ty::Battlefield => "battlefield", Ty::Rune => "rune" } }
fn doms(m: u8) -> Vec<&'static str> { (0..6).filter(|k| m & (1 << k) != 0).map(|k| DOMAINS[k]).collect() }
fn power(c: &Cost) -> Vec<String> { c.pips().iter().map(|&m| if m == ANY { "any".into() } else { doms(m).join("/") }).collect() }
fn cost(c: &Cost) -> Value { json!({ "energy": c.e, "power": power(c) }) }
fn opt_p(p: u8) -> Value { if p < 2 { json!(p) } else { Value::Null } }
fn uid(g: &G, o: O) -> Value { if let Some(i) = g.chain_by(o) { json!(i.src) } else if g.real(o) { json!(o) } else { Value::Null } }

pub fn card_info(c: &Card) -> Value {
    json!({ "id": c.id, "name": c.name, "type": ty(c.ty), "champion": c.champion, "signature": c.signature, "token": c.token, "domains": doms(c.dom), "cost": cost(&c.cost), "might": if c.ty == Ty::Unit { json!(c.might) } else { Value::Null },
        "mightBonus": c.bonus, "tags": c.tags, "text": c.text, "effectText": c.etext, "banned": c.banned, "supported": c.supported })
}
pub fn obj(g: &G, o: O, depth: u8) -> Value {
    let x = g.o(o); let c = g.c(o);
    let mut m = Map::new();
    let mut put = |k: &str, v: Value| { m.insert(k.into(), v); };
    put("uid", json!(o)); put("card", json!(c.id)); put("name", json!(c.name)); put("type", json!(if x.unit { "unit" } else { ty(c.ty) }));
    put("owner", json!(x.owner)); put("controller", json!(if x.zone == Zone::Field { g.ctrl(o) as u8 } else { x.ctrl })); put("token", json!(x.token)); put("supported", json!(c.supported));
    if matches!(x.zone, Zone::Board | Zone::Legend) {
        put("exhausted", json!(x.exhausted)); put("empowered", json!(x.emp > 0)); if x.emp > 1 { put("empowerCount", json!(x.emp)) }
    }
    if x.zone == Zone::Board {
        let ch = g.ch(o);
        if g.is_unit(o) { put("might", json!(ch.might.max(0))); put("printedMight", json!(c.might)); put("damage", json!(x.damage)); put("stunned", json!(x.stunned)); put("buffs", json!(x.buffs)); put("role", match x.role { 1 => json!("attacker"), 2 => json!("defender"), _ => Value::Null }) }
        put("keywords", json!((0..NKW).filter(|&k| ch.kw[k] > 0).map(|k| if ch.kw[k] > 1 || matches!(KW_NAMES[k], "Assault" | "Shield" | "Deflect" | "Hunt" | "Disarm") { json!({ "name": KW_NAMES[k], "value": ch.kw[k] }) } else { json!({ "name": KW_NAMES[k] }) }).collect::<Vec<_>>()));
        if depth == 0 { put("attachments", json!(g.attached(o).map(|a| obj(g, a, 1)).collect::<Vec<_>>())) }
    }
    Value::Object(m)
}
fn list(g: &G, v: impl IntoIterator<Item = O>) -> Value { Value::Array(v.into_iter().map(|o| obj(g, o, 0)).collect()) }
pub fn view(gm: &Game, seat: Option<P>) -> Value {
    let g = &gm.g; let sees = |p: P| seat.map_or(true, |s| s == p);
    let players: Vec<Value> = (0..2).map(|p| {
        let x = &g.pl[p]; let base = Loc::Base(p as u8);
        json!({ "score": x.score, "xp": x.xp, "legend": x.legends.first().map(|&l| obj(g, l, 0)), "extraLegends": list(g, x.legends.iter().skip(1).copied()), "champion": x.champ.map(|c| obj(g, c, 0)),
            "hand": if sees(p) { list(g, x.hand.iter().copied()) } else { Value::Null }, "handCount": x.hand.len(), "deckCount": x.deck.len(), "runeDeckCount": x.rdeck.len(),
            "trash": list(g, x.trash.iter().copied()), "banished": list(g, x.banish.iter().copied()),
            "runes": x.runes.iter().map(|&r| json!({ "uid": r, "domain": doms(g.c(r).dom).first(), "exhausted": g.o(r).exhausted })).collect::<Vec<_>>(),
            "pool": { "energy": x.pool.iter().map(|q| q.e).sum::<i16>(), "power": x.pool.iter().filter(|q| q.m != 0).map(|q| if q.m == ANY { "any".to_string() } else { doms(q.m).join("/") }).collect::<Vec<_>>() },
            "base": list(g, g.board.iter().copied().filter(|&o| g.loc(o) == base && g.o(o).host == NO)),
            "scoredThisTurn": (0..g.bfs.len()).filter(|&b| g.bfs[b].scored[p]).collect::<Vec<_>>() })
    }).collect();
    let bfs: Vec<Value> = g.bfs.iter().enumerate().map(|(k, b)| {
        let l = Loc::Bf(k as u8);
        json!({ "card": obj(g, b.o, 0), "owner": g.o(b.o).owner, "controller": opt_p(b.ctrl), "contestedBy": opt_p(b.cont), "units": list(g, g.units_at(l)),
            "gear": list(g, g.gears().filter(|&o| g.loc(o) == l && g.o(o).host == NO && !g.is_unit(o))),
            "facedown": b.face.iter().map(|&o| json!({ "uid": o, "controller": g.o(o).ctrl, "card": if sees(g.o(o).ctrl as P) { obj(g, o, 0) } else { Value::Null } })).collect::<Vec<_>>() })
    }).collect();
    let chain: Vec<Value> = g.chain.iter().map(|i| {
        let c = card(i.card); let txt = match i.kind { IK::Spell | IK::Perm => c.text.clone(), _ => { let a = g.ab_of(i); if a.text.is_empty() { g.c(i.via).text.clone() } else { a.text.to_string() } } };
        json!({ "chainId": i.id, "uid": i.src, "card": g.c(i.src).id, "name": g.c(i.src).name, "controller": i.p, "kind": match i.kind { IK::Spell => "spell", IK::Perm => ty(c.ty), IK::Act => "activated", IK::Trig => "triggered" },
            "pending": i.pending, "targets": i.t.iter().map(|t| uid(g, t.o)).filter(|v| !v.is_null()).collect::<Vec<_>>(), "text": txt })
    }).collect();
    json!({
        "seat": seat, "turn": g.turn, "active": g.active, "first": g.first,
        "phase": match g.phase { Ph::Setup | Ph::Mulligan(_) => "mulligan", Ph::Awaken => "awaken", Ph::Begin | Ph::Score => "beginning", Ph::Channel => "channel", Ph::Draw => "draw", Ph::MainStart | Ph::Main => "main", Ph::End | Ph::Expire => "ending", Ph::Over => "over" },
        "toAct": gm.dec().map(|d| d.p), "victoryScore": g.victory(), "winner": g.winner, "winReason": g.reason, "players": players, "battlefields": bfs, "chain": chain,
        "showdown": g.show.map(|s| json!({ "bf": s.bf, "combat": s.combat, "focus": s.focus, "attacker": if s.combat { json!(s.att) } else { Value::Null }, "step": match s.step { 0 => "showdown", 1 => "damage", _ => "resolution" } })),
    })
}
pub fn action(g: &G, d: &Dec, id: u16) -> Value {
    let o = d.opts[id as usize]; let mut m = Map::new();
    m.insert("id".into(), json!(id));
    let mut put = |k: &str, v: Value| { m.insert(k.into(), v); };
    let it = g.item_for(d.p, o);
    let kind = match o {
        Opt::Pass => "pass", Opt::EndTurn => "endTurn", Opt::Play(_) | Opt::FromTrash(_) | Opt::Flow(_) => "play", Opt::Hidden(_) => "playHidden", Opt::Hide(..) => "hide", Opt::Move(..) => "move", Opt::Act(..) => "activate", Opt::RuneExh(_) | Opt::RuneRec(_) => "rune",
        Opt::Pick(_) => "pick", Opt::At(_) => "place", Opt::Yes => "yes", Opt::No => "no", Opt::Done => "done", Opt::Cancel => "cancel", Opt::Num(_) => "number", Opt::Mode(_) | Opt::Text(_) | Opt::Tag(_) | Opt::Kind(_) => "mode", Opt::Card(_) => "card", Opt::Player(_) => "player",
    };
    put("kind", json!(kind)); put("label", json!(bot::label(g, o)));
    match o {
        Opt::Play(u) | Opt::FromTrash(u) | Opt::Flow(u) | Opt::Hidden(u) => put("uid", json!(u)),
        Opt::RuneExh(u) => { put("uid", json!(u)); put("how", json!("exhaust")); put("manual", json!(true)) }
        Opt::RuneRec(u) => { put("uid", json!(u)); put("how", json!("recycle")); put("manual", json!(true)) }
        Opt::Hide(u, b) => { put("uid", json!(u)); put("dest", json!(format!("bf{b}"))); put("cost", cost(&g.hide_costs(d.p).first().copied().unwrap_or_default())) }
        Opt::Move(u, l) => { put("uid", json!(u)); put("dest", json!(bot::loc(l))) }
        Opt::Act(me, via, ix) => { put("uid", json!(if via == me { me } else { via })); put("unit", json!(me)); put("ability", json!(ix)); }
        Opt::Pick(u) => { put("uid", uid(g, u)); if let Some(i) = g.chain_by(u) { put("chainId", json!(i.id)) } }
        Opt::At(l) => put("dest", json!(bot::loc(l))), Opt::Num(n) => put("value", json!(n)), Opt::Player(p) => put("player", json!(p)), Opt::Card(c) => put("card", json!(card(c).id)), _ => {}
    }
    if let Some(i) = it { put("cost", cost(&g.total(&i))) }
    Value::Object(m)
}
pub fn decision(gm: &Game) -> Value {
    let Some(d) = gm.dec() else { return Value::Null }; let g = &gm.g;
    let kind = match d.kind { Dk::Main => "main", Dk::Priority => "priority", Dk::Focus => "focus", Dk::Mulligan => "mulligan", Dk::MoveMore => "moveMore", Dk::Target => "target", Dk::Location => "location", Dk::Mode => "mode", Dk::PayOptional => "payOptional", Dk::YesNo => "yesNo",
        Dk::Damage => "assignDamage", Dk::Order => "order", Dk::Number => "number", Dk::ChooseCard => if matches!(g.phase, Ph::Mulligan(_)) { "mulligan" } else { "chooseCard" }, Dk::Battlefield => "chooseBattlefield", Dk::Player => "choosePlayer", Dk::Name => "name" };
    json!({ "seat": d.p, "kind": kind, "prompt": d.prompt, "source": uid(g, d.src), "sourceName": bot::name(g, d.src), "picked": d.picked.iter().map(|&o| uid(g, o)).collect::<Vec<_>>(), "min": d.min, "max": d.max,
        "cards": d.opts.iter().filter_map(|o| if let Opt::Pick(u) = o { if g.real(*u) && !matches!(g.o(*u).zone, Zone::Board | Zone::Field) { return Some(obj(g, *u, 1)) } None } else { None }).collect::<Vec<_>>(),
        "actions": d.legal.iter().map(|&i| action(g, d, i)).collect::<Vec<_>>() })
}
pub fn event(g: &G, n: &Note, seat: Option<P>) -> Value {
    let p = opt_p(n.p); let u = uid(g, n.o); let hidden = seat.map_or(false, |s| s != n.p as P); let cid = &card(n.card).id; let (lf, lt) = (bot::loc(n.lf), bot::loc(n.lt));
    let mut v = match n.ty {
        "turn" => json!({ "player": p, "turn": n.n }), "phase" => json!({ "phase": n.s }),
        "draw" => json!({ "player": p, "uid": u, "card": if hidden { Value::Null } else { json!(cid) } }),
        "channel" => json!({ "player": p, "uid": u, "domain": doms(card(n.card).dom).first(), "exhausted": n.n != 0 }), "rune" => json!({ "player": p, "uid": u, "how": n.s }),
        "play" => json!({ "player": p, "uid": u, "card": cid, "dest": lt, "from": bot::zone(n.from) }), "hide" => json!({ "player": p, "uid": u, "dest": lt }),
        "target" => json!({ "uid": u, "targets": n.list.iter().map(|&o| uid(g, o)).collect::<Vec<_>>() }), "ability" => json!({ "player": p, "uid": u, "card": g.real(n.o).then(|| &g.c(n.o).id), "triggered": n.m != 0 }),
        "resolve" | "counter" => json!({ "uid": u, "card": cid, "player": p }), "move" => json!({ "uid": u, "from": lf, "to": lt, "how": n.s }),
        "showdown" => json!({ "bf": n.n, "combat": n.m != 0, "player": p }), "combat" => json!({ "bf": n.n, "attacker": p, "defender": 1 - n.p as i16 }),
        "damage" => json!({ "uid": u, "amount": n.n, "source": uid(g, n.a), "combat": n.m != 0 }), "token" => json!({ "uid": u, "card": cid, "dest": lt, "player": p }),
        "buff" | "empower" => json!({ "uid": u, "amount": if n.n == 0 { 1 } else { n.n } }), "might" => json!({ "uid": u, "amount": n.n }), "attach" | "detach" => json!({ "uid": u, "to": uid(g, n.a) }),
        "control" => json!({ "bf": n.n, "player": p }), "conquer" | "hold" => json!({ "bf": n.n, "player": p }), "score" | "xp" => json!({ "player": p, "amount": n.n, "total": n.m, "reason": n.s }),
        "zone" => json!({ "uid": u, "from": bot::zone(n.from), "to": bot::zone(n.to), "player": p, "loc": lf }), "reveal" => json!({ "player": p, "cards": n.list.iter().map(|&o| obj(g, o, 1)).collect::<Vec<_>>() }),
        "gameOver" => json!({ "winner": p, "reason": n.s }), "battlefield" => json!({ "uid": u, "card": cid, "dest": lt }), "add" => json!({ "player": p, "energy": n.n, "power": n.m }),
        _ => json!({ "uid": u, "player": p }),
    };
    v["type"] = json!(n.ty); v
}
pub fn events(gm: &mut Game, seat: Option<P>) -> Value { let v = gm.take_notes(); Value::Array(v.iter().map(|n| event(&gm.g, n, seat)).collect()) }
pub fn all_cards() -> Value { Value::Array(db().cards.iter().filter(|c| !c.name.starts_with('*')).map(card_info).collect()) }
pub fn deck_ok(d: &Deck) -> bool { std::iter::once(&d.legend).chain([&d.champion]).chain(&d.battlefields).chain(d.main.iter().map(|x| &x.0)).all(|n| find(n).map_or(false, |c| card(c).supported)) }
