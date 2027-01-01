//! Spiritforged.
use super::*;
use crate::{cards, play::*};

/// "Your Mechs have ..."
fn mechs(f: impl Fn(&mut Ch) + Send + Sync + 'static) -> Script { s().stat(move |g, m, o, c| if g.friends(m, o) && g.is_unit(o) && g.tag(o, "Mech") { f(c) }) }
fn not_hand(n: i16) -> impl Fn(&G, O, &Pc, &mut Cost) + Send + Sync + 'static { move |_, _, pc, c| if pc.item.from != Zone::Hand { c.less_e(n, 0) } }
/// "When you choose a friendly unit"
fn you_choose_friend() -> (u64, Trig) { ev(E_CHOOSE, |g, c, e| match *e { Ev::Choose { o, p, .. } if p == c.p && g.on_board(o) && g.is_unit(o) && g.ctrl(o) == p => Info::at(g, o), _ => None }) }
fn one_on_one(g: &G, o: O) -> bool { let l = g.loc(o); g.n_at(0, l) == 1 && g.n_at(1, l) == 1 }
fn attached_me(c: &Tc, e: &Ev) -> bool { matches!(*e, Ev::Attach { u, .. } if u == c.me) }
/// Reveal the top card; take it if it fits, otherwise recycle it.
pub fn flip(g: &mut G, i: &Item, f: impl Fn(&G, O) -> bool) -> R { if let Some(&o) = g.reveal(i.p, 1)?.first() { if f(g, o) { g.draw_card(i.p, o) } else { g.recycle(&[o]) } } Ok(()) }
/// An occupied battlefield of the opponent.
pub fn enemy_bf(g: &G, o: O, b: u8) -> bool { let q = 1 - g.o(o).ctrl as P; g.bfs[b as usize].ctrl as P == q && g.n_at(q, Loc::Bf(b)) > 0 }

pub fn add(m: &mut Map) {
    cards! { m;
        "Eager Drakehound" => s().i_ready(|_, _, _| true),
        "Gem Jammer" => s().a(on(play_me()).t(u()).run(gives_kw(Kw::Ganking, 1))),
        "Void Drone" => s().my_cost(not_hand(2)),
        "Angle Shot" => sp(vec![u().f(|g, _, o| g.gears().any(|e| g.is_equipment(e) && g.ctrl(e) == g.ctrl(o))), gear().equipment().dep().f(|g, i, o| i.t.first().map_or(false, |t| g.ctrl(t.o) == g.ctrl(o)))],
            |g, i| { if let (Some(o), Some(e)) = (i.a(), i.b()) { if g.o(e).host == o { g.detach(e) } else { g.attach(e, o); } } g.draw(i.p, 1); Ok(()) }),
        "Battering Ram" => s().my_cost(|g, _, pc, c| c.less_e(g.pl[pc.p].played as i16, 1)),
        "Blast Corps Cadet" => s().extra(opt("Pay 1 and 1 Fury to deal 2 to a unit?").cost(1, &[FURY])).a(on(play_me()).when(paid0).t(u().bf()).run(hits(2))),
        "Minotaur Reckoner" => s().flag(flag::NO_MOVE_BASE),
        "Perched Grimwyrm" => s().only_place(|g, o, l| matches!(l, Loc::Bf(b) if g.bfs[b as usize].conq_turn[g.o(o).ctrl as usize])),
        "Recurve Bow" => s().a(on(att_def()).eff().t(eu().here()).run(hits(2))),
        "Sudden Storm" => sp(vec![u().bf()], |g, i| { if let Some(o) = i.a() { let n = if g.o(o).role == 1 { 4 } else { 2 }; g.deal(i, o, n); } Ok(()) }),
        "Void Hatchling" => s(),
        "Assembly Rig" => s().a(act().cost(1, &[FURY]).x(X::RecycleTrashUnit).exh().text("Recycle a unit from your trash: play a 3 Might Mech").run(tokens_base(|t| t.mech, 1))),
        "Draven, Vanquisher" => s().a(on(win_combat()).run(golds(1))).a(on(att_def()).may().cost(0, &[FURY]).text("Pay 1 Fury for +2 Might this turn?").run(grow_me(2))),
        "Piercing Light" => sp(vec![u().bf(), u().upto(1).distinct()], |g, i| { for o in [i.a(), i.b()].into_iter().flatten() { g.deal(i, o, 2); } Ok(()) }),
        "Rell, Magnetic" => s().a(on(attack()).run(|g, i| {
                let v: Vec<O> = g.pl[i.p].hand.iter().copied().filter(|&o| g.is_equipment(o) && g.c(o).cost.e <= 2).collect();
                if let Some(o) = g.pick_may(i.p, "Play an Equipment for free and attach it to Rell?", i.src, &v)? { g.play(i.p, o, Alt::Free, None); g.delay(i, 1, Info { o, n: i.ep as i16, ..Info::default() }, vec![], Dur::Turn, true) } Ok(()) }))
            .a(delayed(ev(E_PLAY, |g, c, e| match *e { Ev::Play { o, .. } if o == c.info.o && g.o(c.me).ep == c.info.n as u16 => Info::at(g, o), _ => None })).run(|g, i| { if let (Some(m), Some(e)) = (g.me(i), g.alive(&i.info)) { g.attach(e, m); } Ok(()) })),
        "Rengar, Pouncing" => s().place(|g, o, b| g.show.map_or(false, |x| x.combat && x.bf == b && x.att == g.o(o).ctrl as P)),
        "Rumble, Hotheaded" => mechs(|c| c.kw[Kw::Assault as usize] += 1).a(on(conquer()).may().text("Recycle another unit to play a Mech from your trash?").run(|g, i| {
            let v: Vec<O> = g.my_units(i.p).filter(|&o| o != i.src).collect(); let Some(u) = g.pick_may(i.p, "Choose a unit to recycle", i.src, &v)? else { return Ok(()) };
            let n = g.might(u); let m: Vec<O> = g.pl[i.p].trash.iter().copied().filter(|&o| g.c(o).ty == Ty::Unit && g.c(o).tag("Mech") && g.affords(i.p, o, Alt::LessE(n))).collect();
            g.recycle(&[u]); if let Some(o) = g.pick1(i.p, "Choose a Mech to play", i.src, &m)? { g.play(i.p, o, Alt::LessE(n), None); } Ok(()) })),
        "Dunebreaker" => s().i_ready(|g, _, i| g.pl[i.p].hand.len() <= 2).a(on(hold()).run(draws(2))),
        "Lucian, Gunslinger" => s().a(on(attack()).t(eu().here()).run(|g, i| { let n = g.kw(i.src, Kw::Assault); if let Some(o) = i.a() { g.deal(i, o, n); } Ok(()) })),
        "Skyfall of Areion" => s().eme(|_, _, c| c.fl |= chf::HOLD_CONQ),
        "Desert's Call" => sp(vec![], |g, i| { g.token_i(i, db().tok.soldier, false)?; Ok(()) }),
        "Disarming Rake" => s().a(on(play_me()).may().t(gear()).text("Kill a gear?").run(kills())),
        "Feral Strength" => sp(vec![u()], gives(2)),
        "Guardian of the Passage" => s().a(on(hold()).may().t(trash().mine().f(|g, _, o| matches!(g.c(o).ty, Ty::Unit | Ty::Gear))).text("Return a unit or gear from your trash to your hand?").run(regrow())),
        "Ribbon Dancer" => s().a(on(moved_bf()).t(fu().other()).run(gives(1))),
        "Royal Entourage" => s().a(on(play_me()).t(legend()).run(|g, i| { if let Some(o) = i.a() { if g.choose_text(i.p, "Ready or exhaust that legend?", o, &["Ready it", "Exhaust it"])? == 0 { g.ready(o) } else { g.exhaust(o) } } Ok(()) })),
        "Thwonk!" => sp(vec![u().attacking()], stuns()),
        "Apprentice Smith" => s().a(on(moved()).run(|g, i| flip(g, i, |g, o| g.is_gear(o)))),
        "Emperor's Divide" => sp(vec![fu().bf().any().same()], to_bases()),
        "Legion Quartermaster" => s().extra(must("Return a friendly gear to hand").x(X::ReturnGear)),
        "Poro Snax" => s().a(on(play_me()).run(draws(1))).a(act().cost(1, &[CALM]).exh().x(X::KillMe).text("Kill this: draw 1").run(draws(1))),
        "Simian Ancestor" => s().a(on(ev(E_BUFF, |_, c, e| match *e { Ev::Buff(o, _) if o == c.me => Some(Info::default()), _ => None })).run(ready_me())),
        "Stellacorn Herder" => s().a(on(moved()).run(draws(1))),
        "Aphelios, Exalted" => s().a(on(ev(E_ATTACH, |_, c, e| if attached_me(c, e) { Some(Info::default()) } else { None })).fresh_modes(vec![
            mode("Ready 2 runes", vec![], |g, i| { g.ready_runes(i.p, 2); Ok(()) }), mode("Channel 1 rune exhausted", vec![], channels(1)), mode("Buff a friendly unit", vec![fu()], buffs())])),
        "Azir, Ascendant" => s().a(action().cost(0, &[CALM]).once().t(fu().other()).text("Swap places with a unit you control").run(|g, i| {
            let (Some(a), Some(b)) = (g.me(i), i.a()) else { return Ok(()) }; let (x, y) = (g.loc(a), g.loc(b)); g.go(a, y, i.p)?; g.go(b, x, i.p)?;
            let v: Vec<O> = g.attached(b).collect(); if let Some(e) = g.pick_may(i.p, "Attach one of its Equipment to Azir?", i.src, &v)? { g.attach(e, a); } Ok(()) })),
        "Guardian Angel" => s().save(|g, me, via, o| { if o != me || g.dying_now(via) { return Ok(false) } g.kill_r(&[via], 255)?; g.save(o); Ok(true) }),
        "Heart of Dark Ice" => s().a(act().exh().t(u()).text("Give a unit +3 Might").run(gives(3))),
        "Janna, Savior" => s().a(on(play_me()).t(eu().here().upto(1)).run(|g, i| { let l = g.here(i); for o in g.my_at(i.p, l).collect::<Vec<_>>() { g.heal(o) } if let Some(o) = i.a() { g.to_base(o, i.p); } Ok(()) })),
        "Jax, Unmatched" => s(),
        "Needlessly Large Yordle" => s().my_cost(|g, _, pc, c| for _ in 0..g.pl[pc.p].held { c.less_e(2, 0); c.less_pip(CALM); }),
        "Irelia, Fervent" => s().a(on(ev(E_CHOOSE | E_READY, |_, c, e| match *e { Ev::Choose { o, p, .. } if o == c.me && p == c.p => Some(Info::default()), Ev::Ready(o, _) if o == c.me => Some(Info::default()), _ => None })).run(grow_me(1))),
        "Ornn, Blacksmith" => s().a(on(play_me()).run(find_gear)).a(on(hold()).run(find_gear)),
        "Svellsongur" => s().flag2(flag2::COPY_TEXT),
        "Tianna Crownguard" => s().flag(flag::NO_POINTS_OPP),
        "Aspiring Engineer" => s().a(on(play_me()).t(trash().mine().ty(Ty::Gear)).run(regrow())),
        "Bubble Bot" => s().a(on(play_me()).t(fu().other().tag("Mech")).run(readies())),
        "Chemtech Cask" => s().a(on(you_play(|g, c, o, _| g.c(o).ty == Ty::Spell && g.active != c.p)).may().exh().text("Exhaust Chemtech Cask to play a Gold?").run(golds(1))),
        "Forecaster" => mechs(|c| c.kw[Kw::Vision as usize] += 1),
        "Frigid Touch" => sp(vec![u()], weakens(2, -99)),
        "Frostcoat Cub" => s().extra(opt("Pay 1 Mind to give a unit -2 Might?").cost(0, &[MIND])).a(on(play_me()).when(paid0).t(u()).run(weakens(2, -99))),
        "Gearhead" => s().me(|_, _, c| c.fl |= chf::DOUBLE_GEAR),
        "Plundering Poro" => s().a(on(conquer()).run(golds(1))),
        "Wages of Pain" => sp(vec![u().bf()], |g, i| { hits(3)(g, i)?; g.gold(i.p, 1) }),
        "Breakneck Mech" => mechs(|c| { c.kw[Kw::Deflect as usize] += 1; c.kw[Kw::Ganking as usize] += 1 }).i_ready(|g, _, i| g.has_tag(i.p, "Mech")),
        "Dropboarder" => s().a(on(play_me()).run(|g, i| { if g.n_gear(i.p) >= 2 { ready_me()(g, i)? } Ok(()) })),
        "Experimental Hexplate" => s().flag2(flag2::MAKES_MECH),
        "Pickpocket" => s().a(on(play_me()).may().t(gear().ecost(1)).text("Kill a gear that costs 1 or less?").run(|g, i| { if !g.kill_r(&i.us(), i.p as u8)?.is_empty() { g.gold(i.p, 1)? } Ok(()) })),
        "Prize of Progress" => s().a(on(ev(E_USED, |g, c, e| match *e { Ev::Used { o, p, act: true, .. } if p == c.p && g.is_gear(o) => Some(Info::default()), _ => None })).run(grow_me(1))),
        "Production Surge" => sp(vec![], |g, i| { g.token(i.p, db().tok.mech, Loc::Base(i.p as u8), false)?; g.draw(i.p, 1); Ok(()) }).my_cost(|g, _, pc, c| if g.has_tag(pc.p, "Mech") { c.less_e(2, 0) }),
        "Rocket Barrage" => sp_modes(1, vec![mode("Deal 4 to a unit in a base", vec![u().base()], hits(4)), mode("Kill a gear", vec![gear()], kills())]),
        "Temporal Portal" => s().a(act().cost(0, &[ANY]).exh().text("Your next spell this turn gains Repeat equal to its cost").run(|g, i| { g.add_pm(i.p, Pm::RepeatNext); Ok(()) })),
        "Bard, Mercurial" => s().extra(opt("Exhaust your legend to move units to an open battlefield?").x(X::ExhLegend)).a(on(play_me()).when(paid0).t(bf().f(|g, _, o| matches!(g.loc(o), Loc::Bf(b) if open_bf(g, o, b)))).t(fu().any()).run(|g, i| {
            if let Some(b) = i.a() { let l = g.loc(b); for o in i.all(1) { g.go(o, l, i.p)?; } } Ok(()) })),
        "Card Sharp" => s().a(on(play_me()).run(|g, i| { let me = g.yes(i.p, "Play a Gold?", i.src)?; let q = i.opp(); let they = g.yes(q, "Play a Gold? Your opponent then gets one more", i.src)?; if me { g.gold(i.p, 1)? } if they { g.gold(q, 1)?; g.gold(i.p, 1)? } Ok(()) })),
        "Ezreal, Dashing" => s().me(|_, _, c| c.fl |= chf::NO_COMBAT_DMG).a(on(att_def()).t(eu().here()).run(hit_might)).a(action().cost(0, &[MIND]).text("Move Ezreal to your base").run(|g, i| { if let Some(o) = g.me(i) { g.to_base(o, i.p); } Ok(()) })),
        "Hextech Anomaly" => s().a(converts(true)), "Ancient Henge" => s().a(converts(false)),
        "Jayce, Man of Progress" => s().a(on(play_me()).may().t(gear().friendly()).text("Kill a friendly gear to play a gear from hand without paying its energy?").run(|g, i| { if !g.kill_r(&i.us(), i.p as u8)?.is_empty() { g.add_pm(i.p, Pm::GearFree(7)) } Ok(()) })),
        "Ornn, Forge God" => s().me(|g, m, c| c.might += g.n_gear(g.ctrl(m))),
        "World Atlas" => s().a(on(hold()).eff().run(golds(2))),
        "Premonition" => sp(vec![], draws(3)),
        "Renata Glasc, Mastermind" => s().a(act().cost(1, &[MIND]).at_bf().text("Draw 1").run(draws(1))).a(act().cost(4, &[MIND, MIND, MIND, MIND]).exh().at_bf().text("Score 1 point").run(points(1, "Renata Glasc, Mastermind"))),
        "Rumble, Scrapper" => mechs(|c| c.might += 1).a(on(hold()).run(tokens_base(|t| t.mech, 1))),
        "The Zero Drive" => s().a(on(die()).eff().run(|g, i| { let o = i.src; if g.o(o).zone == Zone::Trash && g.o(o).ep == i.info.ep { g.banish(o); let (v, e) = (i.via, g.o(i.via).ep); g.keep(v, e, o) } Ok(()) }))
            .a(act().cost(3, &[MIND]).x(X::BanishMe).text("Banish this: play all units banished with it").run(|g, i| { for o in g.kept_by(i.src, i.ep) { g.play(i.p, o, Alt::Free, None); } Ok(()) })),
        "Buhru Captain" => s().a(on(play_me()).may().text("Draw 1 or buff this?").modes(vec![mode("Draw 1", vec![], draws(1)), mode("Buff this", vec![], buff_me())])),
        "Dauntless Vanguard" => s().place(enemy_bf),
        "Direwing" => s().i_ready(|g, _, i| g.has_tag(i.p, "Dragon")),
        "Sea Monkey" => s().extra(opt("Pay 1 to buff this?").cost(1, &[])).a(on(play_me()).when(paid0).run(buff_me())),
        "Yordle Explorer" => s().a(on(you_card(|g, _, o, _| g.c(o).cost.n >= 2)).run(draws(1))),
        "Fae Dragon" => s().a(on(play_me()).t(fu().upto(4)).run(buffs())).a(on(ev(E_SPENDBUFF, |_, c, e| match *e { Ev::SpendBuff(p) if p == c.p => Some(Info::default()), _ => None })).run(golds(1))),
        "Jaull-Fish" => s().my_cost(|g, _, pc, c| c.less_e(2 * mighty(g, pc.p), 0)),
        "Petricite Monument" => s().stat(|g, m, o, c| if g.friends(m, o) && g.is_unit(o) { c.kw[Kw::Deflect as usize] += 1 }),
        "Show of Strength" => sp(vec![], |g, i| { let n = mighty(g, i.p); g.draw(i.p, n as usize); Ok(()) }),
        "Strike Down" => sp(vec![fu().f(|g, _, o| g.attached(o).next().is_some()), eu()], |g, i| { if let Some(a) = i.a() {
            if let Some(b) = i.b() { let n = g.might(a); g.strike(a, b, n, i); } let v: Vec<O> = g.attached(a).collect(); if let Some(e) = g.pick1(i.p, "Choose an Equipment to detach", i.src, &v)? { g.detach(e) } } Ok(()) }),
        "Warmog's Armor" => s().a(on(conquer()).eff().run(buff_me())),
        "Fiora, Peerless" => s().a(on(att_def()).when(one_on_one).run(|g, i| { if let Some(o) = g.me(i) { let n = g.might(o); g.give_by(o, n, 255, Dur::Combat) } Ok(()) })),
        "Here to Help" => sp(vec![], |g, i| {
            let l: Vec<Loc> = g.all_bfs().into_iter().filter(|&l| matches!(l, Loc::Bf(b) if g.bfs[b as usize].ctrl as P == i.p) && g.place_ok(i.p, l)).collect(); if l.is_empty() { return Ok(()) }
            let v: Vec<O> = g.pl[i.p].hand.iter().copied().filter(|&o| g.c(o).ty == Ty::Unit && g.affords(i.p, o, Alt::Less(3))).collect();
            if let Some(o) = g.pick_may(i.p, "Choose a unit to play for 3 less", i.src, &v)? { let l = g.pick_loc(i.p, "Choose where to play it", o, l)?; g.play(i.p, o, Alt::Less(3), Some(l)); } Ok(()) }),
        "Kato the Arm" => s().a(on(moved_bf()).t(fu().other()).run(|g, i| { if let (Some(m), Some(o)) = (g.me(i), i.a()) { let c = g.ch(m); let n = g.might(m); for k in 0..NKW { if c.kw[k] > 0 { g.add_mod(o, M::Kw(ALL_KW[k], c.kw[k]), Dur::Turn) } } g.give(o, n) } Ok(()) })),
        "Lucian, Merciless" => s().a(on(conquer()).once().run(ready_me())),
        "Marching Orders" => sp(vec![fu(), eu().bf()], |g, i| { if let (Some(a), Some(b)) = (i.a(), i.b()) { g.fight(i, a, b) } Ok(()) }),
        "Trinity Force" => s().a(on(hold()).eff().run(points(1, "Trinity Force"))),
        "Yone, Blademaster" => s().a(on(conquer()).when(|g, _| g.conq_open).t(eu().base()).run(hit_might)),
        "Boneshiver" => s().a(on(conquer()).eff().run(channels(1))),
        "Jax, Unrelenting" => s().a(on(ev(E_ATTACH, |g, c, e| match *e { Ev::Attach { g: q, u } if u == c.me && g.ctrl(q) == c.p => Some(Info::default()), _ => None })).may().cost(1, &[]).text("Pay 1 to draw 1?").run(draws(1))),
        "Sivir, Ambitious" => s().a(on(conquer()).when(|g, o| excess(g, o) >= 5).may().t(eu()).text("Deal the excess damage to an enemy unit?").run(|g, i| { let n = g.excess[i.p]; if let Some(o) = i.a() { g.deal(i, o, n); } Ok(()) })),
        "Black Market Broker" => s().a(on(from_facedown()).run(golds(1))),
        "Called Shot" => sp(vec![], |g, i| { g.dig(i.p, 2, i.src, false, |_, _| true)?; Ok(()) }),
        "Corrupt Enforcer" => s().a(on(moved_bf()).run(|g, i| { g.discard(i.p, 1)?; Ok(()) })).a(on(win_combat()).run(draws(1))),
        "Doran's Ring" => s().a(on(conquer()).eff().run(loot(1, 1))),
        "Fae Porter" => s().a(on(moved_bf()).may().cost(0, &[CHAOS]).t(fu().other()).text("Pay 1 Chaos to move a unit along?").run(|g, i| { if let (Some(m), Some(o)) = (g.me(i), i.a()) { let l = g.loc(m); g.go(o, l, i.p)?; } Ok(()) })),
        "Loyal Pup" => s().a(on(ev(E_COMBAT, |g, c, e| match *e { Ev::CombatStart { bf, def, .. } if def == c.p && g.loc(c.me) != Loc::Bf(bf) => Some(Info { loc: Loc::Bf(bf), ..Info::default() }), _ => None })).may().text("Move Loyal Pup to the defended battlefield?").run(|g, i| { if let Some(o) = g.me(i) { g.go(o, i.info.loc, i.p)?; } Ok(()) })),
        "Overzealous Fan" => s().a(on(defend()).may().x(X::KillMe).t(u().attacking()).text("Kill this to move an attacker to its base?").run(to_bases())),
        "Temptation" => sp(vec![eu().f(|g, _, o| g.my_units(g.ctrl(o)).any(|x| g.loc(x) != g.loc(o))), dest().f(|g, i, l| i.t.first().map_or(true, |t| g.my_at(g.ctrl(t.o), g.as_loc(l)).any(|x| x != t.o)))], moves()),
        "Treasure Hunter" => s().a(on(moved()).run(golds(1))),
        "Ancient Warmonger" => s().me(|g, m, c| if g.at_bf(m) { c.kw[Kw::Assault as usize] += g.n_at(1 - g.ctrl(m), g.loc(m)) as i8 }),
        "Beast Below" => s().a(on(play_me()).t(fu().other().soft()).t(eu().soft()).run(|g, i| { for o in [i.a(), i.b()].into_iter().flatten() { g.to_hand(o) } Ok(()) })),
        "Cull" => s().a(on(conquer()).eff().run(golds(1))),
        "Factory Recall" => sp(vec![gear()], bounces()),
        "Hard Bargain" => sp(vec![spell()], |g, i| { if let Some(o) = i.a() { if let Some(q) = g.chain_by(o).map(|x| x.p) { if !g.pay_may(q, Cost::e(2), "Pay 2 to save your spell?", i.src)? { g.counter(o); } } } Ok(()) }),
        "Harpoon Squad" => s().a(on(ev(E_MOVE, |_, c, e| match *e { Ev::Move { o, from: Loc::Bf(_), .. } if o == c.me => Some(Info::default()), _ => None })).run(grow_me(2))),
        "Windsinger" => s().a(on(play_me()).may().t(u().bf().other().mm(3)).text("Return a unit with 3 Might or less to hand?").run(bounces())),
        "Fizz, Trickster" => s().a(on(play_me()).may().t(trash().mine().ty(Ty::Spell).ecost(3)).text("Play a spell from your trash?").run(|g, i| { if let Some(o) = i.a() { g.play(i.p, o, Alt::FreeEnergy, None).after |= 4; } Ok(()) })),
        "Irelia, Graceful" => s().cost(|g, m, pc, c| if pc.ty == Some(Ty::Spell) && pc.p == g.ctrl(m) && pc.item.t.iter().any(|t| t.o == m) { if c.e > 0 { c.less_e(1, 0) } else { c.less_pip(ANY); } }),
        "Jae Medarda" => s().a(on(ev(E_CHOOSE, |_, c, e| match *e { Ev::Choose { o, p, spell: true } if o == c.me && p == c.p => Some(Info::default()), _ => None })).run(draws(1))),
        "Sivir, Mercenary" => s().me(|g, m, c| if g.pl[g.ctrl(m)].spent_power >= 2 { c.might += 2; c.kw[Kw::Ganking as usize] += 1 }),
        "Spirit Wheel" => s().a(on(you_choose_friend()).may().cost(1, &[]).exh().text("Pay 1 and exhaust Spirit Wheel to draw 1?").run(draws(1))),
        "Vex, Cheerless" => s().cost(|g, m, pc, c| if pc.ty == Some(Ty::Spell) && g.in_combat(m) { if pc.p == g.ctrl(m) { c.less_e(1, 1); c.less_pip(ANY); } else { c.e += 1; c.pip(ANY) } }),
        "Downwell" => sp(vec![], |g, _| { for o in g.board.clone() { if g.on_board(o) { g.to_hand(o) } } Ok(()) }),
        "Draven, Audacious" => s().a(on(win_combat()).once().run(points(1, "Draven, Audacious"))).a(on(die()).when(|g, o| g.in_combat(o)).run(|g, i| { g.gain(i.opp(), 1, "Draven, Audacious"); Ok(()) })),
        "Last Rites" => s().a(equips().cost(0, &[CHAOS]).x(X::RecycleTrash(2))).a(on(conq_hold()).eff().run(|g, i| {
            let v: Vec<O> = g.pl[i.p].trash.iter().copied().filter(|&o| g.c(o).ty == Ty::Unit && g.affords(i.p, o, Alt::Normal)).collect(); if let Some(o) = g.pick_may(i.p, "Play a unit from your trash?", i.src, &v)? { g.play(i.p, o, Alt::Normal, None); } Ok(()) })),
        "Bonds of Strength" => sp(vec![fu().n(2)], gives(1)),
        "Eminent Benefactor" => s().a(on(hold()).run(golds(2))),
        "Honest Broker" => s().a(on(die()).run(golds(1))),
        "Royal Guard" => s().a(on(play_me()).run(tokens_here(|t| t.soldier, 1))),
        "Sandshifter" => s().a(on(play_me()).t(eu().mm(3)).run(kills())),
        "Trusty Ramhound" => s().me(|g, m, c| if !g.alone(m) { c.might += 1 }),
        "Zaun Punk" => s().extra(opt("Kill a friendly gear to kill a gear?").x(X::KillGear)).a(on(play_me()).when(paid0).t(gear()).run(kills())),
        "Blood Money" => sp(vec![u().bf().mm(2)], |g, i| { if let Some(o) = i.a() { let q = g.ctrl(o); if !g.kill_r(&[o], i.p as u8)?.is_empty() { g.gold(i.p, if q == i.p { 2 } else { 1 })? } } Ok(()) }),
        "Drag Under" => sp(vec![u().bf()], kills()).my_cost(not_hand(2)),
        "Glasc Mixologist" => s().a(on(die()).may().t(trash().mine().ty(Ty::Unit).cheap(3)).text("Play a unit from your trash for free?").run(play_it())),
        "Rally the Troops" => sp(vec![], |g, i| { g.delay(i, 0, Info::default(), vec![], Dur::Turn, false); g.draw(i.p, 1); Ok(()) })
            .a(delayed(you_play_unit()).run(|g, i| { if let Some(o) = g.alive(&i.info) { g.buff(o); } Ok(()) })),
        "Unsung Hero" => s().a(on(die()).run(|g, i| { if i.info.n >= 5 { g.draw(i.p, 2) } Ok(()) })),
        "Vanguard Armory" => s().a(act().exh().text("Play three 1 Might Recruits").run(|g, i| { for _ in 0..3 { g.token_i(i, db().tok.recruit, false)?; } Ok(()) })),
        "Altar of Memories" => s().a(on(friend_dies()).may().exh().text("Exhaust Altar of Memories to draw 1 and put a card back?").run(|g, i| {
            g.draw(i.p, 1); let h = g.pl[i.p].hand.clone(); if let Some(o) = g.pick1(i.p, "Choose a card to put back", i.src, &h)? { let t = g.choose_text(i.p, "Top or bottom of your deck?", o, &["Top", "Bottom"])? == 0; g.to_zone(o, Zone::Deck, t) } Ok(()) })),
        "Rek'Sai, Swarm Queen" => s().a(on(attack()).may().text("Reveal your top 2 cards and maybe play one?").run(|g, i| {
            let l = g.here(i); let v = g.reveal(i.p, 2)?; let ok: Vec<O> = v.iter().copied().filter(|&o| g.affords(i.p, o, Alt::Normal)).collect(); let got = g.pick_may(i.p, "Choose a card to play", i.src, &ok)?;
            if let Some(o) = got { g.banish(o); let un = g.c(o).ty == Ty::Unit; let it = g.play(i.p, o, Alt::Normal, None); if un { it.oloc = Some(l) } }
            let r: Vec<O> = v.into_iter().filter(|&o| Some(o) != got).collect(); g.recycle(&r); Ok(()) })),
        "Renata Glasc, Industrialist" => s().flag(flag::TOKENS_READY),
        "Sacred Shears" => s().a(on(die()).eff().run(draws(1))),
        "Soraka, Wanderer" => s().me(|_, _, c| c.kw[Kw::Backline as usize] = 1).save(|g, me, _, o| {
            if o == me || !g.is_unit(o) || !g.friends(o, me) || g.loc(o) != g.loc(me) || g.might(o) >= g.might(me) || g.dying_now(me) { return Ok(false) } g.save(o); Ok(true) }),
        "Trove Golem" => s().a(on(play_me()).run(golds(4))),
        "Xin Zhao, Vigilant" => s().i_ready(|g, o, i| g.my_at(i.p, Loc::Base(i.p as u8)).filter(|&x| x != o).count() >= 2),
        "Blade of the Ruined King" => s().a(equips().cost(0, &[ORDER]).x(X::KillUnit)),
        "Corina Veraza" => s().a(on(moved_bf()).run(|g, i| { if let Some(o) = g.me(i) { let l = g.loc(o); for _ in 0..3 { g.token(i.p, db().tok.recruit, l, false)?; } } Ok(()) })),
        "Fiora, Worthy" => s().a(on(ev(E_MIGHTY, |g, c, e| match *e { Ev::Mighty(o) if g.ctrl(o) == c.p => Info::at(g, o), _ => None })).ok(|g, i| g.alive(&i.info).map_or(false, |o| g.o(o).exhausted)).may().cost(0, &[ORDER]).text("Pay 1 Order to ready that unit?").run(ready_info)),
        "Rumble, Mechanized Menace" => mechs(|c| c.kw[Kw::Shield as usize] += 1),
        "Danger Zone" => sp(vec![], |g, i| { for o in g.my_units(i.p).collect::<Vec<_>>() { if g.tag(o, "Mech") { g.give(o, 1) } } Ok(()) }),
        "Lucian, Purifier" => s().stat(|g, m, o, c| if g.is_unit(o) { c.kw[Kw::Assault as usize] += g.attached(o).filter(|&e| g.friends(m, e)).count() as i8 }),
        "Relentless Pursuit" => sp(vec![fu(), dest(), gear().equipment().friendly().upto(1).free().say("Attach an Equipment to it?")], |g, i| {
            if let Some(o) = i.a() { if let Some(l) = g.dest(i) { g.go(o, l, i.p)?; } if let Some(e) = i.one(2) { g.attach(e, o); } g.give_ab(o, i.src, 0, Dur::Turn) } Ok(()) })
            .a(on(conquer()).may().text("Move this unit to your base?").run(|g, i| { if let Some(o) = g.me(i) { g.to_base(o, i.p); } Ok(()) })),
        "Draven, Glorious Executioner" => s().a(on(you_win_combat()).run(draws(1))),
        "Void Rush" => sp(vec![], |g, i| {
            let v = g.reveal(i.p, 2)?; let ok: Vec<O> = v.iter().copied().filter(|&o| g.affords(i.p, o, Alt::Less(2))).collect(); let got = g.pick_may(i.p, "Choose a card to play for 2 less", i.src, &ok)?;
            if let Some(o) = got { g.banish(o) } for o in v { if Some(o) != got { g.draw_card(i.p, o) } } if let Some(o) = got { g.play(i.p, o, Alt::Less(2), None); } Ok(()) }),
        "Ornn, Fire Below the Mountain" => s().a(adds(Cost::pw(0, &[ANY])).restr(2)),
        "Forgefire Cape" => s().a(on(att_def()).eff().run(|g, i| { let l = g.here(i); for o in g.my_at(i.opp(), l).collect::<Vec<_>>() { g.deal(i, o, 2); } Ok(()) })),
        "Rabadon's Deathcrown" => s().bonus(|g, m, i, _| if g.ctrl(m) == i.p { 3 } else { 0 }),
        "Shurelya's Requiem" => s().a(on(play_me()).run(ready_all)).estat(|g, m, o, c| if g.friends(m, o) && g.loc(m) == g.loc(o) && g.is_unit(o) { c.kw[Kw::Ganking as usize] += 1 }),
        "Jax, Grandmaster at Arms" => s().a(act().cost(1, &[]).exh().t(gear().friendly().equipment().f(|g, _, o| g.o(o).host == NO)).t(fu()).text("Attach a detached Equipment").run(arm))
            .a(act().exh().t(gear().friendly().equipment().f(|g, _, o| g.o(o).host != NO)).t(fu()).text("Move an attached Equipment to a unit").run(arm)),
        "Counter Strike" => sp(vec![u()], |g, i| { if let Some(o) = i.a() { g.add_mod(o, M::PreventNext, Dur::Turn) } g.draw(i.p, 1); Ok(()) }),
        "Irelia, Blade Dancer" => s().a(on(you_choose_friend()).ok(|g, i| g.alive(&i.info).map_or(false, |o| g.o(o).exhausted)).may().cost(0, &[ANY]).exh().text("Exhaust Irelia and pay 1 power to ready that unit?").run(ready_info))
            .a(on(you_conquer()).ok(|g, i| g.o(i.src).exhausted).may().cost(1, &[]).text("Pay 1 to ready Irelia?").run(|g, i| { g.ready(i.src); Ok(()) })),
        "Defiant Dance" => sp(vec![u(), u().distinct()], |g, i| { if let Some(a) = i.a() { g.give(a, 2) } if let Some(b) = i.b() { g.weaken(i, b, 2, -99) } Ok(()) }),
        "Ezreal, Prodigal Explorer" => s().a(reaction().exh().when(|g, o| g.pl[g.ctrl(o)].chosen_enemy >= 2).text("Draw 1").run(draws(1))),
        "Arcane Shift" => sp(vec![fu(), eu().bf()], |g, i| { if let Some(o) = i.a() { blink(g, o, None) } if let Some(o) = i.b() { g.deal(i, o, 3); } Ok(()) }).flag(flag::BANISH_SELF),
        "Renata Glasc, Chem-Baroness" => s().flag2(flag2::GOLD_PLUS).a(on(you_hold()).may().exh().text("Exhaust Renata to play a Gold?").run(golds(1))),
        "Hostile Takeover" => sp(vec![eu().bf()], |g, i| { if let Some(o) = i.a() { g.change_control(o, i.p); g.ready(o); g.delay(i, 0, Info::default(), vec![o], Dur::Turn, true) } Ok(()) })
            .a(delayed(any_end()).run(|g, i| { if let Some(o) = i.old1() { if g.on_board(o) { let w = g.o(o).owner as P; if g.ctrl(o) != w { g.change_control(o, w) } g.recall(o) } } Ok(()) })),
        "Sivir, Battle Mistress" => s().a(on(ev(E_RUNE, |_, c, e| match *e { Ev::RuneRecycled(p) if p == c.p => Some(Info::default()), _ => None })).may().exh().text("Exhaust Sivir to play a Gold?").run(golds(1)))
            .a(on(ev(E_DIES, |g, c, e| match *e { Ev::Dies(p) if p != c.p && g.o(c.me).exhausted => Some(Info::default()), _ => None })).run(|g, i| { g.ready(i.src); Ok(()) })),
        "On the Hunt" => sp(vec![], ready_all),
        // ---- battlefields ----
        "Emperor's Dais" => s().a(on(conquer_here()).may().cost(1, &[]).x(X::ReturnHere).text("Pay 1 and return a unit here to play a 2 Might Sand Soldier here?").run(tokens_here(|t| t.soldier, 1))),
        "Forge of the Fluft" => s().a(act().exh().t(gear().friendly().equipment()).t(fu()).grant(|g, b, o| g.o(o).zone == Zone::Legend && g.holds(b, g.ctrl(o))).text("Attach an Equipment to a unit").run(arm)),
        "Forgotten Monument" => s().flag(flag::NO_SCORE_EARLY),
        "Marai Spire" => s().flag2(flag2::REPEAT_LESS),
        "Ornn's Forge" => s().cost(|g, m, pc, c| if card(pc.item.card).gear() && pc.ty.is_some() && g.pl[pc.p].gear_played == 0 && g.holds(m, pc.p) { c.less_e(1, 0) }),
        "Power Nexus" => s().a(on(hold_here()).may().cost(0, &[ANY; 4]).text("Pay 4 power to score 1 point?").run(points(1, "Power Nexus"))),
        "Ravenbloom Conservatory" => s().a(on(defend_here()).run(|g, i| flip(g, i, |g, o| g.c(o).ty == Ty::Spell))),
        "The Papertree" => s().a(on(hold_here()).run(|g, i| { for p in [i.p, i.opp()] { g.channel(p, 1, true); } Ok(()) })),
        "Treasure Hoard" => s().a(on(conquer_here()).may().cost(1, &[]).text("Pay 1 to play a Gold?").run(golds(1))),
        "Veiled Temple" => s().a(on(conquer_here()).may().t(gear().friendly()).text("Ready a friendly gear?").run(|g, i| { if let Some(o) = i.a() { g.ready(o); if g.o(o).host != NO && g.yes(i.p, "Detach it?", o)? { g.detach(o) } } Ok(()) })),
    }
}
fn find_gear(g: &mut G, i: &Item) -> R { g.dig(i.p, 4, i.src, true, |g, o| g.is_gear(o))?; Ok(()) }
fn arm(g: &mut G, i: &Item) -> R { if let (Some(e), Some(o)) = (i.a(), i.b()) { g.attach(e, o); } Ok(()) }
/// Pay any amount of one resource for the other.
fn converts(to_energy: bool) -> Ab {
    let mut a = reaction().exh().text(if to_energy { "Pay any amount of power to add that much energy" } else { "Pay any amount of energy to add that much power" }).run(move |g, i| {
        let c = move |n: i16| if to_energy { Cost::pw(0, &vec![ANY; n as usize]) } else { Cost::e(n) };
        let mut hi = 0; while hi < 10 && g.can_pay(i.p, &c(hi + 1), EFFECT) { hi += 1 }
        let n = g.number(i.p, "How much do you pay?", i.src, 0, hi)?;
        if n > 0 { g.pay(i.p, &c(n), EFFECT, &[i.src])?; let d = if to_energy { Cost::e(n) } else { Cost::pw(0, &vec![ANY; n as usize]) }; g.add_pool(i.p, &d, 0) } Ok(()) });
    a.add = Some(Cost::default()); a
}
