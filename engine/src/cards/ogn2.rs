//! Origins, second half, and the Proving Grounds decks.
use super::*;
use crate::{cards, play::*};

pub fn add(m: &mut Map) {
    cards! { m;
        "Stacked Deck" => sp(vec![], |g, i| { g.dig(i.p, 3, i.src, false, |_, _| true)?; Ok(()) }),
        "The Syren" => s().a(act().cost(1, &[]).exh().t(fu().bf()).text("Move a friendly unit to its base").run(to_bases())),
        "Treasure Trove" => s().a(on(ev(E_LEAVE, |_, c, e| match *e { Ev::Leave(o) if o == c.me => Some(Info::default()), _ => None })).run(|g, i| { g.draw(i.p, 1); g.channel(i.p, 1, true); Ok(()) })).a(act().cost(0, &[CHAOS]).exh().x(X::KillMe).text("Kill Treasure Trove").run(|_, _| Ok(()))),
        "Whirlwind" => sp(vec![], |g, i| { for p in [i.opp(), i.p] { let v: Vec<O> = g.units().collect(); if let Some(o) = g.pick_may(p, "Return a unit to its owner's hand?", i.src, &v)? { g.to_hand(o) } } Ok(()) }),
        "Zaunite Bouncer" => s().a(on(play_me()).t(u().bf().other()).run(bounces())),
        "Kayn, Unleashed" => s().me(|g, m, c| if g.o(m).moves >= 2 { c.fl |= chf::NO_DAMAGE }),
        "Kog'Maw, Caustic" => s().a(on(die()).run(|g, i| { if let Loc::Bf(_) = i.info.loc { for o in g.units_at(i.info.loc).collect::<Vec<_>>() { g.deal(i, o, 4); } } Ok(()) })),
        "Maddened Marauder" => s().a(on(play_me()).t(u().bf()).run(to_bases())),
        "Mindsplitter" => s().a(on(play_me()).run(|g, i| { let q = i.opp(); let h = g.pl[q].hand.clone(); g.show_cards(q, &h); if let Some(o) = g.pick1(i.p, "Choose a card they discard", i.src, &h)? { g.discard_card(q, o); g.emit(Ev::DiscardGroup(q)) } Ok(()) })),
        "Miss Fortune, Buccaneer" => s().place(open_bf).give_place(|g, m, o, b| g.o(o).ctrl as P == g.ctrl(m) && open_bf(g, o, b)),
        "Nocturne, Horrifying" => s().flag2(flag2::NOCTURNE),
        "Rhasa the Sunderer" => s().my_cost(|g, _, pc, c| { let n = g.pl[pc.p].trash.len() as i16; c.less_e(n, 0) }),
        "Teemo, Scout" => s().a(on(play_me()).run(|g, i| { if let Some(o) = g.me(i) { g.give(o, 3) } Ok(()) })),
        "Twisted Fate, Gambler" => s().a(on(attack()).run(|g, i| {
            let Some(&r) = g.pl[i.p].rdeck.last() else { return Ok(()) }; g.show_cards(i.p, &[r]); let d = g.c(r).dom; g.recycle(&[r]);
            let l = g.here(i); let v: Vec<O> = g.my_at(i.opp(), l).collect();
            if d == FURY { if let Some(o) = g.pick1(i.p, "Deal 2 to one enemy unit here and 1 to the others", i.src, &v)? { for x in v { g.deal(i, x, if x == o { 2 } else { 1 }); } } }
            if d == MIND { g.draw(i.p, 1) }
            if d == ORDER { let v: Vec<O> = g.my_units(i.opp()).collect(); if let Some(o) = g.pick1(i.p, "Stun an enemy unit", i.src, &v)? { g.stun(i, o) } } Ok(()) })),
        "Invert Timelines" => sp(vec![], |g, i| { for p in [i.opp(), i.p] { let n = g.pl[p].hand.len(); if n > 0 { for o in g.pl[p].hand.clone() { g.discard_card(p, o) } g.emit(Ev::DiscardGroup(p)) } } for p in [i.p, i.opp()] { g.draw(p, 4) } Ok(()) }),
        "Jinx, Rebel" => s().a(on(ev(E_DISCG, |_, c, e| match *e { Ev::DiscardGroup(p) if p == c.p => Some(Info::default()), _ => None })).run(|g, i| { if let Some(o) = g.me(i) { g.ready(o); g.give(o, 1) } Ok(()) })),
        "Possession" => sp(vec![eu().bf()], |g, i| { if let Some(o) = i.a() { g.change_control(o, i.p); g.recall(o) } Ok(()) }),
        "Seal of Discord" => s().a(adds(Cost::pw(0, &[CHAOS]))), "Seal of Unity" => s().a(adds(Cost::pw(0, &[ORDER]))),
        "Yasuo, Windrider" => s().a(on(moved()).when(|g, o| g.o(o).moves == 3).run(|g, i| { g.gain(i.p, 1, "Yasuo, Windrider"); Ok(()) })),
        "Back to Back" => sp(vec![fu().n(2)], gives(2)),
        "Cruel Patron" => s().extra(must("Kill a friendly unit").x(X::KillUnit)),
        "Forge of the Future" => s().a(on(play_me()).run(tokens_base(|t| t.recruit, 1))).a(act().x(X::KillMe).t(trash().upto(4)).text("Kill this: recycle up to 4 cards from trashes").run(|g, i| { g.recycle(&i.us()); Ok(()) })),
        "Soaring Scout" => s().a(on(die()).run(channels(1))),
        "Trifarian Gloryseeker" => s().a(on(play_me()).legion().run(buff_me())),
        "Vanguard Captain" => s().a(on(play_me()).legion().run(tokens_here(|t| t.recruit, 2))),
        "Facebreaker" => sp(vec![fu().bf().f(|g, i, o| g.n_at(i.opp(), g.loc(o)) > 0), eu().bf().dep().f(|g, i, o| i.t.first().map_or(true, |t| g.loc(t.o) == g.loc(o)))], |g, i| { for o in [i.a(), i.b()].into_iter().flatten() { g.stun(i, o) } Ok(()) }),
        "Noxian Drummer" => s().a(on(moved_bf()).run(|g, i| { if let Some(o) = g.me(i) { let l = g.loc(o); g.token(i.p, db().tok.recruit, l, false)?; } Ok(()) })),
        "Peak Guardian" => s().a(on(play_me()).run(|g, i| { if let Some(o) = g.me(i) { g.buff(o); if g.at_bf(o) { let l = g.loc(o); for x in g.my_at(i.p, l).collect::<Vec<_>>() { if x != o { g.buff(x); } } } } Ok(()) })),
        "Solari Chief" => s().a(on(play_me()).t(eu()).run(|g, i| { if let Some(o) = i.a() { if g.o(o).stunned { g.kill_r(&[o], i.p as u8)?; } else { g.stun(i, o) } } Ok(()) })),
        "Spectral Matron" => s().a(on(play_me()).may().t(trash().mine().ty(Ty::Unit).cheap(3)).text("Play a unit from your trash for free?").run(|g, i| { if let Some(o) = i.a() { g.play(i.p, o, Alt::Free, None); } Ok(()) })),
        "Symbol of the Solari" => s().flag2(flag2::TIE_RECALL),
        "Vanguard Helm" => s().a(on(ev(E_DIE, |g, c, e| match *e { Ev::Die { o, .. } if g.is_unit(o) && g.ctrl(o) == c.p && g.o(o).buffs > 0 => Info::dead(g, o), _ => None })).t(fu().f(|_, i, o| o != i.info.o)).run(buffs())),
        "Vengeance" => sp(vec![u()], kills()),
        "Albus Ferros" => s().a(on(play_me()).run(|g, i| { let v: Vec<O> = g.my_units(i.p).filter(|&o| g.o(o).buffs > 0).collect(); let v = g.pick(i.p, "Spend any number of buffs to channel that many runes", i.src, &v, 0, v.len())?; for &o in &v { g.unbuff(o) } if !v.is_empty() { g.channel(i.p, v.len(), true); } Ok(()) })),
        "Commander Ledros" => s().extra(opt("How many friendly units do you kill? Each makes it cost 1 Order less").x(X::KillUnit).less(0, &[ORDER]).many()),
        "Grand Strategem" => sp(vec![], |g, i| { for o in g.my_units(i.p).collect::<Vec<_>>() { g.give(o, 5) } Ok(()) }),
        "Harnessed Dragon" => s().a(on(play_me()).t(eu()).run(kills())),
        "Karma, Channeler" => s().a(on(ev(E_RECYC, |_, c, e| match *e { Ev::Recycled(p) if p == c.p => Some(Info::default()), _ => None })).t(fu()).run(buffs())),
        "Karthus, Eternal" => s().flag(flag::EXTRA_DEATHKNELL),
        "King's Edict" => sp(vec![], |g, i| { let v: Vec<O> = g.units().filter(|&o| g.ctrl(o) != i.p).collect(); if let Some(o) = g.pick1(i.opp(), "Choose a unit to kill", i.src, &v)? { g.kill_r(&[o], i.p as u8)?; } Ok(()) }),
        "Leona, Determined" => s().a(on(attack()).t(eu().here()).run(stuns())),
        "Machine Evangel" => s().a(on(die()).run(tokens_base(|t| t.recruit, 3))),
        "Baited Hook" => s().a(act().cost(1, &[ORDER]).exh().t(fu()).text("Kill a friendly unit to play a unit from your top 5 cards").run(|g, i| {
            let Some(o) = i.a() else { return Ok(()) }; let n = g.might(o); if g.kill_r(&[o], i.p as u8)?.is_empty() { return Ok(()) }
            g.dig_play(i, 5, Alt::Free, move |g, o| g.c(o).ty == Ty::Unit && g.c(o).might <= n + 1) })),
        "Darius, Executioner" => s().a(on(play_me()).legion().run(ready_me())).stat(others_here(1)),
        "Divine Judgment" => sp(vec![], |g, i| {
            let mut rest: Vec<O> = vec![];
            for p in [g.active, 1 - g.active] {
                let un: Vec<O> = g.my_units(p).collect(); let ge: Vec<O> = g.gears().filter(|&o| g.ctrl(o) == p && !g.is_unit(o)).collect(); let ru = g.pl[p].runes.clone(); let ha = g.pl[p].hand.clone();
                for (v, say) in [(un, "Choose 2 units to keep"), (ge, "Choose 2 gear to keep"), (ru, "Choose 2 runes to keep"), (ha, "Choose 2 cards in hand to keep")] { let n = v.len().min(2); let k = g.pick(p, say, i.src, &v, n, n)?; rest.extend(v.into_iter().filter(|o| !k.contains(o))) }
            }
            g.recycle(&rest); Ok(()) }),
        "Viktor, Leader" => s().a(on(ev(E_DIE, |g, c, e| match *e { Ev::Die { o, .. } if o != c.me && g.is_unit(o) && g.ctrl(o) == c.p && !g.tag(o, "Recruit") => Some(Info::default()), _ => None })).run(tokens_base(|t| t.recruit, 1))),
        "Kai'Sa, Daughter of the Void" => s().a(adds(Cost::pw(0, &[ANY])).restr(1)),
        "Icathian Rain" => sp(vec![u(), u(), u(), u(), u(), u()], |g, i| { for k in 0..6 { if let Some(o) = i.one(k) { g.deal(i, o, 2); } } Ok(()) }),
        "Volibear, Relentless Storm" => s().a(on(you_play(|g, _, o, _| g.is_unit(o) && g.might(o) >= 5)).may().exh().text("Exhaust Volibear to channel 1 rune exhausted?").run(channels(1))),
        "Stormbringer" => sp(vec![fu().base(), bf()], |g, i| { if let (Some(a), Some(b)) = (i.a(), i.b()) { let (n, l) = (g.might(a), g.loc(b)); for o in g.my_at(i.opp(), l).collect::<Vec<_>>() { g.strike(a, o, n, i); } g.go(a, l, i.p)?; } Ok(()) }),
        "Jinx, Loose Cannon" => s().a(on(begin()).run(|g, i| { if g.pl[i.p].hand.len() <= 1 { g.draw(i.p, 1) } Ok(()) })),
        "Super Mega Death Rocket!" => sp(vec![u()], hits(5)).a(on(you_conquer()).in_trash().may().x(X::Discard(1)).text("Discard 1 to return Super Mega Death Rocket! to your hand?").run(|g, i| { if g.o(i.src).zone == Zone::Trash { g.to_hand(i.src) } Ok(()) })),
        "Darius, Hand of Noxus" => s().a(adds(Cost::e(1)).legion()),
        "Noxian Guillotine" => sp(vec![u()], |g, i| { if let Some(o) = i.a() { if g.legion(i.p, i.src) { g.kill_r(&[o], i.p as u8)?; } else { g.add_mod(o, M::DieKill, Dur::Turn) } } Ok(()) }),
        "Ahri, Nine-Tailed Fox" => s().a(on(ev(E_ATT, |g, c, e| match *e { Ev::Attack(o) if g.ctrl(o) != c.p && matches!(g.loc(o), Loc::Bf(b) if g.bfs[b as usize].ctrl as P == c.p) => Info::at(g, o), _ => None })).run(|g, i| { if let Some(o) = g.alive(&i.info) { g.weaken(i, o, 1, 1) } Ok(()) })),
        "Fox-Fire" => sp(vec![u().bf().any().same().total(4)], kills()),
        "Lee Sin, Blind Monk" => s().a(act().cost(1, &[]).exh().t(fu()).text("Buff a friendly unit").run(buffs())),
        "Dragon's Rage" => sp(vec![eu(), dest()], |g, i| { if let (Some(o), Some(l)) = (i.a(), g.dest(i)) { if g.go(o, l, i.p)? { if let Some(n) = Info::at(g, o) { g.do_this(i, 0, n) } } } Ok(()) })
            .a(ab().t(eu().free().f(|g, i, o| o != i.info.o && g.loc(o) == i.info.loc)).run(|g, i| { if let (Some(a), Some(b)) = (g.alive(&i.info), i.a()) { g.fight(i, a, b) } Ok(()) })),
        "Yasuo, Unforgiven" => s().a(act().cost(2, &[]).exh().t(fu()).t(dest().f(|g, i, o| i.t.first().map_or(true, |t| (o >= PLAYER0) == g.at_bf(t.o)))).text("Move a friendly unit to or from its base").run(moves())),
        "Last Breath" => sp(vec![fu(), eu().bf()], |g, i| { if let Some(a) = i.a() { g.ready(a); let n = g.might(a); if let Some(b) = i.b() { g.strike(a, b, n, i); } } Ok(()) }),
        "Leona, Radiant Dawn" => s().a(on(you_stun()).t(fu()).run(buffs())),
        "Zenith Blade" => sp(vec![eu().bf(), fu().upto(1).free().dep().f(|g, i, o| i.t.first().map_or(false, |t| g.loc(t.o) != g.loc(o))).say("Move a friendly unit there?")], |g, i| { if let Some(e) = i.a() { g.stun(i, e); if let Some(o) = i.b() { let l = g.loc(e); if g.at_bf(e) { g.go(o, l, i.p)?; } } } Ok(()) }),
        "Teemo, Swift Scout" => s().flag(flag::CHEAP_HIDE).a(act().cost(1, &[]).exh().when(|g, o| !teemos(g, g.ctrl(o)).is_empty()).text("Return a Teemo unit to your hand").run(|g, i| { let v = teemos(g, i.p); if let Some(o) = g.pick1(i.p, "Choose a Teemo", i.src, &v)? { g.to_hand(o) } Ok(()) })),
        "Guerilla Warfare" => sp(vec![trash().mine().f(|g, _, o| g.c(o).kw[Kw::Hidden as usize] > 0).upto(2)], |g, i| { for o in i.us() { g.to_hand(o) } g.add_pm(i.p, Pm::FreeHide); Ok(()) }),
        "Viktor, Herald of the Arcane" => s().a(act().cost(1, &[]).exh().text("Play a 1 Might Recruit").run(|g, i| { g.token_i(i, db().tok.recruit, false)?; Ok(()) })),
        "Siphon Power" => sp(vec![bf()], |g, i| { if let Some(b) = i.a() { let l = g.loc(b); for o in g.units_at(l).collect::<Vec<_>>() { if g.ctrl(o) == i.p { g.give(o, 1) } else { g.weaken(i, o, 1, 1) } } } Ok(()) }),
        "Miss Fortune, Bounty Hunter" => s().a(act().exh().t(u()).text("Give a unit Ganking this turn").run(gives_kw(Kw::Ganking, 1))),
        "Bullet Time" => sp(vec![bf()], |g, i| {
            let Some(b) = i.a() else { return Ok(()) }; let c = |n: i16| Cost::pw(0, &vec![ANY; n as usize]); let mut hi = 0; while hi < 10 && g.can_pay(i.p, &c(hi + 1), EFFECT) { hi += 1 }
            let n = g.number(i.p, "How much power do you pay? It deals that much damage", i.src, 0, hi)?; if n > 0 { g.pay(i.p, &c(n), EFFECT, &[])?; let l = g.loc(b); for o in g.my_at(i.opp(), l).collect::<Vec<_>>() { g.deal(i, o, n); } } Ok(()) }),
        // ---- battlefields ----
        "Altar to Unity" => s().a(on(hold_here()).run(tokens_base(|t| t.recruit, 1))),
        "Aspirant's Climb" => s().flag(flag::MORE_POINTS),
        "Back-Alley Bar" => s().a(on(moved_from_here()).run(|g, i| { if let Some(o) = g.alive(&i.info) { g.give(o, 1) } Ok(()) })),
        "Bandle Tree" => s().flag(flag::EXTRA_HIDE),
        "Fortified Position" => s().a(on(defend_here()).t(u()).run(|g, i| { if let Some(o) = i.a() { g.add_mod(o, M::Kw(Kw::Shield, 2), Dur::Combat) } Ok(()) })),
        "Grove of the God-Willow" => s().a(on(hold_here()).run(draws(1))),
        "Hallowed Tomb" => s().a(on(hold_here()).ok(|g, i| g.pl[i.p].champ.is_none() && chosen_in_trash(g, i.p).is_some()).may().text("Return your Chosen Champion to your Champion Zone?").run(|g, i| { if g.pl[i.p].champ.is_none() { if let Some(o) = chosen_in_trash(g, i.p) { g.to_zone(o, Zone::Champion, true) } } Ok(()) })),
        "Navori Fighting Pit" => s().a(on(hold_here()).t(u().here()).run(buffs())),
        "Obelisk of Power" => s().a(on(first_begin()).run(|g, i| { g.channel(i.p, 1, false); Ok(()) })),
        "Reaver's Row" => s().a(on(defend_here()).may().t(fu().here()).text("Move a friendly unit here to base?").run(to_bases())),
        "Reckoner's Arena" => s().a(on(hold_here()).run(|g, i| { g.conquer_effects(i.p, i.info.loc); Ok(()) })),
        "Startipped Peak" => s().a(on(hold_here()).may().text("Channel 1 rune exhausted?").run(channels(1))),
        "Targon's Peak" => s().a(on(conquer_here()).run(|g, i| { g.delay(i, 1, Info::default(), vec![], Dur::Turn, true); Ok(()) })).a(delayed(any_end()).run(|g, i| { g.ready_runes(i.p, 2); Ok(()) })),
        "The Arena's Greatest" => s().a(on(first_begin()).run(|g, i| { g.gain(i.p, 1, "The Arena's Greatest"); Ok(()) })),
        "The Dreaming Tree" => s().a(on(ev(E_CHOOSE, |g, c, e| match *e { Ev::Choose { o, p, spell: true } if g.ctrl(o) == p && g.is_unit(o) && g.loc(o) == g.loc(c.me) && g.o(c.me).mem & (1 << (28 + p)) == 0 => Some(Info { p: p as u8, ..Info::default() }), _ => None })).run(|g, i| { let b = 1 << (28 + i.p); if g.o(i.src).mem & b == 0 { g.om(i.src).mem |= b; g.draw(i.p, 1) } Ok(()) })),
        "The Grand Plaza" => s().a(on(hold_here()).run(|g, i| { if g.n_at(i.p, i.info.loc) >= 7 { g.win(i.p, "The Grand Plaza") } Ok(()) })),
        "Vilemaw's Lair" => s().flag(flag::NO_LEAVE_TO_BASE),
        "Void Gate" => s().bonus(|g, m, _, o| (g.loc(o) == g.loc(m)) as i16),
        "Windswept Hillock" => s().stat(|g, m, o, c| if g.loc(o) == g.loc(m) { c.kw[Kw::Ganking as usize] += 1 }),
        // ---- Proving Grounds ----
        "Annie, Fiery" => s().bonus(|g, m, i, _| (g.ctrl(m) == i.p) as i16),
        "Firestorm" => sp(vec![bf()], hits_there(3)),
        "Incinerate" => sp(vec![u().bf()], hits(2)),
        "Master Yi, Meditative" => s().me(|g, m, c| if g.n_runes(g.ctrl(m)) >= 8 { c.might += 4 }),
        "Lux, Illuminated" => s().a(on(you_play(|g, _, o, _| g.c(o).ty == Ty::Spell && g.c(o).cost.e >= 5)).run(|g, i| { if let Some(o) = g.me(i) { g.give(o, 3) } Ok(()) })),
        "Garen, Rugged" => s(),
        "Gentlemen's Duel" => sp(vec![fu(), eu()], |g, i| { if let Some(a) = i.a() { g.give(a, 3); if let Some(b) = i.b() { g.fight(i, a, b) } } Ok(()) }),
        "Master Yi, Honed" => s().i_ready(|_, _, _| true), "Vanguard Attendant" => s().i_ready(|_, _, _| true),
        "Annie, Stubborn" => s().a(on(play_me()).t(trash().mine().ty(Ty::Spell)).run(regrow())),
        "Flash" => sp(vec![fu().upto(2)], to_bases()),
        "Blast of Power" => sp(vec![u().bf()], kills()),
        "Garen, Commander" => s().stat(others_here(1)),
        "Lux, Crownguard" => s().a(adds(Cost::e(2)).restr(1)),
        "Recruit the Vanguard" => sp(vec![], |g, i| { for _ in 0..4 { g.token_i(i, db().tok.recruit, false)?; } Ok(()) }),
        "Annie, Dark Child" => s().a(on(end_turn()).run(|g, i| { g.ready_runes(i.p, 2); Ok(()) })),
        "Tibbers" => s().a(on(play_me()).run(|g, i| { for o in g.units().collect::<Vec<_>>() { if g.at_bf(o) { g.deal(i, o, 3); } } Ok(()) })),
        "Master Yi, Wuju Bladesman" => s().stat(|g, m, o, c| if g.friends(m, o) && g.o(o).role == 2 && g.alone(o) { c.might += 2 }),
        "Highlander" => sp(vec![fu()], |g, i| { if let Some(o) = i.a() { g.add_mod(o, M::Save, Dur::Turn) } Ok(()) }),
        "Lux, Lady of Luminosity" => s().a(on(you_play(|g, _, o, _| g.c(o).ty == Ty::Spell && g.c(o).cost.e >= 5)).run(draws(1))),
        "Final Spark" => sp(vec![u()], hits(8)),
        "Garen, Might of Demacia" => s().a(on(you_conquer()).run(|g, i| { if g.n_at(i.p, i.info.loc) >= 4 { g.draw(i.p, 2) } Ok(()) })),
        "Decisive Strike" => sp(vec![], |g, i| { for o in g.my_units(i.p).collect::<Vec<_>>() { g.give(o, 2) } Ok(()) }),
        // ---- Spiritforged, first cards ----
        "Bushwhack" => sp(vec![], |g, i| { g.add_pm(i.p, Pm::UnitsReady); g.gold(i.p, 1) }),
        "Detonate" => sp(vec![gear()], |g, i| { if let Some(o) = i.a() { let p = g.ctrl(o); g.kill_r(&[o], i.p as u8)?; g.draw(p, 2) } Ok(()) }),
    }
}
fn teemos(g: &G, p: P) -> Vec<O> { g.units().chain(g.pl[p].champ).filter(|&o| g.o(o).owner as P == p && g.c(o).tag("Teemo")).collect() }
/// Any copy of the Chosen Champion counts (103.3.a.3).
fn chosen_in_trash(g: &G, p: P) -> Option<O> { g.pl[p].trash.iter().rev().copied().find(|&o| g.o(o).card == g.chosen[p]) }
