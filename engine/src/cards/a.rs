//! Cards of the first six tournament decks.
use super::*;
use crate::{cards, play::*};

pub fn add(m: &mut Map) {
    cards! { m;
        // ---- battlefields ----
        "Minefield" => s().a(on(conquer_here()).run(|g, i| { g.burn(i.p, 2); Ok(()) })),
        "Ruined Monastery" => s().a(on(conquer_here()).may().x(X::Discard(1)).text("Discard 1 to channel 1 rune exhausted?").run(|g, i| { g.channel(i.p, 1, true); Ok(()) })),
        "Zaun Warrens" => s().a(on(conquer_here()).run(|g, i| { g.discard(i.p, 1)?; g.draw(i.p, 1); Ok(()) })),
        "Amateur Recital" => s().a(on(hold_here()).may().t(u().bf()).text("Move a unit at a battlefield to its base?").run(|g, i| { if let Some(o) = i.a() { g.to_base(o, i.p); } Ok(()) })),
        "Monastery of Hirana" => s().a(on(conquer_here()).may().x(X::SpendBuff).text("Spend a buff to draw 1?").run(draws(1))),
        "Valley of Idols" => s().a(on(played_here(|g, o| g.is_unit(o))).may().cost(1, &[]).text("Pay 1 to buff the unit?").run(|g, i| { if let Some(o) = g.alive(&i.info) { g.buff(o); } Ok(()) })),
        "Forbidding Waste" => s().stat(|g, m, o, c| if g.loc(o) == g.loc(m) && g.o(o).role == 2 && g.alone(o) { c.might -= 2 }),
        "Hunters' Circle" => s().cost(|g, m, pc, c| if let Loc::Bf(b) = g.loc(m) { if matches!(pc.ty, Some(Ty::Unit | Ty::Gear)) && pc.item.loc == g.loc(m) && g.active == pc.p && g.bfs[b as usize].played[pc.p] == 0 { c.less_e(1, 0) } }),
        "The Candlelit Sanctum" => s().a(on(conquer_here()).run(|g, i| g.predict(i.p, 2))),
        "Hall of Legends" => s().a(on(conquer_here()).may().cost(1, &[]).text("Pay 1 to ready your legend?").run(|g, i| { for l in g.pl[i.p].legends.clone() { g.ready(l) } Ok(()) })),
        "Seat of Power" => s().a(on(conquer_here()).run(|g, i| { let n = g.bfs.iter().filter(|b| b.ctrl as P == i.p && b.o != i.src).count(); g.draw(i.p, n); Ok(()) })),
        "Trifarian War Camp" => s().stat(|g, m, o, c| if g.loc(o) == g.loc(m) { c.might += 1 }),
        "Risen Altar" => s().cost(|g, m, pc, c| if pc.ty.is_none() && pc.item.card == db().tok.kw && pc.item.ab == KW_EMPOWER && g.is_unit(pc.o) && g.loc(pc.o) == g.loc(m) { cheaper(c) }),
        "Sunken Temple" => s().a(on(conquer_here()).ok(|g, i| g.my_at(i.p, i.info.loc).any(|o| g.might(o) >= 5)).may().cost(1, &[]).text("Pay 1 to draw 1?").run(draws(1))),
        "Frozen Fortress" => s().a(on(ev(E_BEGIN, |_, _, e| if let Ev::Begin(p) = *e { Some(Info { p: p as u8, ..Info::default() }) } else { None })).run(|g, i| { for o in g.units_at(g.loc(i.src)).collect::<Vec<_>>() { g.deal(i, o, 1); } Ok(()) })),
        "Rockfall Path" => s().flag(flag::NO_PLAY_HERE),
        "Sigil of the Storm" => s().a(on(conquer_here()).run(|g, i| { let v = g.pl[i.p].runes.clone(); if let Some(o) = g.pick1(i.p, "Recycle one of your runes", i.src, &v)? { g.recycle(&[o]) } Ok(()) })),
        "Baron Pit" => s().flag(flag::ANY_MOVE_HERE),

        // ---- legends ----
        "Sett, The Boss" => s().a(on(you_conquer()).run(|g, i| { g.ready(i.src); Ok(()) }))
            .save(|g, me, _, o| {
                let p = g.ctrl(me);
                if !g.is_unit(o) || g.ctrl(o) != p || g.o(o).buffs == 0 || g.o(me).exhausted { return Ok(false) }
                if !g.pay_may(p, Cost::pw(0, &[BODY | ORDER]), "Sett: spend its buff to save this unit?", o)? { return Ok(false) }
                g.exhaust(me); g.unbuff(o); g.save(o); Ok(true)
            }),
        "Rek'Sai, Void Burrower" => s().a(on(you_conquer()).may().x(X::Exh).text("Exhaust Rek'Sai to reveal the top 2 cards?").run(|g, i| reksai(g, i, None))),
        "Azir, Emperor of the Sands" => s().stat(|g, m, o, c| if g.o(o).card == db().tok.soldier && g.friends(m, o) { c.kw[Kw::Weaponmaster as usize] = 1 })
            .a(act().cost(1, &[]).exh().when(|g, o| g.pl[g.ctrl(o)].equip_played).text("Play a 2 Might Sand Soldier to your base").run(|g, i| { g.token(i.p, db().tok.soldier, Loc::Base(i.p as u8), false)?; Ok(()) })),
        "Fiora, Grand Duelist" => s().a(on(ev(E_MIGHTY, |g, c, e| if let Ev::Mighty(o) = *e { if g.ctrl(o) == c.p { return Info::at(g, o) } None } else { None })).may().x(X::Exh).text("Exhaust Fiora to channel 1 rune exhausted?").run(|g, i| { g.channel(i.p, 1, true); Ok(()) })),
        "Nasus, Curator of the Sands" => s().a(on(ev(E_PLAY | E_USED, |g, c, e| match *e {
                Ev::Play { o, p, tok: false, .. } if p == c.p && g.c(o).ty != Ty::Spell && g.c(o).cost.e >= 7 => Some(Info::default()),
                Ev::Used { p, e, act: true, .. } if p == c.p && e >= 7 => Some(Info::default()), _ => None })).may().x(X::Exh).text("Exhaust Nasus to ready up to 2 runes?").run(|g, i| { g.ready_runes(i.p, 2); Ok(()) })),

        // ---- units ----
        "Kennen, Keeper of Balance" => s()
            .a(on(play_me()).may().cost(2, &[]).t(u()).text("Pay 2 to stun a unit?").run(|g, i| { if let Some(o) = i.a() { g.stun(i, o) } Ok(()) }))
            .a(on(attack()).may().cost(2, &[]).t(u()).text("Pay 2 to stun a unit?").run(|g, i| { if let Some(o) = i.a() { g.stun(i, o) } Ok(()) }))
            .me(|g, m, c| if g.at_bf(m) && g.units_at(g.loc(m)).any(|o| g.o(o).stunned && !g.friends(o, m)) { c.might += 2 }),
        "Bedeviling Stranger" => s().a(on(play_me()).t(bf()).t(eu().upto(1).dep().f(|g, i, o| i.t.first().map_or(false, |t| g.loc(t.o) == g.loc(o) && g.units_at(g.loc(o)).count() >= 4)).say("Return an enemy unit there to hand?"))
            .run(|g, i| { if let Some(o) = i.b() { g.to_hand(o) } Ok(()) })),
        "Carrion Dredger" => s().a(on(die()).run(|g, i| bird(g, i))),
        "Hunting Dog" => s().a(on(die()).run(|g, i| bird(g, i))),
        "Tideturner" => s().a(on(play_me()).may().t(fu().other().free().f(|g, i, o| g.loc(o) != g.loc(i.src))).text("Swap places with a unit of yours?").run(|g, i| {
            if let (Some(a), Some(b)) = (g.me(i), i.a()) { let (x, y) = (g.loc(a), g.loc(b)); g.go(a, y, i.p)?; g.go(b, x, i.p)?; } Ok(()) })),
        "Traveling Merchant" => s().a(on(moved()).run(|g, i| { g.discard(i.p, 1)?; g.draw(i.p, 1); Ok(()) })),
        "Vex, Apathetic" => s().a(on(ev(E_PLAY, |g, c, e| match *e { Ev::Play { o, p, .. } if p != c.p && g.is_unit(o) => Info::at(g, o), _ => None })).at_bf().run(|g, i| {
            if let Some(o) = g.alive(&i.info) { g.stun(i, o); g.add_mod(o, M::NoMoveP(i.opp() as u8), Dur::Turn) } Ok(()) })),
        "Illaoi, Prophet of the Great Kraken" => s().a(on(play_me()).run(|g, i| { g.token_i(i, db().tok.tentacle, false)?; Ok(()) })).a(on(conq_hold()).run(|g, i| { g.token_i(i, db().tok.tentacle, false)?; Ok(()) }))
            .me(|g, m, c| c.might += g.my_units(g.ctrl(m)).filter(|&o| g.o(o).token).count() as i16),
        "Soulgorger" => s().a(on(play_me()).may().t(trash().mine().ty(Ty::Unit)).text("Play a unit from your trash, ignoring its Energy cost?").run(|g, i| { if let Some(o) = i.a() { g.play(i.p, o, Alt::FreeEnergy, None); } Ok(()) })),
        "Baron Nashor" => s().flag2(flag2::BARON).stat(|g, m, o, c| if o == m { c.fl |= chf::UNTARGET } else if g.friends(m, o) { c.might += 2 }),
        "Ezreal, Prodigy" => s().flag2(flag2::CHEAP_OPTIONAL).a(on(play_me()).run(|g, i| { g.discard(i.p, 1)?; g.draw(i.p, 2); Ok(()) })),
        "Kha'Zix, Mutating Horror" => s().a(on(att_def()).ok(|g, i| g.n_at(i.opp(), g.here(i)) == 1).run(|g, i| { if g.n_at(i.opp(), g.here(i)) == 1 { if let Some(o) = g.me(i) { g.give(o, 2) } g.xp(i.p, 2) } Ok(()) })),
        "Sett, Kingpin" => s().me(|g, m, c| if g.at_bf(m) { c.might += g.my_at(g.ctrl(m), g.loc(m)).filter(|&o| g.o(o).buffs > 0).count() as i16 }),
        "Irresistible Faefolk" => s().a(on(moved_bf()).may().t(eu().f(|g, i, o| g.loc(o) != g.loc(i.src))).text("Move an enemy unit here?").run(|g, i| { if let (Some(m), Some(o)) = (g.me(i), i.a()) { let l = g.loc(m); if matches!(l, Loc::Bf(_)) { g.go(o, l, i.p)?; } } Ok(()) })),
        "Pit Rookie" => s().a(on(play_me()).t(fu().other()).run(|g, i| { if let Some(o) = i.a() { g.buff(o); } Ok(()) })),
        "Trifarian Captain" => s().a(on(play_me()).run(|g, i| { g.dig(i.p, 4, i.src, true, |g, o| { let c = g.c(o); matches!(c.ty, Ty::Unit | Ty::Gear) && c.cost.e <= 3 && c.cost.n <= 1 })?; Ok(()) })),
        "First Mate" => s().a(on(play_me()).t(u().other()).run(|g, i| { if let Some(o) = i.a() { g.ready(o) } Ok(()) })),
        "Fiora, Victorious" => s().stat2(|_, m, o, c| if m == o && c.might >= 5 { for k in [Kw::Deflect, Kw::Ganking, Kw::Shield] { c.kw[k as usize] += 1 } }),
        "Kayle, Justified" => s().flag(flag::MULTI_EMP3).me(|g, m, c| { let n = g.o(m).emp; c.might += 2 * n as i16; if n >= 3 { c.kw[Kw::Deflect as usize] += 3; c.kw[Kw::Ganking as usize] += 1 } }),
        "Rengar, Trophy Hunter" => s().flag2(flag2::AMBUSH_ENEMY),
        "Vi, Peacekeeper" => s().a(on(attack()).t(eu().here()).run(|g, i| { if let Some(o) = i.a() { g.stun(i, o) } Ok(()) })),
        "Ruin Runner" => s().me(|_, _, c| c.fl |= chf::UNTARGET),
        "Kinkou Initiate" => s().a(on(play_me()).run(|g, i| { let n: i16 = g.my_units(i.p).filter(|&o| o != i.src).map(|o| g.might(o)).sum(); if n >= 5 { g.draw(i.p, 1) } Ok(()) })),
        "Nidalee, Cat Form" => s().a(on(win_combat()).run(draws(1))),
        "Stalwart Goatherd" => s().a(on(play_me()).may().t(gear().ecost(4)).text("Kill a gear?").run(kills())),
        "Mordekaiser, Dominating" => s().a(on(play_me()).may().x(X::Discard(1)).t(perm()).text("Discard 1 to kill a unit or gear?").run(kills())).a(on(attack()).may().x(X::Discard(1)).t(perm()).text("Discard 1 to kill a unit or gear?").run(kills())),
        "Rek'Sai, Breacher" => s().gives_accel(|g, _, o| g.c(o).ty == Ty::Unit && g.chain.iter().any(|i| i.src == o && i.from != Zone::Hand)),
        "Lingering Animus" => s().i_ready(|g, _, i| g.died_any & (1 << i.p) != 0),
        "Mischievous Marai" => s().a(on(play_me()).at_bf().t(eu().here()).run(hits(2))),
        "Bilgewater Tracker" => s().a(on(play_me()).t(u().upto(2)).run(hits(1))),
        "Faithful Manufactor" => s().a(on(play_me()).run(|g, i| { let l = g.here(i); g.token(i.p, db().tok.recruit, l, false)?; Ok(()) })),
        "Noxus Hopeful" => s().my_cost(|g, m, pc, c| if g.legion(pc.p, m) { c.less_e(2, 0) }),
        "Ferrous Forerunner" => s().a(on(die()).run(|g, i| { for _ in 0..2 { g.token(i.p, db().tok.mech, Loc::Base(i.p as u8), false)?; } Ok(()) })),
        "Undertitan" => s().a(on(play_me()).run(|g, i| { for o in g.my_units(i.p).collect::<Vec<_>>() { if o != i.src { g.give(o, 2) } } Ok(()) })),
        "Pyke, Dockside Butcher" => s().extra(opt("Pay 1 Fury to ready Pyke and give +2 Might?").cost(0, &[FURY])).a(on(play_me()).when(|g, o| g.how(o).map_or(false, |h| h.paid(0))).run(|g, i| { if let Some(o) = g.me(i) { g.ready(o); g.give(o, 2) } Ok(()) })),
        "Azir, Sovereign" => s().a(on(attack()).may().t(fu().token().any().f(|g, i, o| g.loc(o) != g.here(i))).text("Move your token units here?").run(|g, i| { let l = g.here(i); for o in i.us() { g.go(o, l, i.p)?; } Ok(()) })),
        "Ashe, Focused" => s().a(on(play_me()).run(|g, i| {
                let q = i.opp(); let h = g.pl[q].hand.clone(); g.show_cards(q, &h);
                if let Some(o) = g.pick1(i.p, "Choose a card to banish", i.src, &h)? { g.banish(o); g.delay(i, 1, Info::default(), vec![o], Dur::Perm, true) } Ok(()) }))
            .a(delayed(ev(E_HOLD, |_, c, e| match *e { Ev::Hold { p, .. } if p != c.p => Some(Info::default()), _ => None })).run(|g, i| { if let Some(o) = i.old1() { if g.o(o).zone == Zone::Banish { g.to_hand(o) } } Ok(()) })),
        "Akshan, Mischievous" => s().extra(opt("Pay 2 Body to take an enemy gear?").cost(0, &[BODY, BODY]))
            .a(on(play_me()).when(|g, o| g.how(o).map_or(false, |h| h.paid(0))).t(gear().enemy()).run(|g, i| {
                let Some(o) = i.a() else { return Ok(()) };
                g.detach(o); g.change_control(o, i.p); g.set_loc(o, Loc::Base(i.p as u8));
                if let Some(m) = g.me(i) { if g.is_equipment(o) { g.attach(o, m); } let inf = Info { o: m, ep: g.o(m).ep, ..Info::default() }; g.delay(i, 1, inf, vec![o], Dur::Perm, true) } Ok(()) }))
            .a(delayed(ev(E_LEAVE, |_, c, e| match *e { Ev::Leave(o) if o == c.info.o => Some(*c.info), _ => None })).run(|g, i| { if let Some(o) = i.old1() { if g.on_board(o) { g.detach(o); let w = g.o(o).owner as P; g.change_control(o, w); g.set_loc(o, Loc::Base(w as u8)) } } Ok(()) })),
        "Poppy, Paragon" => s().a(on(play_me()).run(|g, i| { if g.near(i.opp()) { if let Some(o) = g.me(i) { g.ready(o) } g.xp(i.p, 3) } Ok(()) })),
        "Rift Herald" => s().a(on(moved_bf()).run(|g, i| { g.dig(i.p, 3, i.src, true, |g, o| g.c(o).ty == Ty::Unit)?; Ok(()) }))
            .a(on(die()).run(|g, i| { let v: Vec<O> = g.pl[i.p].hand.iter().copied().filter(|&o| g.c(o).ty == Ty::Unit).collect(); if let Some(o) = g.pick_may(i.p, "Play a unit from your hand, ignoring its Energy cost?", i.src, &v)? { g.play(i.p, o, Alt::FreeEnergy, Some(Loc::Base(i.p as u8))); } Ok(()) })),
        "Elder Dragon" => s().flag(flag::LETHAL_ANY).a(on(play_me()).t(eu().any().f(|g, i, o| !i.t.iter().any(|t| g.loc(t.o) == g.loc(o))).stay()).run(hits(1))),
        "Nasus, Ascended" => s().a(on(conquer()).empd().run(|g, i| { g.gain(i.p, 1, "Nasus, Ascended"); Ok(()) })),
        "Steel Paws" => s().me(|g, m, c| if g.o(m).emp > 0 { c.might += 7 }),
        "Lonely Poro" => s().a(on(die()).ok(|_, i| i.info.x == 1).run(draws(1))),
        "Ravenbloom Student" => s().a(on(you_play_spell()).run(|g, i| { if let Some(o) = g.me(i) { g.give(o, 1) } Ok(()) })),
        "Scuttle Crab" => s().a(on(play_me()).run(draws(1))).a(on(die()).run(|g, i| { let q = i.opp(); let h = g.pl[q].hand.clone(); g.show_cards(q, &h); g.xp(i.p, 1); Ok(()) })),
        "Thousand-Tailed Watcher" => s().a(on(play_me()).run(|g, i| { for o in g.my_units(i.opp()).collect::<Vec<_>>() { g.weaken(i, o, 3, 1) } Ok(()) })),
        "The Empyrean" => s().show(|_, _, _| true).a(on(play_me()).run(|g, i| { if let Some(x) = g.how(i.src).map(|h| h.show).filter(|&x| x != NO) { let n = g.c(x).cost.n as usize; if n > 0 { g.predict(i.p, n)?; } g.draw(i.p, 2) } Ok(()) })),
        "Tomb-Raider Barbara" => s().a(on(play_me()).when(|g, o| g.n_runes(g.ctrl(o)) >= 7).t(gear().enemy()).run(|g, i| { if let Some(o) = i.a() { if g.o(o).emp > 0 { g.disempower(o) } else { g.kill_r(&[o], i.p as u8)?; } } Ok(()) })),

        // ---- gear ----
        "Edge of Night" => s().a(on(ev(E_PLAY, |g, c, e| match *e { Ev::Play { o, from: Zone::Facedown, .. } if o == c.me => Info::at(g, o), _ => None })).t(fu().say("Choose a unit to equip")).run(|g, i| { if let (Some(e), Some(o)) = (g.me(i), i.a()) { g.attach(e, o); } Ok(()) })),
        "Pillaged Armory" => s().a(on(play_me()).t(fu()).run(|g, i| { if let Some(o) = i.a() { g.buff(o); } Ok(()) })).a(on(conquer_here()).t(fu()).run(|g, i| { if let Some(o) = i.a() { g.buff(o); } Ok(()) })),
        "Concert Poster" => s().a(on(play_me()).may().cost(1, &[]).text("Pay 1 to play a Recruit?").run(|g, i| { g.token(i.p, db().tok.recruit, Loc::Base(i.p as u8), false)?; Ok(()) }))
            .a(on(conquer_here()).may().cost(1, &[]).text("Pay 1 to play a Recruit?").run(|g, i| { g.token(i.p, db().tok.recruit, Loc::Base(i.p as u8), false)?; Ok(()) })),
        "Eye of the Herald" => s().a(on(moved()).eff().run(|g, i| { if g.on_board(i.src) { let l = g.loc(i.src); g.token(i.p, db().tok.recruit, l, false)?; } Ok(()) })),
        "Soul Sword" => s().eme(|g, m, c| if g.pl[g.ctrl(m)].xp >= 3 { c.might += 1 }),
        "Brutalizer" => s().eme(|g, m, c| if g.attached(m).any(|e| g.c(e).name == "Brutalizer" && g.o(e).hid_turn == g.turn) { c.might += 2 }),
        "Hand Hammer" => s().eme(|g, m, c| if g.at_bf(m) && g.n_at(g.ctrl(m), g.loc(m)) == 2 { c.might += 2 }),
        "Portable Portal" => s().stat(|g, m, o, c| if g.friends(m, o) && g.loc(m) == g.loc(o) && g.at_bf(m) { c.kw[Kw::Ganking as usize] += 1 })
            .a(on(play_me()).may().cost(0, &[BODY]).t(u().here()).text("Pay 1 Body to ready a unit here?").run(|g, i| { if let Some(o) = i.a() { g.ready(o) } Ok(()) })),
        "Shepherd's Heirloom" => s().a(on(play_me()).run(|g, i| { g.xp(i.p, 1); Ok(()) })).a(act().x(X::Xp(1)).t(fu().say("Choose a unit to equip")).text("Equip: spend 1 XP").run(|g, i| { if let (Some(e), Some(o)) = (g.me(i), i.a()) { g.attach(e, o); } Ok(()) })),

        // ---- spells ----
        "Gust" => sp(vec![u().bf().mm(3)], |g, i| { if let Some(o) = i.a() { g.to_hand(o) } Ok(()) }),
        "Rebuke" => sp(vec![u().bf()], |g, i| { if let Some(o) = i.a() { g.to_hand(o) } Ok(()) }),
        "Lightning Rush" => sp(vec![], |g, i| {
            let v = g.top(i.p, 3); let k = g.pick_may(i.p, "Choose a card to draw", i.src, &v)?;
            if let Some(o) = k { g.draw_card(i.p, o) } for o in v { if Some(o) != k { g.to_trash(o) } } Ok(()) }),
        "Ride the Wind" => sp(vec![fu(), dest()], |g, i| { if let Some(o) = i.a() { if let Some(l) = g.dest(i) { g.go(o, l, i.p)?; } g.ready(o) } Ok(()) }),
        "Switcheroo" => sp(vec![u().bf().n(2).same()], |g, i| { let v = i.us(); if v.len() == 2 { g.swap_might(i, v[0], v[1]) } Ok(()) }),
        "Up from the Deep" => sp(vec![], |g, i| { for _ in 0..2 { g.token_i(i, db().tok.tentacle, false)?; } Ok(()) }),
        "The Harrowing" => sp(vec![trash().mine().ty(Ty::Unit)], |g, i| { if let Some(o) = i.a() { g.play(i.p, o, Alt::FreeEnergy, None); } Ok(()) }),
        "Abandon" => sp(vec![spell()], |g, i| { if let Some(o) = i.a() { if let Some(c) = g.chain_by(o).map(|x| x.src) { if g.counter(o) && g.o(c).zone == Zone::Trash { g.to_hand(c) } } } g.predict(i.p, 1) }),
        "An Offer You Can't Refuse" => sp(vec![gear()], |g, i| { if let Some(o) = i.a() { let p = g.ctrl(o); g.kill_r(&[o], i.p as u8)?; g.gold(p, 1)? } Ok(()) }),
        "Punch First" => sp(vec![u()], gives(5)),
        "Showstopper" => sp(vec![fu().base(), dest().f(|_, _, o| o < PLAYER0)], |g, i| { if let Some(o) = i.a() { g.buff(o); if let Some(l) = g.dest(i) { g.go(o, l, i.p)?; } } Ok(()) }),
        "Call to Glory" => sp(vec![u()], gives(3)).extra(opt("Spend a buff instead of paying?").x(X::SpendBuff).free()),
        "Rampage" => sp(vec![fu(), eu()], |g, i| {
            if let Some(a) = i.a() { if i.paid(0) { g.give(a, 2) } }
            if let (Some(a), Some(b)) = (i.a(), i.b()) { let (x, y) = (g.might(a), g.might(b)); g.strike(a, b, x, i); g.strike(b, a, y, i); } Ok(()) }).extra(opt("Pay 1 Body for +2 Might?").cost(0, &[BODY])),
        "Decree of Strength" => sp(vec![], |g, i| strip(g, i, |g, o| g.c(o).dom & MIND != 0)),
        "Sabotage" => sp(vec![], |g, i| strip(g, i, |g, o| g.c(o).ty != Ty::Unit)),
        "Repulse" => sp(vec![fu().bf().f(|g, i, o| g.chain.iter().any(|x| x.p != i.p && only_friend(g, i.p, x, o))), spell_or_ab().enemy().dep().f(|g, i, o| match (g.chain_by(o), i.t.first()) { (Some(x), Some(t)) => only_friend(g, i.p, x, t.o), _ => false })],
            |g, i| { if let Some(o) = i.b() { g.counter(o); } Ok(()) }),
        "Blood Rush" => sp(vec![u()], |g, i| { if let Some(o) = i.a() { g.give_kw(o, Kw::Assault, 2) } Ok(()) }),
        "Cleave" => sp(vec![u()], |g, i| { if let Some(o) = i.a() { g.give_kw(o, Kw::Assault, 3) } Ok(()) }),
        "Cull the Weak" => sp(vec![], |g, i| {
            let mut d = vec![]; for p in [g.active, 1 - g.active] { let v: Vec<O> = g.my_units(p).collect(); if let Some(o) = g.pick1(p, "Choose one of your units to kill", i.src, &v)? { d.push(o) } }
            g.kill_r(&d, i.p as u8)?; Ok(()) }),
        "Falling Star" => sp(vec![u(), u()], |g, i| { for o in [i.a(), i.b()].into_iter().flatten() { g.deal(i, o, 3); } Ok(()) }),
        "Hidden Blade" => sp(vec![u().bf()], |g, i| { if let Some(o) = i.a() { let p = g.ctrl(o); g.kill_r(&[o], i.p as u8)?; g.draw(p, 2) } Ok(()) }),
        "Salvage" => sp(vec![gear().upto(1)], |g, i| { if let Some(o) = i.a() { g.kill_r(&[o], i.p as u8)?; } g.draw(i.p, 1); Ok(()) }),
        "Imperial Decree" => sp(vec![], |g, i| { g.delay(i, 0, Info::default(), vec![], Dur::Turn, false); Ok(()) })
            .a(delayed(ev(E_DAMAGE, |g, _, e| if let Ev::Damage { o, .. } = *e { Info::at(g, o) } else { None })).run(|g, i| { if let Some(o) = g.alive(&i.info) { g.kill_r(&[o], i.p as u8)?; } Ok(()) })),
        "Against the Odds" => sp(vec![fu().bf()], |g, i| { if let Some(o) = i.a() { let n = g.n_at(i.opp(), g.loc(o)) as i16; g.give(o, 2 * n) } Ok(()) }),
        "Smite" => sp(vec![u().bf()], |g, i| { if let Some(o) = i.a() { g.deal(i, o, 3); g.add_mod(o, M::BanishDead, Dur::Turn) } Ok(()) }),
        "Defy" => sp(vec![spell().f(|g, _, o| g.chain_by(o).map_or(false, |x| { let c = card(x.card).cost; c.e <= 4 && c.n <= 1 }))], |g, i| { if let Some(o) = i.a() { g.counter(o); } Ok(()) }),
        "Hush" => sp(vec![spell().f(|g, _, o| g.chain_by(o).map_or(false, |x| card(x.card).cost.n >= 2))], |g, i| { if let Some(o) = i.a() { g.counter(o); } Ok(()) }),
        "Battle Preparations" => sp(vec![u()], |g, i| { if let Some(o) = i.a() { g.give(o, 2) } if i.show != NO { g.ready_runes(i.p, 2) } Ok(()) }).show(|g, _, o| g.is_gear(o)),
        "Deathgrip" => sp(vec![fu(), fu().distinct()], |g, i| {
            if let Some(a) = i.a() { let m = g.might(a); let d = g.kill_r(&[a], i.p as u8)?; if let (Some(b), false) = (i.b(), d.is_empty()) { g.give(b, m) } }
            g.draw(i.p, 1); Ok(()) }),
        "Discipline" => sp(vec![u()], |g, i| { if let Some(o) = i.a() { g.give(o, 2) } g.draw(i.p, 1); Ok(()) }),
        "Back Off" => sp(vec![u()], |g, i| { if let Some(o) = i.a() { g.stun(i, o) } if i.from == Zone::Hand { g.draw(i.p, 1) } Ok(()) }),
        "Guards!" => sp(vec![], |g, i| { let o = g.token_i(i, db().tok.soldier, false)?; if let Some(n) = Info::at(g, o) { g.do_this(i, 0, n) } Ok(()) })
            .a(ab().may().cost(0, &[ORDER]).text("Pay 1 Order to ready the Sand Soldier?").run(|g, i| { if let Some(o) = g.alive(&i.info) { g.ready(o) } Ok(()) })),
        "Arise!" => sp(vec![], |g, i| {
            let n = g.gears().filter(|&o| g.ctrl(o) == i.p && g.is_equipment(o)).count(); let mut v = vec![];
            for _ in 0..n { v.push(g.token_i(i, db().tok.soldier, false)?) }
            for o in g.pick(i.p, "Ready up to two of them", i.src, &v, 0, 2)? { g.ready(o) } Ok(()) }),
        "Charm" => sp(vec![eu(), dest()], |g, i| { if let (Some(o), Some(l)) = (i.a(), g.dest(i)) { g.go(o, l, i.p)?; } Ok(()) }),
        "Decree of Focus" => sp(vec![fu().f(|g, i, o| (g.in_combat(o) && g.units_at(g.loc(o)).any(|e| g.ctrl(e) != i.p && g.c(e).dom & FURY != 0)) || g.chain.iter().any(|x| x.p != i.p && x.kind == IK::Spell && card(x.card).dom & FURY != 0 && x.t.iter().any(|t| t.o == o)))], gives(4)),
        "Twilight Shroud" => sp(vec![fu()], |g, i| { if let Some(o) = i.a() { g.give(o, 1); g.add_mod(o, M::Untarget, Dur::Turn) } Ok(()) }),
        "Decree of Unity" => sp(vec![perm().enemy().f(|g, _, o| g.c(o).dom & CHAOS != 0)], kills()),
        "Sacrifice" => sp(vec![], |g, i| { g.draw(i.p, 2); g.channel(i.p, 1, true); Ok(()) }).extra(must("Kill a friendly Mighty unit").x(X::KillMighty)),
        "Riposte" => sp(vec![fu(), spell()], |g, i| { if let Some(o) = i.b() { let e = g.chain_by(o).map_or(0, |x| card(x.card).cost.e); g.counter(o); if let Some(a) = i.a() { g.give(a, e) } } Ok(()) }),
        "Bellows Breath" => sp(vec![u().upto(3).same()], hits(1)),
        "Life from Stone" => sp(vec![], |g, i| { g.draw(i.p, 1); g.channel(i.p, 1, true); Ok(()) }).extra(must("Exhaust a friendly unit").x(X::ExhUnit)),
        "Stupefy" => sp(vec![u()], |g, i| { if let Some(o) = i.a() { g.weaken(i, o, 1, 1) } g.draw(i.p, 1); Ok(()) }),
        "Temporal Breach" => sp(vec![u()], |g, i| { if let Some(o) = i.a() { let (w, l, tk) = (g.o(o).owner as P, g.loc(o), g.o(o).token); g.banish(o); if !tk { let l = if let Loc::Base(_) = l { Loc::Base(w as u8) } else { l }; g.play(w, o, Alt::Free, Some(l)); } } Ok(()) }),
        "Find Your Center" => sp(vec![], |g, i| { g.draw(i.p, 1); g.channel(i.p, 1, true); Ok(()) }).my_cost(|g, _, pc, c| if g.near(1 - pc.p) { c.less_e(2, 0) }),
        "Time Warp" => sp(vec![], |g, i| { g.extra_turns.push(i.p); Ok(()) }).flag(flag::BANISH_SELF),
        "Crumbling Sands" => sp(vec![spell()], |g, i| { if let Some(o) = i.a() { let q = g.chain_by(o).map_or(9, |x| x.p); if g.pl[i.opp()].played_spells >= if q == i.opp() { 2 } else { 1 } { g.counter(o); } } Ok(()) }),
        "Decree of Insight" => sp(vec![eu().f(|g, _, o| g.c(o).dom & BODY != 0)], |g, i| { if let Some(o) = i.a() { g.give_by(o, -5, i.p as u8, Dur::Turn) } Ok(()) }).flag(flag::IGNORE_DEFLECT),
        "Not So Fast" => sp(vec![spell_or_ab().enemy().f(|g, i, o| g.chain_by(o).map_or(false, |x| x.t.iter().any(|t| g.on_board(t.o) && g.ctrl(t.o) == i.p)))], |g, i| { if let Some(o) = i.a() { g.counter(o); } Ok(()) }),
    }
}
/// `x` chooses `o` and no other friendly unit.
fn only_friend(g: &G, p: P, x: &Item, o: O) -> bool { x.t.iter().any(|t| t.o == o) && !x.t.iter().any(|t| t.o != o && g.on_board(t.o) && g.is_unit(t.o) && g.ctrl(t.o) == p) }
/// "Reveal the top 2 cards. You may banish one, then play it. Recycle the rest."
pub fn reksai(g: &mut G, i: &Item, here: Option<Loc>) -> R {
    let v = g.reveal(i.p, 2)?;
    let k = g.pick_may(i.p, "Banish one, then play it?", i.src, &v)?;
    let rest: Vec<O> = v.into_iter().filter(|&o| Some(o) != k).collect(); if !rest.is_empty() { g.recycle(&rest) }
    if let Some(o) = k { g.banish(o); let u = g.c(o).ty == Ty::Unit; let it = g.play(i.p, o, Alt::Normal, None); if u { it.oloc = here } }
    Ok(())
}
