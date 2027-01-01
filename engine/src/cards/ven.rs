//! Vendetta.
use super::*;
use crate::cards;

fn mech(g: &mut G, i: &Item) -> R { g.token_i(i, db().tok.mech, false)?; Ok(()) }
fn clone(g: &mut G, i: &Item) -> R { g.token_i(i, db().tok.clone, false)?; Ok(()) }
/// "exactly one other unit you control here", at a battlefield
fn pair(g: &G, o: O) -> bool { g.at_bf(o) && g.n_at(g.ctrl(o), g.loc(o)) == 2 }
fn same_name(g: &G, p: P, o: O) -> i16 { g.pl[p].trash.iter().filter(|&&x| x != o && g.c(x).name == g.c(o).name).count() as i16 }
fn few(g: &G, o: O) -> bool { g.n_runes(g.ctrl(o)) <= 4 }
fn behind(g: &G, o: O) -> bool { let p = g.ctrl(o); g.n_runes(p) < g.n_runes(1 - p) }
fn emp12() -> Ab { empowers().cost(12, &[]).costf(|g, i, c| c.less_e(g.n_runes(i.p), 0)) }
fn is_emp(g: &G, o: O) -> bool { g.o(o).emp > 0 }
fn not_rune(g: &G, o: O) -> bool { g.c(o).ty != Ty::Rune }
fn rm(g: &G, i: &Item) -> bool { is_emp(g, i.src) }
/// "Empower it, then disempower it at end of turn": ability `ab` does the second half.
fn emp_now(g: &mut G, i: &Item, o: O, ab: u8) { if is_emp(g, o) { return } g.empower(o, i.p); let n = Info { o, ep: g.o(o).ep, ..Info::default() }; g.delay(i, ab, n, vec![], Dur::Turn, true) }
fn undo_emp(g: &mut G, i: &Item) -> R { if g.o(i.info.o).ep == i.info.ep { g.disempower(i.info.o) } Ok(()) }

pub fn add(m: &mut Map) {
    cards! { m;
        "Baccai Sandspinner" => emp(|c| { kwn(c, Kw::Deflect, 1); kwn(c, Kw::Assault, 2) }).a(empowers().cost(5, &[]).costf(|g, i, c| if g.n_runes(i.p) <= 4 { c.less_e(3, 0) })),
        "Blade Twirler" => s().a(on(moved()).once().t(player()).run(|g, i| { if let Some(q) = i.a() { g.burn((q - PLAYER0) as P, 1); } Ok(()) })),
        "Brittle Steel" => sp(vec![gear()], kills()),
        "Dune Surfer" => s().flag(flag::IGNORE_TANK),
        "Forsaken Baccai" => s().a(on(begin()).when(behind).run(grow_me(1))),
        "Oasis Raider" => s().a(on(begin()).when(behind).run(|g, i| { if let Some(o) = g.me(i) { g.give(o, 2); g.give_kw(o, Kw::Ganking, 1) } Ok(()) })),
        "Punching Poro" => emp(|c| c.might += 1).a(empowers().x(X::Discard(1))),
        "Ruthless Strike" => sp(vec![u().bf()], |g, i| { let n = if i.paid(0) { 5 } else { 3 }; hits(n)(g, i) }).extra(opt("Discard 1 to deal 5 instead?").x(X::Discard(1))),
        "Baccai Reaper" => s().a(on(attack()).may().cost(0, &[FURY]).text("Pay 1 Fury for Assault 2?").run(|g, i| { if let Some(o) = g.me(i) { g.give_kw(o, Kw::Assault, 2) } Ok(()) })),
        "Consuming Curse" => sp(vec![u().bf()], |g, i| { let n = 2 + same_name(g, i.p, i.src); hits(n)(g, i) }),
        "Pendulum Blade" => s().a(on(moved_bf()).eff().run(grow_me(2))),
        "Perfect Execution" => sp(vec![u()], |g, i| { for o in i.us() { g.ready(o); g.give_kw(o, Kw::Assault, 3) } Ok(()) }),
        "Shadow Assassin" => s().i_ready(|g, o, i| same_name(g, i.p, o) > 0),
        "Shadow Fiend" => emp(|c| kwn(c, Kw::Assault, 3)),
        "Decree of Rage" => sp(vec![eu().f(|g, _, o| g.c(o).dom & CALM != 0)], hits(4)).flag(flag::NO_COUNTER),
        "Eclipse Dragon" => s().a(on(moved()).when(few).run(draws(1))),
        "Morgana, Vindictive" => s().a(on(play_me()).t(u()).run(|g, i| { if let Some(o) = i.a() { let n = g.o(o).damage; g.deal(i, o, n); } Ok(()) })),
        "Rage Amplifier" => s().stat(|g, m, o, c| if g.friends(m, o) && g.is_unit(o) { c.might += if is_emp(g, m) { 2 } else { 1 } }),
        "Renekton, Rage Fueled" => s().a(on(attack()).when(few).run(|g, i| { let l = g.here(i); for o in g.my_at(i.opp(), l).collect::<Vec<_>>() { g.deal(i, o, 2); } Ok(()) })),
        "Twilight Reveler" => s().a(on(attack()).t(fu().other()).run(readies())),
        "Akali, Deadly Weapon" => emp(|c| c.might += 1).a(on(moved()).may().t(u().bf().f(|g, i, o| g.loc(o) == i.info.loc || matches!(g.loc(o), Loc::Bf(b) if b as i16 == i.info.x))).text("Deal damage to a unit where Akali moved?").run(|g, i| { let n = if rm(g, i) { 2 } else { 1 }; hits(n)(g, i) })),
        "Endless Riches" => s().flag(flag::SKIP_DRAW | flag::PLAY_TRASH | flag::TRASH_BANISH).a(on(play_me()).run(|g, i| { for o in g.pl[i.p].hand.clone().into_iter().chain(g.pl[i.p].trash.clone()) { g.banish(o) } g.burn(i.p, 7); Ok(()) })),
        "Zed, From the Shadows" => s().extra(opt("Discard 1 to play a Shadow Clone?").x(X::Discard(1))).a(on(play_me()).when(paid0).run(clone)),
        "Affectionate Poro" => s().a(on(my_combat_ends()).when(|g, o| !g.o(o).hurt).run(draws(1))),
        "Esteemed Hierophant" => s().me(|g, m, c| if g.n_runes(g.ctrl(m)) >= 7 { c.fl |= chf::PREVENT_ENEMY }),
        "Field Musicians" => s().a(on(play_me()).t(u()).run(gives(3))),
        "Mournful Witness" => emp(|c| c.might += 2).a(on(my_combat_ends()).run(|g, i| { if let Some(o) = g.me(i) { g.empower(o, i.p) } Ok(()) })),
        "Ol' Poro" => s().can_play(|g, o| g.pl[g.o(o).ctrl as P].turns > 3),
        "Serene Ascetic" => emp(|c| { kwn(c, Kw::Deflect, 1); kwn(c, Kw::Shield, 3) }),
        "Frostcoat Mother" => emp(|c| c.might += 3).a(emp12()),
        "Pakaa Protector" => s().a(on(moved()).run(|g, i| { if let Some(&o) = g.reveal(i.p, 1)?.first() { if g.c(o).ty == Ty::Unit { g.draw_card(i.p, o) } else { g.to_trash(o); grow_me(2)(g, i)? } } Ok(()) })),
        "Resonating Strike" => sp(vec![bf().f(|g, i, b| g.holds(b, i.p)), fu().free().dep().f(|g, i, o| i.t.first().map_or(false, |t| t.o == o || g.can_move(o, g.loc(t.o), i.p)))], |g, i| { if let (Some(b), Some(o)) = (i.a(), i.b()) { let l = g.loc(b); g.go(o, l, i.p)?; g.give(o, 2) } Ok(()) }),
        "Sanction" => sp_modes(1, vec![
            mode("Empower a unit until end of turn", vec![u().f(|g, _, o| !is_emp(g, o))], |g, i| { if let Some(o) = i.a() { emp_now(g, i, o, 0) } Ok(()) }),
            mode("Disempower a unit until end of turn", vec![u().f(|g, _, o| is_emp(g, o))], |g, i| { if let Some(o) = i.a() { g.disempower(o); let n = Info { o, ep: g.o(o).ep, ..Info::default() }; g.delay(i, 1, n, vec![], Dur::Turn, true) } Ok(()) })])
            .a(delayed(at_end()).run(undo_emp)).a(delayed(at_end()).run(|g, i| { if let Some(o) = g.alive(&i.info) { g.empower(o, i.p) } Ok(()) })),
        "Sandstone Chimera" => s().flag(flag::ONE_CHANNEL),
        "Akali, Silent" => s().me(|g, m, c| if !g.in_combat(m) { c.fl |= chf::UNTARGET }).a(on(moved_bf()).run(grow_me(2))),
        "Riven, Shattered" => s().a(on(attack()).t(eu().here()).run(|g, i| { let n = g.attached(i.src).filter(|&o| g.is_equipment(o)).count() as i16; hits(2 * n)(g, i) })),
        "Shen, Scourge of Shadows" => s().a(on(hold()).when(pair).run(draws(1))),
        "Astral Heron" => s().a(on(you_card(|_, _, _, e| matches!(e, Ev::Play { nth: 1, .. }))).at_bf().run(|g, i| { g.add_pm(i.p, Pm::NextCardLess(2, 2)); Ok(()) })),
        "Helm of Suppression" => s().cost(|g, m, pc, c| if pc.ty == Some(Ty::Spell) && pc.p != g.ctrl(m) { c.e += 1; if is_emp(g, m) { c.pip(ANY) } }),
        "Apprentice Mage" => emp(|c| c.might += 1).a(on(empowered_me()).run(|g, i| g.predict(i.p, 2))),
        "Cloud Drake" => s().a(on(play_me()).run(draws(1))),
        "Dredge Up" => sp(vec![], draws(1)),
        "Grumpy Rockbear" => emp(|c| { kwn(c, Kw::Deflect, 1); kwn(c, Kw::Shield, 3) }).a(emp12()),
        "Iterative Design" => sp(vec![], mech),
        "Mesmerize" => sp_modes(1, vec![mode("Return a friendly unit to hand", vec![fu()], bounces()), mode("Give an enemy unit -2 Might", vec![eu()], weakens(2, -99))]),
        "Otterpus" => s().flag2(flag2::DRAW_FOR_POINT),
        "Questionable Tome" => s().a(empowers().exh()).a(act().x(X::Disempower).cost(1, &[]).exh().text("Draw 1").run(draws(1))),
        "Applied Researchers" => s().cost(|g, m, pc, c| if pc.ty == Some(Ty::Spell) && pc.p == g.ctrl(m) && is_emp(g, m) { c.less_pip(ANY); c.less_e(1, 1) }),
        "Clairvoyance" => sp(vec![], |g, i| { g.predict(i.p, 5)?; g.draw(i.p, 2); Ok(()) }),
        "Covert Informant" => s().a(on(moved()).empd().run(draws(1))),
        "Patched Porobot" => s().a(on(play_me()).when(|g, o| g.gears().filter(|&x| x != o && g.friends(x, o)).count() >= 3).run(draws(1))),
        "Shock Blast" => sp(vec![u().bf()], hits(4)).my_cost(|g, _, pc, c| if g.board.iter().chain(&g.pl[pc.p].legends).any(|&o| g.ctrl(o) == pc.p && is_emp(g, o)) { c.less_e(2, 0) }),
        "Sky Cruiser" => s().a(act().exh().x(X::DiscardGear).cost(1, &[]).t(u().bf()).text("Discard a gear: deal 4 to a unit at a battlefield").run(hits(4))),
        "Hextech Formula" => s().flag2(flag2::ENTERS_EXHAUSTED).a(act().exh().t(gear().other().f(|g, _, o| !is_emp(g, o))).text("Empower another gear").run(|g, i| { for o in i.us() { g.empower(o, i.p) } Ok(()) })),
        "Nasus, Guardian of Knowledge" => s().a(on(ev(E_DIE, |g, c, e| match *e { Ev::Die { o, .. } if g.is_unit(o) && g.ctrl(o) != c.p && g.at_bf(o) && g.loc(o) == g.loc(c.me) => Some(Info::default()), _ => None })).once().run(channels(1))),
        "Plaza Guardian" => s().my_cost(|g, _, pc, c| c.less_e(g.n_gear(pc.p), 0)),
        "Swain, Visionary" => s().a(on(conquer()).when(|g, o| g.pl[g.ctrl(o)].played_kinds == 7).run(points(1, "Swain, Visionary"))),
        "Bottled Constellation" => s().a(on(start_main()).when(|g, o| g.board.iter().filter(|&&x| x != o && g.friends(x, o)).count() >= 3).may().x(X::KillOtherPerm).x(X::KillOtherPerm).x(X::KillOtherPerm).text("Kill 3 other friendly units or gear to score 1 point?").run(points(1, "Bottled Constellation"))),
        "Jayce, Brilliant Inventor" => s().a(on(ev(E_PLAY, |g, c, e| match *e { Ev::Play { o, p, tok, .. } if o == c.me || (p == c.p && !tok && !g.o(o).token && g.is_gear(o) && g.pl[p].gear_played == 1) => Some(Info::default()), _ => None })).may().t(anything().exhausted().f(|_, i, o| o != i.src)).text("Ready something?").run(readies())),
        "Mel, Newly Awakened" => s().flag(flag::UNCOUNTERABLE_EMP).a(on(play_me()).run(draws(1))),
        "Brutal Hunter" => emp(|c| { c.might += 2; kwn(c, Kw::Ganking, 1) }),
        "Fretful Feline" => s().a(on(readied_me()).run(grow_me(2))),
        "Guttural Roar" => sp(vec![u()], |g, i| { for o in i.us() { let n = if is_emp(g, o) { 4 } else { 2 }; g.give(o, n) } Ok(()) }),
        "Jagged Cutlass" => s().eme(|_, _, c| c.fl |= chf::NO_ENEMY_MOVE),
        "Legion Marauder" => emp(|c| c.might += 1).a(empowers().cost(1, &[]).text("Empower for 1 energy")).a(empowers().cost(0, &[BODY]).text("Empower for 1 Body")),
        "Platewyrm Egg" => s().flag2(flag2::ENTERS_EXHAUSTED).a(empowers().cost(1, &[]).exh()).a(adds(Cost::e(1)).when(|g, o| !is_emp(g, o))).a(adds(Cost::e(2)).empd()),
        "Repair Specialist" => s().me(|g, m, c| kwn(c, Kw::Assault, g.n_gear(g.ctrl(m)).min(99) as i8)),
        "Tools of Empire" => s().a(act().exh().t(u()).text("Give a unit +2 Might, or +4 if this is Empowered").run(|g, i| { let n = if rm(g, i) { 4 } else { 2 }; gives(n)(g, i) })),
        "Baccai Witherclaw" => emp(|c| c.might += 2).a(on(die()).empd().run(channels(2))),
        "Dame the Despoiler" => s().a(on(att_def()).empd().t(u().here()).run(|g, i| { if let (Some(m), Some(o)) = (g.me(i), i.a()) { let n = (g.might(o) - g.might(m)).max(0); g.give(m, n); g.give(m, 1) } Ok(()) })),
        "Noxian Demolitionist" => s().a(on(conquer()).may().t(gear().f(|g, i, o| g.c(o).cost.e <= g.might(i.src))).text("Kill a gear?").run(kills())),
        "Onslaught" => sp(vec![u()], gives(6)),
        "Profiteer" => s().a(on(play_me()).may().t(anything().f(|g, i, o| g.ctrl(o) == i.p && is_emp(g, o)).say("Choose what to disempower")).t(anything().f(|g, _, o| not_rune(g, o) && !is_emp(g, o)).say("Choose what to empower")).text("Disempower something to empower something else?").run(|g, i| { if let (Some(a), Some(b)) = (i.a(), i.b()) { if is_emp(g, a) { g.disempower(a); g.empower(b, i.p) } } Ok(()) })),
        "Ambessa, The Wolf" => s().me(|g, m, c| if is_emp(g, m) { c.might += 3; if !g.in_combat(m) { c.fl |= chf::NO_DAMAGE } }),
        "Gangplank, Naval" => s(),
        "Hextech Disc" => s().a(empowers().exh()).a(act().x(X::Disempower).cost(1, &[]).exh().text("Play a 3 Might Mech").run(tokens_base(|t| t.mech, 1))),
        "Jayce, Hammer in Hand" => s().a(on(readied_me()).modes(vec![mode("Assault 2", vec![], kw_me(Kw::Assault, 2)), mode("Deflect 2", vec![], kw_me(Kw::Deflect, 2)), mode("Ganking", vec![], kw_me(Kw::Ganking, 1))])),
        "Wild Claw" => sp(vec![], |g, i| { let n = g.chain.len(); let p = i.p; g.dig_play(i, 5, Alt::LessE(5), |g, o| matches!(g.c(o).ty, Ty::Unit | Ty::Gear) && g.affords(p, o, Alt::LessE(5)))?; if g.chain.len() > n { let o = g.chain.last().unwrap().src; g.delay(i, 0, Info { o, ..Info::default() }, vec![], Dur::Turn, true) } Ok(()) })
            .a(delayed(ev(E_PLAY, |g, c, e| match *e { Ev::Play { o, .. } if o == c.info.o => Info::at(g, o), _ => None })).may().text("Empower it?").run(|g, i| { if let Some(o) = g.alive(&i.info) { g.empower(o, i.p) } Ok(()) })),
        "Cataclysmic Duel" => sp(vec![], |g, i| { let mut keep = vec![]; for p in [g.active, 1 - g.active] { let v: Vec<O> = g.my_units(p).collect(); keep.extend(g.pick1(p, "Choose the unit that survives", i.src, &v)?) } let v: Vec<O> = g.units().filter(|o| !keep.contains(o)).collect(); g.kill_r(&v, i.p as u8)?; Ok(()) }),
        "Corrupted Dragon" => s().i_ready(|g, _, i| !g.near(i.p)).a(on(attack()).may().t(eu().here().mm(5).any()).text("Move enemy units here to their base?").run(to_bases())),
        "Renekton, Brute" => emp(|c| { kwn(c, Kw::Deflect, 1); kwn(c, Kw::Ganking, 1) }).a(act().cost(1, &[]).text("+1 Might this turn").run(grow_me(1))).a(on(ev(E_BIG, |g, c, e| if matches!(*e, Ev::Big(o) if o == c.me) { Info::at(g, c.me) } else { None })).run(|g, i| { if let Some(o) = g.me(i) { g.empower(o, i.p) } Ok(()) })),
        "Kinkou Lifeblade" => emp(|c| { c.might += 1; kwn(c, Kw::Ganking, 1) }),
        "Mask Mother" => s().a(on(discarded_me()).may().cost(1, &[]).t(fu()).text("Pay 1 to give a friendly unit +2 Might?").run(gives(2))),
        "Shadow Order Disciple" => s().a(on(moved()).may().x(X::Burn(1)).text("Burn 1 for +1 Might?").run(grow_me(1))),
        "Shadowblade Lurker" => s().my_cost(|g, o, pc, c| c.less_e(2 * same_name(g, pc.p, o), 0)),
        "Spiderling" => s().me(|g, m, c| c.might += g.my_at(g.ctrl(m), g.loc(m)).filter(|&o| o != m && g.c(o).name == "Spiderling").count() as i16),
        "Stargazer" => s().cost(|g, m, pc, c| if pc.p == g.ctrl(m) && pc.ty == Some(Ty::Spell) && pc.item.from == Zone::Trash && g.flow_of(pc.p, pc.o).is_some() { c.less_e(2, 1) }),
        "Tornado Warrior" => s().a(on(play_me()).when(|g, o| g.how(o).map_or(false, |i| i.from == Zone::Facedown)).may().t(perm().here().f(|g, _, o| !is_emp(g, o))).text("Empower something here this turn?").run(|g, i| { if let Some(o) = i.a() { emp_now(g, i, o, 1) } Ok(()) })).a(delayed(at_end()).run(undo_emp)),
        "Gust Monk" => s().extra(opt("Pay 1 to banish a card from a trash and give Assault 2?").cost(1, &[])).a(on(play_me()).when(paid0).t(trash()).t(u()).run(|g, i| { if let Some(o) = i.a() { g.banish(o); if let Some(x) = i.b() { g.give_kw(x, Kw::Assault, 2) } } Ok(()) })),
        "Ravenbloom Prefect" => s().a(on(ev(E_PLAY, |g, c, e| match *e { Ev::Play { o, p, .. } if p != c.p && g.is_gear(o) => Info::at(g, o), _ => None })).may().x(X::BanishMe).text("Banish this to banish that gear?").run(|g, i| { if let Some(o) = g.alive(&i.info) { g.banish(o) } Ok(()) })),
        "Shadows of the Past" => sp(vec![trash().ty(Ty::Unit).upto(2)], regrow()),
        "Tail-Cloaked Matriarch" => s().a(on(empowered_me()).may().t(trash().mine().ty(Ty::Unit).cheap(3)).text("Play a unit from your trash?").run(|g, i| { if let Some(o) = i.a() { g.play(i.p, o, Alt::Free, Some(Loc::Base(i.p as u8))); } Ok(()) })),
        "Twilight Step" => sp(vec![u().mm(3), dest()], moves()),
        "Wind and Ghosts" => sp(vec![u().bf()], |g, i| { if let Some(o) = i.a() { if g.might(o) <= 3 { g.banish(o) } else { g.to_hand(o) } } Ok(()) }),
        "Decree of Discord" => sp(vec![eu().f(|g, _, o| g.c(o).dom & ORDER != 0).any().total(5)], bounces()),
        "Forgotten Relic" => s().a(on(ev(E_PLAY | E_BEGIN, |_, c, e| match *e { Ev::Play { o, .. } if o == c.me => Some(Info::default()), Ev::Begin(p) if p == c.p => Some(Info::default()), _ => None })).run(|g, i| { for o in g.burn(i.p, 1) { if g.c(o).ty == Ty::Unit { let n = g.c(o).might; g.do_this(i, 1, Info { n, ..Info::default() }) } } Ok(()) })).a(ab().t(fu()).run(|g, i| { let n = i.info.n; gives(n)(g, i) })),
        "Mel, Defiant Soul" => s().a(empowers().x(X::DiscardSpell)).a(on(empowered_me()).t(eu().bf().mm(3)).run(|g, i| { for o in i.us() { g.banish(o) } Ok(()) })),
        "Minah Swiftfoot" => s().a(on(moved_bf()).modes(vec![mode("Each player discards 1", vec![], |g, _| { for p in [g.active, 1 - g.active] { g.discard(p, 1)?; } Ok(()) }), mode("Each player draws 1", vec![], |g, _| { for p in [g.active, 1 - g.active] { g.draw(p, 1) } Ok(()) })])),
        "Zed, Without a Sound" => s().a(on(conquer()).run(tokens_base(|t| t.clone, 1))).a(action().cost(1, &[CHAOS]).t(fu().f(|g, i, o| g.o(o).card == db().tok.clone && g.loc(o) != g.loc(i.src))).text("Swap places with a Shadow Clone").run(|g, i| { if let (Some(m), Some(o)) = (g.me(i), i.a()) { let (a, b) = (g.loc(m), g.loc(o)); g.go(m, b, i.p)?; g.go(o, a, i.p)?; } Ok(()) })),
        "Kennen, Storm of Shuriken" => s().a(on(play_me()).run(|g, i| { g.burn(i.p, 2); Ok(()) })).a(on(conquer()).t(trash().mine().ty(Ty::Spell)).run(|g, i| { if let Some(o) = i.a() { let ep = g.o(o).ep; g.add_pm(i.p, Pm::GiveFlow(o, ep)) } Ok(()) })),
        "Kharox" => s().a(on(empowered_me()).run(|g, i| { g.burn(i.opp(), 3); g.do_this(i, 1, Info::default()); Ok(()) })).a(ab().may().t(trash().f(|g, i, o| g.o(o).owner as P != i.p && g.c(o).ty == Ty::Unit)).text("Play a unit from their trash?").run(play_it())),
        "Ocean Drake" => s().place(open_bf).a(on(play_me()).may().t(u().f(|g, _, o| !g.tag(o, "Dragon"))).text("Return a non-Dragon unit to hand?").run(bounces())),
        "Dragon Form" => sp(vec![u()], |g, i| { for o in i.us() { g.add_mod(o, M::Base(5), Dur::Turn) } Ok(()) }),
        "Disciple of Shen" => s().me(|g, m, c| if pair(g, m) { kwn(c, Kw::Shield, 3) }),
        "Keeper of Law" => s().my_cost(|g, _, pc, c| if (0..g.bfs.len()).any(|b| g.bfs[b].ctrl as P == pc.p && g.units_at(Loc::Bf(b as u8)).count() == 2) { c.less_e(2, 0); c.less_pip(ORDER); }),
        "Masa, Crashing Thunder" => s().extra(opt("Pay 1 Order to stun an enemy unit?").cost(0, &[ORDER])).a(on(play_me()).when(paid0).t(eu().bf()).run(stuns())),
        "Reluctant Leader" => s().a(on(you_play(|g, c, o, _| o != c.me && g.is_unit(o))).run(grow_me(2))),
        "Solari Sunhawk" => emp(|c| { c.might += 1; kwn(c, Kw::Deflect, 2) }),
        "Escaped Grayback" => emp(|c| c.might += 2).a(empowers().x(X::KillUnit)),
        "Hungry Wolf" => s().a(act().cost(0, &[ORDER]).when(|g, o| g.pl[g.ctrl(o)].chosen_enemy > 0).once().text("Ready this and +1 Might").run(|g, i| { ready_me()(g, i)?; grow_me(1)(g, i) })),
        "Ki Barrier" => sp(vec![u()], |g, i| { for o in i.us() { g.add_mod(o, M::Prevent(7), Dur::Turn) } Ok(()) }),
        "Lacerate" => sp(vec![u()], |g, i| { if let Some(o) = i.a() { g.disempower(o); if g.might(o) <= 3 { g.kill_r(&[o], i.p as u8)?; } } Ok(()) }),
        "Noxian Emissary" => s().a(on(die()).empd().run(tokens_base(|t| t.recruit, 2))),
        "Sacred Protector" => s().me(|g, m, c| if !pair(g, m) { c.fl |= chf::NO_COMBAT_DMG }),
        "Aurok General" => s().stat(|g, m, o, c| if is_emp(g, m) && g.friends(m, o) && g.is_unit(o) && is_emp(g, o) { c.might += 2 }),
        "Fallen Feline" => s().flag2(flag2::NAMED_LOCK).a(on(play_me()).run(|g, i| {
            // spells the opponent's legend allows; what they have shown comes first
            let q = i.opp(); let dom = g.pl[q].legends.iter().fold(0, |d, &l| d | g.c(l).dom); let seen: Vec<u16> = g.pl[q].trash.iter().chain(&g.pl[q].banish).map(|&o| g.o(o).card).collect();
            let all: Vec<u16> = (0..db().cards.len() as u16).filter(|&c| { let k = card(c); k.ty == Ty::Spell && k.supported && !k.token && k.dom & !dom == 0 }).collect();
            let v: Vec<u16> = all.iter().copied().filter(|c| seen.contains(c)).chain(all.iter().copied().filter(|c| !seen.contains(c))).collect(); if v.is_empty() { return Ok(()) }
            let t: Vec<&'static str> = v.iter().map(|&c| card(c).name.as_str()).collect(); let k = g.choose_text(i.p, "Name a spell", i.src, &t)?; if let Some(o) = g.me(i) { g.om(o).named = v[k] } Ok(()) })),
        "Glowstone" => s().a(act().x(X::Disempower).exh().t(player()).text("Give this to a player").run(|g, i| { if let (Some(o), Some(q)) = (g.me(i), i.a()) { g.change_control(o, (q - PLAYER0) as P); g.recall(o) } Ok(()) }))
            .a(on(end_turn()).run(|g, i| { if let Some(o) = g.me(i) { g.kill_r(&[o], i.p as u8)?; } for o in g.my_units(i.p).collect::<Vec<_>>() { g.deal(i, o, 5); } Ok(()) })),
        "Ambessa, Respected and Feared" => emp(|c| kwn(c, Kw::Assault, 2)).a(on(attack()).empd().t(eu().here().f(|g, i, o| g.might(o) < g.might(i.src))).run(kills())),
        "Shady Spectacles" => s().a(on(ev(E_ATTACH, |_, c, e| if matches!(*e, Ev::Attach { g, .. } if g == c.via) { Some(Info::default()) } else { None })).eff().t(fu().other().say("Choose the unit to copy")).run(|g, i| {
            if let (Some(m), Some(o)) = (g.me(i), i.a()) { if g.o(i.via).host == m { let was = g.o(m).card; g.add_mod(m, M::WasCard(was), Dur::Perm); g.mods.last_mut().unwrap().src = i.via; g.become_copy(m, o) } } Ok(()) })),
        "Shen, Leader of the Kinkou Order" => s().a(on(hold()).when(pair).run(points(1, "Shen, Leader of the Kinkou Order"))),
        "Akali, Rogue Assassin" => s().a(action().exh().when(|g, o| g.active == g.ctrl(o)).t(fu().f(|g, _, o| g.show.map_or(false, |x| g.loc(o) == Loc::Bf(x.bf)))).text("Move a friendly unit in the showdown to base").run(|g, i| { if let Some(o) = i.a() { g.to_base(o, i.p); if rm(g, i) { g.ready(o) } } Ok(()) })),
        "Shuriken Flip" => sp(vec![eu().bf().upto(1), fu(), dest()], |g, i| { hits(2)(g, i)?; if let (Some(o), Some(l)) = (i.b(), g.dest(i)) { g.go(o, l, i.p)?; } Ok(()) }),
        "Renekton, Butcher of the Sands" => s().a(adds(Cost::e(2)).restr(3).cost(0, &[ANY, ANY])),
        "Dominus" => sp(vec![u()], |g, i| { for o in i.us() { let n = g.might(o); g.give(o, n); g.give_ab(o, i.src, 0, Dur::Turn) } Ok(()) }).a(act().cost(0, &[ANY, ANY]).text("Ready this").run(ready_me())),
        "Zed, Master of Shadows" => s().a(on(ev(E_BANISH, |g, c, e| match *e { Ev::Banish(o) if g.o(o).owner as P == c.p && !g.o(o).token => Some(Info::default()), _ => None })).run(|g, i| { g.empower(i.src, i.p); Ok(()) })).a(action().x(X::Disempower).exh().text("Discard 1, then draw 1").run(loot(1, 1))),
        "Death Mark" => sp(vec![], |g, i| { g.burn(i.p, 3); clone(g, i) }),
        "Siphoning Strike" => sp(vec![u().bf()], |g, i| { if let Some(o) = i.a() { if let Some(n) = Info::at(g, o) { g.delay(i, 0, n, vec![], Dur::Turn, true) } let n = if g.n_runes(i.p) >= 7 { 7 } else { 4 }; g.deal(i, o, n); } Ok(()) }).a(delayed(that_dies()).run(channels(1))),
        "Shen, Eye of Twilight" => s().a(action().exh().t(fu()).text("Give a friendly unit Tank").run(gives_kw(Kw::Tank, 1))),
        "Shadow Dash" => sp(vec![eu(), bf().dep().f(|g, i, b| g.n_at(i.p, g.loc(b)) > 0 && i.t.first().map_or(false, |t| t.o == b || !g.is_unit(t.o) || g.can_move(t.o, g.loc(b), i.p)))], |g, i| { if let (Some(o), Some(b)) = (i.a(), i.b()) { let l = g.loc(b); g.go(o, l, i.p)?; let v: Vec<O> = g.my_at(i.p, l).collect(); if v.len() == 2 { for x in v { g.give(x, 1) } } } Ok(()) }),
        "Jayce, Defender of Tomorrow" => s().a(act().cost(1, &[]).exh().t(gear().exhausted()).text("Ready a gear").run(readies())).a(act().cost(1, &[]).exh().empd().t(gear().exhausted().upto(2)).text("Ready 2 gear").run(readies())),
        "Acceleration Gate" => sp(vec![anything().f(|g, _, o| g.c(o).ty != Ty::Legend).exhausted().upto(4)], readies()),
        "Mel, Soul's Reflection" => s().a(on(you_empower()).run(emp_legend)).a(act().x(X::Disempower).exh().t(u().bf()).text("Give a unit at a battlefield -2 Might").run(weakens(2, -99))),
        "Rebuttal" => sp(vec![spell().f(|g, _, o| g.chain_by(o).map_or(false, |x| card(x.card).cost.e <= 4))], |g, i| { if let Some(o) = i.a() {
            if g.pay_may(i.p, Cost::pw(0, &[ANY]), "Pay 1 power to take control of it instead of countering it?", i.src)? {
                if let Some(k) = g.chain.iter().position(|x| x.id + CHAIN0 == o) { g.chain[k].p = i.p; if !g.chain[k].t.is_empty() && g.yes(i.p, "Make new choices for it?", i.src)? { g.retarget(o, i.p)? } }
            } else { g.counter(o); } } Ok(()) }),
        "Ambessa, Matriarch of War" => s().a(on(you_empower()).run(emp_legend)).a(act().x(X::Disempower).cost(0, &[ANY]).exh().t(u()).text("Ready a unit").run(readies())),
        "Public Execution" => sp(vec![fu().f(|g, i, o| g.my_units(i.opp()).any(|x| g.might(x) < g.might(o))), eu().dep().f(|g, i, o| i.t.first().map_or(false, |t| g.might(o) < g.might(t.o) || t.o == o))], |g, i| { if let (Some(a), Some(b)) = (i.a(), i.b()) { if g.might(b) < g.might(a) { g.kill_r(&[b], i.p as u8)?; } } Ok(()) }),
        "Kennen, Heart of the Tempest" => s().a(on(you_card(|_, _, _, e| matches!(e, Ev::Play { from, .. } if *from != Zone::Hand))).run(emp_legend)).a(action().x(X::Disempower).exh().t(u()).text("Give a unit Assault 2").run(gives_kw(Kw::Assault, 2))),
        // ---- battlefields ----
        "Dragon Roost" => s().give_place(|g, _, o, _| g.c(o).tag("Dragon")).cost(|g, m, pc, c| if pc.ty == Some(Ty::Unit) && card(pc.item.card).tag("Dragon") && pc.item.loc == g.loc(m) && !g.holds(m, pc.p) { c.pip(ANY); c.pip(ANY) }),
        "Heisho, Shell of the World" => s().flag(flag::HERE_IGNORE_DEFLECT),
        "Kinkou Temple" => s().stat2(|g, m, o, c| if g.loc(o) == g.loc(m) && g.is_unit(o) && c.kw[Kw::Tank as usize] > 0 { c.might += 1 }),
        "Mystic Vortex" => s().cost(|g, m, pc, c| if pc.ty.is_some() && g.show.map_or(false, |x| g.loc(m) == Loc::Bf(x.bf)) && g.card_kw(pc.o, Kw::Reaction) > 0 { c.pip(ANY) }),
        "Piltovan Forge" => s().cost(|g, m, pc, c| if pc.ty.is_none() && pc.item.kind == IK::Act && g.is_gear(pc.o) && g.holds(m, pc.p) && g.pl[pc.p].gear_abs == 0 { c.less_e(1, 0) }),
        "Protective Sands" => s().a(on(conquer_here()).ok(|g, i| g.n_runes(i.p) <= 4).may().cost(1, &[]).text("Pay 1 to draw 1?").run(draws(1))),
        "Sandswept Tomb" => s().cost(|g, m, pc, c| if pc.ty == Some(Ty::Spell) && pc.item.t.iter().any(|t| g.on_board(t.o) && g.is_unit(t.o) && g.ctrl(t.o) == pc.p && g.loc(t.o) == g.loc(m)) { c.less_pip(ANY); }),
        "Shadow Temple" => s().a(on(hold_here()).run(|g, i| { g.burn(i.p, 3); Ok(()) })),
        "Threshold of the Gray" => s().a(on(defend_here()).run(|g, _| { for p in 0..2 { g.add_pool(p, &Cost::e(1), 0) } Ok(()) })),
    }
}
fn kw_me(k: Kw, n: i8) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| { if let Some(o) = g.me(i) { g.give_kw(o, k, n) } Ok(()) } }
fn you_empower() -> (u64, Trig) { ev(E_EMP, |_, c, e| if matches!(*e, Ev::Empower(o, p) if o != c.me && p == c.p) { Some(Info::default()) } else { None }) }
fn emp_legend(g: &mut G, i: &Item) -> R { g.empower(i.src, i.p); Ok(()) }
