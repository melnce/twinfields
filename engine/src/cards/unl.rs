//! Unleashed.
use super::{sfd::enemy_bf, *};
use crate::{cards, play::*};

fn level(g: &G, o: O, n: i16) -> bool { g.pl[g.ctrl(o)].xp >= n }
fn lvl(n: i16, f: impl Fn(&mut Ch) + Send + Sync + 'static) -> Script { s().me(move |g, m, c| if level(g, m, n) { f(c) }) }
fn big(from: i16) -> impl Fn(&G, &Tc, O, &Ev) -> bool + Send + Sync + 'static { move |g, _, o, e| g.c(o).ty == Ty::Spell && matches!(e, Ev::Play { e, .. } if *e >= from) }
fn sprites(g: &mut G, i: &Item) -> R { g.token(i.p, db().tok.sprite, Loc::Base(i.p as u8), true)?; Ok(()) }
fn animal_card(g: &G, o: O) -> bool { TAGS4.iter().any(|t| g.c(o).tag(t)) }
/// "if you assigned n or more excess damage" for abilities that aren't on the unit itself.
fn over(g: &G, p: P) -> i16 { if g.show.map_or(false, |x| x.combat) { g.excess[p] } else { 0 } }
fn others_kw(k: Kw) -> impl Fn(&mut G, &Item) -> R + Send + Sync + 'static { move |g, i| { let l = g.here(i); for o in g.my_at(i.p, l).collect::<Vec<_>>() { if o != i.src { g.give_kw(o, k, 1) } } Ok(()) } }
/// A player must kill one of their units (optionally only from one place).
fn edict(g: &mut G, q: P, at: Option<Loc>, src: O) -> R<Option<O>> { let v: Vec<O> = g.my_units(q).filter(|&o| at.map_or(true, |l| g.loc(o) == l)).collect(); g.pick1(q, "Choose one of your units to kill", src, &v) }

pub fn add(m: &mut Map) {
    cards! { m;
        "Arena Kingpin" => s().i_ready(|_, _, _| true).a(act().exh().t(u()).text("Give a unit +3 Might").run(gives(3))),
        "Prepared Neophyte" => s().me(|g, m, c| if g.pl[g.ctrl(m)].big_spell { c.might += 4 }),
        "Revna the Lorekeeper" => s().a(on(you_play(big(4))).run(ready_me())),
        "Towering Pairofant" => s().i_ready(|g, _, _| g.pl.iter().any(|p| p.died > 0)),
        "Upstage Comedy" => sp(vec![u()], readies()),
        "Vault Breaker" => sp(vec![u()], |g, i| { for o in i.us() { g.give_kw(o, Kw::Assault, 2); g.give_kw(o, Kw::Ganking, 1) } Ok(()) }),
        "Fresh Beans" => s().a(on(you_play(|g, _, o, _| g.is_unit(o) && g.show.is_some())).may().exh().text("Exhaust Fresh Beans to draw 1?").run(draws(1))),
        "Lord Broadmane" => s().a(on(play_me()).run(others_kw(Kw::Assault))),
        "Lotus Trap" => sp(vec![u()], |g, i| { for o in i.us() { g.add_mod(o, M::Double, Dur::Turn) } Ok(()) }),
        "Monster Harpoon" => sp(vec![u().bf()], |g, i| { let n = if g.face_down(i.p) { 4 } else { 2 }; hits(n)(g, i) }),
        "Right of Conquest" => sp(vec![], |g, i| { g.draw(i.p, 1); for _ in 0..g.n_bf(i.p) { g.draw(i.p, 1) } Ok(()) }),
        "Scorchclaw" => lvl(3, |c| c.might += 1).i_ready(|g, _, i| g.pl[i.p].xp >= 3),
        "Square Up" => sp(vec![u()], gives_kw(Kw::Assault, 4)).repeat_x(X::Discard(1)),
        "Yeti Brawler" => s().a(on(conquer()).when(|g, o| excess(g, o) >= 3).run(golds(2))),
        "Blighted Battleaxe" => s().a(on(end_turn()).eff().when(|g, o| g.o(o).mem & CONQUERED == 0).run(|g, i| { if let Some(o) = g.me(i) { if g.o(i.via).host == o { g.detach(i.via) } g.deal(i, o, 4); } Ok(()) })),
        "Dancing Grenade" => sp(vec![u()], |g, i| { if let Some(o) = i.a() {
            let q = g.ctrl(o); let hit = g.deal(i, o, 2); let n = i.x + hit as i16;
            if g.o(i.src).ep == i.ep && g.can_pay(q, &Cost::pw(0, &[ANY]), EFFECT) && g.yes(q, "Play Dancing Grenade again for 1 power?", i.src)? { let it = g.play(q, i.src, Alt::For(Cost::pw(0, &[ANY])), None); it.x = n; it.kx = n } } Ok(()) }),
        "Grim Apothecary" => s().a(on(play_me()).may().t(fu().bf()).text("Return a friendly unit to hand?").run(bounces())),
        "Jhin, Murderous Artist" => s().a(on(moved()).run(|g, i| { g.add_pool(i.p, &Cost::pw(1, &[ANY]), 0); Ok(()) })),
        "Katarina, Reckless" => s().a(on(ev(E_HIDE, |_, c, e| match *e { Ev::Hide { p, .. } if p == c.p => Some(Info::default()), _ => None })).run(ready_me())).a(on(from_facedown()).t(eu()).run(hits(2))),
        "Undying Legion" => s().trash_play(3, &[FURY], |g, o| g.legion(g.o(o).owner as P, o)),
        "Xerath, Freed" => s().a(act().cost(0, &[FURY]).exh().at_bf().t(u()).text("Deal 3 to a unit").run(hits(3))),
        "Inviolus Vox" => s().a(on(conquer()).t(fu()).run(gives(8))),
        "Red Brambleback" => s().flag(flag::EXTRA_CONQUER).a(on(conquer()).t(fu()).run(buffs())),
        "Vi, Hotheaded" => s().a(act().cost(2, &[FURY]).text("Double Vi's Might this turn").run(|g, i| { if let Some(o) = g.me(i) { let n = g.might(o); g.give(o, n) } Ok(()) })),
        "Combat Experience" => sp(vec![u()], |g, i| { let n = if g.pl[i.p].xp >= 6 { 3 } else { 1 }; gives(n)(g, i) }),
        "Double Trouble" => sp(vec![], |g, i| { g.dig(i.p, 3, i.src, true, |g, o| g.c(o).ty == Ty::Unit)?; Ok(()) }),
        "Frisky Hunter" => s().a(on(play_me()).run(tokens_here(|t| t.bird, 1))),
        "Herald of Spring" => s().a(on(play_me()).run(xps(2))),
        "Monch" => s().my_cost(|g, _, pc, c| if g.my_units(1 - pc.p).any(|o| g.o(o).stunned) { c.less_e(2, 0) }).i_ready(|g, _, i| g.my_units(i.opp()).any(|o| g.o(o).stunned)),
        "Shadow Watcher" => s().i_ready(|g, _, i| g.pl[i.p].died_begin),
        "Skyward Strike" => sp(vec![eu(), dest(), eu().soft().f(|g, i, _| g.pl[i.p].xp >= 6).say("Choose an enemy unit to stun")], |g, i| { moves()(g, i)?; if let Some(o) = i.one(2) { g.stun(i, o) } Ok(()) }),
        "Wuju Apprentice" => s().a(on(play_me()).level(6).run(draws(1))),
        "Allay, Eager Admirer" => s().stat(|g, m, o, c| if o != m && g.at_bf(m) && g.friends(m, o) && g.loc(m) == g.loc(o) { c.kw[Kw::Deflect as usize] += 1 }),
        "Enthusiastic Promoter" => s().a(on(hold()).run(|g, i| { let l = g.here(i); for o in g.units_at(l).collect::<Vec<_>>() { g.buff(o); } Ok(()) })),
        "Flurry of Feathers" => sp_modes(1, vec![mode("Counter a spell", vec![spell()], counters()), mode("Play four 1 Might Birds with Deflect", vec![], |g, i| { for _ in 0..4 { g.token_i(i, db().tok.bird, false)?; } Ok(()) })]),
        "Forgotten Signpost" => s().a(action().t(fu().f(|g, i, o| g.my_units(i.p).any(|x| x != o && g.loc(x) != g.loc(o) && (!g.o(x).exhausted || i.given.contains(&x))))).x(X::ExhOther).exh().text("Exhaust a unit to move another one to it").run(|g, i| { if let (Some(o), Some(&x)) = (i.a(), i.given.first()) { let l = g.loc(x); if g.on_board(x) { g.go(o, l, i.p)?; } } Ok(()) })),
        "Friendship" => sp(vec![u()], |g, i| { let n = g.tags4(i.p); gives(n)(g, i) }),
        "Mosstomper" => lvl(3, |c| { c.might += 1; c.kw[Kw::Deflect as usize] += 1 }),
        "Trevor Snoozebottom" => s().a(on(hold()).run(|g, i| { let l = g.here(i); g.token(i.p, db().tok.sprite, l, true)?; Ok(()) })),
        "Honeyfruit" => s().flag2(flag2::ENTERS_EXHAUSTED).a(adds(Cost::pw(1, &[ANY])).level(6)).a(adds(Cost::pw(0, &[ANY]))),
        "Iascylla" => s().a(on(hold()).run(|g, i| { let n = Info { loc: i.info.loc, ..Info::default() }; g.delay(i, 1, n, vec![], Dur::Perm, true); Ok(()) }))
            .a(delayed(next_main()).may().t(eu().f(|g, i, o| g.loc(o) != i.info.loc)).text("Move an enemy unit to the battlefield Iascylla held?").run(|g, i| { if let Some(o) = i.a() { g.go(o, i.info.loc, i.p)?; } Ok(()) })),
        "Ivern, Nurturer" => s().a(on(play_me()).run(nurture)).a(on(hold()).run(nurture)).a(ab().t(fu()).run(buffs())),
        "Nami, Headstrong" => s().extra(opt("Pay 1 Calm to stun an enemy unit?").cost(0, &[CALM])).a(on(play_me()).when(paid0).t(eu()).run(stuns())).a(on(hold()).run(|g, i| { g.add_pm(i.p, Pm::NextUnitReady); g.add_pm(i.p, Pm::NextUnitBuff); Ok(()) })),
        "Tricksy Tentacles" => sp(vec![eu().any().total(8), dest()], moves()),
        "Vex, Mocking" => s().a(on(ev(E_STUN, |g, c, e| match *e { Ev::Stun(o, p) if p == c.p && g.ctrl(o) != c.p && g.at_bf(o) && g.loc(o) != g.loc(c.me) => Info::at(g, o), _ => None })).may().text("Move Vex to that battlefield?").run(|g, i| { if let Some(o) = g.me(i) { g.go(o, i.info.loc, i.p)?; } Ok(()) })),
        "Yuumi, Magical Cat" => s().a(on(att_def()).t(fu().here().other()).run(|g, i| { if let Some(o) = i.a() { g.give(o, 3); g.give_kw(o, Kw::Tank, 1) } Ok(()) })),
        "Alpha Wildclaw" => s().stat2(|g, m, o, c| if o != m && g.friends(m, o) && g.loc(o) == g.loc(m) && g.is_unit(o) && c.might < g.might_raw(m) { c.fl |= chf::UNTARGET }),
        "Lillia, Protector of Dreams" => s().a(on(you_play(|g, _, o, e| g.is_unit(o) && matches!(e, Ev::Play { tok: true, .. }))).run(grow_me(1))).stat(|g, m, o, c| if g.friends(m, o) && g.o(o).token && g.is_unit(o) { c.kw[Kw::Tank as usize] += 1 }),
        "Master Yi, Unstoppable" => s().my_cost(|g, _, pc, c| { let k = match g.pl[pc.p].xp { 11.. => 3, 6.. => 2, 3.. => 1, _ => 0 }; c.less_e(2 * k, 0); for _ in 0..k { c.less_pip(CALM); } }).me(|g, m, c| if level(g, m, 16) { c.fl |= chf::UNTARGET }),
        "Vilemaw" => s().stat2(|g, m, o, c| if !g.friends(m, o) && g.at_bf(m) && g.loc(o) == g.loc(m) && c.might < g.might_raw(m) { c.fl |= chf::NO_COMBAT_DMG }).a(on(hold()).run(draws(1))),
        "Downstage Dramatics" => sp(vec![], draws(1)),
        "Dramatic Visionary" => s().a(on(die()).run(|g, i| g.predict(i.p, 2))),
        "Eclipse" => sp(vec![u()], |g, i| { weakens(4, -99)(g, i)?; g.predict(i.p, 1) }),
        "Fate Weaver" => s().a(on(play_me()).run(|g, i| { g.dig(i.p, 4, i.src, true, |g, o| g.c(o).ty == Ty::Spell && g.c(o).cost.e >= 4)?; Ok(()) })),
        "Icevale Archer" => s().a(on(attack()).may().cost(1, &[]).t(u().here()).text("Pay 1 to give a unit here -1 Might?").run(weakens(1, -99))),
        "Moonlight Affliction" => sp(vec![u()], weakens(10, -99)),
        "Ruined Rex" => s().a(on(die()).t(eu()).run(hits(4))),
        "Spectral Centaur" => s().a(on(friend_dies()).run(grow_me(2))),
        "Sprite Burst" => sp(vec![], |g, i| { for _ in 0..2 { g.token_i(i, db().tok.sprite, true)?; } Ok(()) }),
        "Turn to Dust" => sp(vec![gear()], |g, i| { for o in i.us() { g.add_mod(o, M::Kw(Kw::Temporary, 1), Dur::Perm) } Ok(()) }),
        "Chakram Dancer" => s().a(on(play_me()).run(others_kw(Kw::Shield))),
        "Crescent Strike" => sp(vec![eu().bf()], |g, i| { if let Some(o) = i.a() { let l = g.loc(o); let v: Vec<O> = g.my_at(i.opp(), l).collect(); g.deal(i, o, 4); for x in v { if x != o { g.deal(i, x, 1); } } } Ok(()) }),
        "Deadly Flourish" => sp(vec![eu()], |g, i| { if let Some(o) = i.a() { g.deal(i, o, 3); if let Some(n) = Info::at(g, o) { g.delay(i, 0, n, vec![], Dur::Turn, true) } } Ok(()) }).a(delayed(that_dies()).run(golds(1))),
        "Frigid Jewel" => s().a(on(ev(E_DREW, |_, c, e| match *e { Ev::Drew { p, n, k } if p == c.p && n >= 2 && n - k < 2 => Some(Info::default()), _ => None })).t(fu()).run(gives(2))),
        "Gustwalker" => lvl(3, |c| { c.might += 1; c.kw[Kw::Ganking as usize] += 1 }),
        "Petal Pixie" => s().me(|g, m, c| if g.at_bf(m) { c.might += g.my_at(g.ctrl(m), g.loc(m)).filter(|&o| g.kw(o, Kw::Temporary) > 0).count() as i16 }),
        "Soul Shepherd" => s().stat(|g, m, o, c| if g.friends(m, o) && g.o(o).token && g.is_unit(o) { c.might += 1 }),
        "Sprite Fountain" => s().a(on(play_me()).run(sprites)).a(on(die()).run(sprites)),
        "Diana, Lunari" => s().a(on(ev(E_SHOW, |g, c, e| match *e { Ev::ShowStart(b) if g.loc(c.me) == Loc::Bf(b) => Some(Info::default()), _ => None })).may().cost(1, &[]).text("Pay 1 to predict, then draw your top card if it's a spell?").run(|g, i| { g.predict(i.p, 1)?; if let Some(&o) = g.reveal(i.p, 1)?.first() { if g.c(o).ty == Ty::Spell { g.draw_card(i.p, o) } } Ok(()) })),
        "Hwei, Brooding Painter" => s().a(on(moved()).run(|g, i| { g.draw(i.p, 1); if let Some(&o) = g.discard(i.p, 1)?.first() { let c = g.c(o); if c.is(Ty::Spell) { g.draw(i.p, 1) } if c.is(Ty::Gear) { g.ready_runes(i.p, 2) } if c.is(Ty::Unit) { grow_me(3)(g, i)? } } Ok(()) })),
        "Keeper of Masks" => s().a(on(play_me()).run(|g, i| { let l = g.here(i); let mut v = vec![]; for _ in 0..2 { v.push(g.token(i.p, db().tok.reflection, l, false)?) } for o in v { g.become_copy(o, i.src) } Ok(()) })),
        "Lillia, Fae Fawn" => s().a(on(moved()).run(|g, i| { let l = i.info.loc; if g.place_ok(i.p, l) { g.token(i.p, db().tok.sprite, l, false)?; } Ok(()) })),
        "Smoke and Mirrors" => sp(vec![fu().f(|g, i, o| g.my_units(i.p).any(|x| g.loc(x) != g.loc(o))), fu().distinct().free().f(|g, i, o| i.t.first().map_or(true, |t| g.loc(t.o) != g.loc(o)))], |g, i| {
            if let (Some(a), Some(b)) = (i.a(), i.b()) { if g.kw(a, Kw::Temporary) > 0 || g.kw(b, Kw::Temporary) > 0 { let (x, y) = (g.loc(a), g.loc(b)); g.go(a, y, i.p)?; g.go(b, x, i.p)?; } } g.draw(i.p, 1); Ok(()) }),
        "Sprite Queen" => s().a(on(play_me()).run(sprites)).a(on(begin()).run(sprites)),
        "Sumpworks Map" => s().a(on(ev(E_SCORED, |_, c, e| match *e { Ev::Scored(p) if p != c.p => Some(Info::default()), _ => None })).run(draws(1))),
        "Zilean, Time Mage" => s(),
        "Blue Sentinel" => s().flag(flag::EXTRA_HOLD).a(on(hold()).run(|g, i| { g.delay(i, 1, Info::default(), vec![], Dur::Perm, true); Ok(()) })).a(delayed(next_main()).run(|g, i| { g.add_pool(i.p, &Cost::pw(0, &[ANY]), 0); Ok(()) })),
        "Gutter Palace" => s().a(on(begin()).when(|g, o| { let p = g.ctrl(o); g.pl[p].hand.len() == 4 && g.my_units(p).filter(|&x| g.at_bf(x)).count() == 4 }).run(|g, i| { g.win(i.p, "Gutter Palace"); Ok(()) }))
            .a(act().x(X::Discard(1)).exh().text("Discard 1: play a 1 Might Bird with Deflect").run(|g, i| { g.token_i(i, db().tok.bird, false)?; Ok(()) })),
        "Jhin, Meticulous Killer" => s().extra(opt("Pay only 1 Mind?").cost(0, &[MIND]).free().when(|g, o| g.pl[g.o(o).ctrl as P].big_spell)),
        "LeBlanc, Everywhere at Once" => s().flag(flag::NO_TEMP_HERE),
        "Concentrate" => sp(vec![], draws(2)).my_cost(|g, _, pc, c| match g.pl[pc.p].xp { 11.. => c.less_e(4, 0), 6.. => c.less_e(2, 0), _ => {} }),
        "Demacian Diplomat" => s().a(on(play_me()).run(xps(1))),
        "Dragonsoul Sage" => s().a(adds(Cost::e(1))),
        "Gemhand Hunter" => lvl(6, |c| c.might += 1),
        "Grim Resolve" => sp(vec![fu()], |g, i| { if let Some(o) = i.a() { g.give(o, 3); g.give_ab(o, i.src, 0, Dur::Turn) } Ok(()) }).a(on(win_combat()).run(xps(2))),
        "Targonian Visionary" => lvl(11, |c| c.might += 4),
        "Call to Battle" => sp(vec![fu(), bf().f(|g, i, o| g.holds(o, i.p) && i.t.first().map_or(true, |t| g.can_move(t.o, g.loc(o), i.p)))], |g, i| { if let (Some(o), Some(b)) = (i.a(), i.b()) {
            let (l, q) = (g.loc(b), i.opp()); g.go(o, l, i.p)?; let v: Vec<O> = g.my_units(q).filter(|&x| g.can_move(x, l, q)).collect(); if let Some(x) = g.pick1(q, "Choose one of your units to move there", i.src, &v)? { g.go(x, l, q)?; } } Ok(()) }),
        "Crowd Favorite" => s().a(act().x(X::Xp(2)).when(|g, o| g.o(o).buffs == 0).text("Spend 2 XP: buff this").run(buff_me())),
        "Enthralling Protector" => s().a(act().x(X::Xp(2)).when(|g, o| g.o(o).buffs == 0).text("Spend 2 XP: buff this").run(buff_me())),
        "Disposal Order" => sp_modes(1, vec![mode("Recycle up to 3 cards from your opponent's trash", vec![trash().f(|g, i, o| g.o(o).owner as P != i.p).upto(3)], |g, i| { g.recycle(&i.us()); Ok(()) }), mode("Draw 1", vec![], draws(1))]),
        "Gentle Gemdragon" => s().a(on(you_play(|g, c, o, _| o == c.me || (g.is_unit(o) && g.tag(o, "Dragon")))).run(|g, i| { g.ready_runes(i.p, 2); Ok(()) })),
        "Imposing Challenger" => s().a(on(moved()).at_bf().may().t(eu().here().f(|g, i, o| g.might(o) < g.might(i.src))).t(dest().f(|_, _, l| l < PLAYER0)).text("Move a weaker enemy unit here to a different battlefield?").run(moves())),
        "Stare Down" => sp(vec![fu(), bf()], |g, i| { if let (Some(a), Some(b)) = (i.a(), i.b()) { let (n, l) = (g.might(a), g.loc(b)); let v: Vec<O> = g.my_at(i.opp(), l).filter(|&o| g.might(o) < n).collect(); for o in v { g.to_base(o, i.p); } } g.xp(i.p, 1); Ok(()) }),
        "Wily Newtfish" => s().me(|g, m, c| if g.pl[g.ctrl(m)].gained_xp { c.might += 1; c.kw[Kw::Ganking as usize] += 1 }),
        "Blood Rose" => s().a(on(you_play_unit()).may().cost(1, &[]).text("Pay 1 to gain 1 XP?").run(xps(1))).a(act().x(X::Xp(3)).exh().t(u()).text("Spend 3 XP: ready a unit").run(readies())),
        "Clash of Giants" => sp(vec![u().n(2)], |g, i| { if let [a, b] = i.us()[..] { g.fight(i, a, b) } Ok(()) }),
        "Determined Sentry" => s().me(|_, _, c| c.fl |= chf::NO_BASE),
        "Master Yi, Tempered" => lvl(6, |c| { c.kw[Kw::Deflect as usize] += 1; c.kw[Kw::Ganking as usize] += 1 }),
        "Nilah, Joyful Ascetic" => s().a(on(moved()).run(xps(1))),
        "Arachnoid Horror" => s().place(lone_enemy).give_place(|g, m, o, b| g.o(o).ctrl as P == g.ctrl(m) && lone_enemy(g, o, b)),
        "Kha'Zix, Evolving Hunter" => s().a(on(attack()).may().x(X::Xp(3)).t(eu().here()).text("Spend 3 XP to deal damage equal to Kha'Zix's Might?").run(hit_might)),
        "Bewitching Spirit" => s().a(on(play_me()).t(player()).run(|g, i| { if let Some(q) = i.a() { g.discard((q - PLAYER0) as P, 1)?; } Ok(()) })),
        "Crescent Guardian" => s().extra(opt("Pay 1 Chaos to enter ready?").cost(0, &[CHAOS]).when(|g, o| g.pl[g.o(o).ctrl as P].played_spells > 0)).i_ready(|_, _, i| i.paid(0)),
        "Evershade Stalker" => s().a(on(play_me()).run(loot(1, 1))),
        "Isolate" => sp(vec![eu().bf()], |g, i| { if let Some(o) = i.a() { let l = g.loc(o); g.to_base(o, i.p); if g.n_at(i.opp(), l) == 1 { g.draw(i.p, 1) } } Ok(()) }),
        "Lunar Boon" => sp(vec![], loot(1, 2)),
        "Megatusk" => s().a(act().x(X::Xp(3)).text("Spend 3 XP: your units here gain Ganking").run(|g, i| { let l = g.here(i); for o in g.my_at(i.p, l).collect::<Vec<_>>() { g.give_kw(o, Kw::Ganking, 1) } Ok(()) })),
        "Mister Root" => s().a(on(moved_bf()).run(xps(2))),
        "Star-Crossed" => sp(vec![fu(), eu()], |g, i| { for o in [i.a(), i.b()].into_iter().flatten() { g.to_hand(o) } Ok(()) }),
        "Vicious Snapjaws" => s().a(on(friend_dies()).run(xps(1))),
        "Walking Roost" => s().a(on(play_me()).run(|g, i| { g.token_any(i.opp(), db().tok.bird, false)?; Ok(()) })),
        "Angler Beast" => s().a(on(play_me()).run(|g, _| { let v: Vec<O> = g.units().filter(|&o| g.might(o) <= 2).collect(); for o in v { g.to_hand(o) } Ok(()) })),
        "Blast Cone" => s().a(on(play_me()).may().t(eu()).t(dest()).text("Move an enemy unit?").run(moves())).a(on(ev(E_MOVE, |g, c, e| match *e { Ev::Move { o, by, .. } if by as P == c.p && g.ctrl(o) != c.p => Info::at(g, o), _ => None })).may().exh().text("Exhaust Blast Cone to stun the moved unit?").run(|g, i| { if let Some(o) = g.alive(&i.info) { g.stun(i, o) } Ok(()) })),
        "Existential Dread" => sp(vec![eu().attacking()], |g, i| { if let Some(o) = i.a() { if g.o(o).stunned { g.to_hand(o) } else { g.stun(i, o) } } Ok(()) }),
        "Insightful Investigator" => s().a(on(play_me()).run(|g, i| { let q = i.opp(); let h = g.pl[q].hand.clone(); g.show_cards(q, &h);
            if g.pl[i.p].xp >= 2 && !h.is_empty() { if let Some(o) = g.pick_may(i.p, "Spend 2 XP to choose a card they discard?", i.src, &h)? { g.xp(i.p, -2); g.discard_card(q, o); g.emit(Ev::DiscardGroup(q)); g.draw(q, 1) } } Ok(()) })),
        "Scryer's Bloom" => s().flag2(flag2::ENTERS_EXHAUSTED).a(act().cost(1, &[]).exh().x(X::KillMe).text("Kill this: predict 2, draw 1, gain 1 XP").run(|g, i| { g.predict(i.p, 2)?; g.draw(i.p, 1); g.xp(i.p, 1); Ok(()) })),
        "Sinister Poro" => s().a(on(attack()).may().cost(1, &[]).t(eu().here()).text("Pay 1 to move an enemy unit here to its base?").run(to_bases())),
        "The List" => s().as_play(|g, i| {
            // tags on the enemy board first: those are the useful names
            let all: &'static [String] = &db().tags; let on: Vec<usize> = (0..all.len()).filter(|&k| g.my_units(i.opp()).any(|o| g.tag(o, &all[k]))).collect();
            let v: Vec<usize> = on.iter().copied().chain((0..all.len()).filter(|k| !on.contains(k))).collect(); let t: Vec<&'static str> = v.iter().map(|&k| all[k].as_str()).collect();
            let k = g.choose_text(i.p, "Name a tag", i.src, &t)?; g.om(i.src).named = v[k] as u16; Ok(()) })
            .a(act().exh().t(u().f(|g, i, o| g.tag(o, &db().tags[g.o(i.src).named as usize]))).text("Give a unit with the named tag -2 Might").run(weakens(2, -99))),
        "Bone Skewer" => sp(vec![bf()], |g, i| { let q = i.opp(); let h = g.pl[q].hand.clone(); g.show_cards(q, &h); let Some(b) = i.a() else { return Ok(()) }; let l = g.loc(b);
            let v: Vec<O> = h.into_iter().filter(|&o| g.c(o).ty == Ty::Unit).collect(); if let Some(o) = g.pick_may(i.p, "Choose a unit they must play there", i.src, &v)? { g.play(q, o, Alt::Free, Some(l)); g.delay(i, 0, Info { o, ..Info::default() }, vec![], Dur::Turn, true) } Ok(()) })
            .a(delayed(ev(E_PLAY, |g, c, e| match *e { Ev::Play { o, .. } if o == c.info.o => Info::at(g, o), _ => None })).run(|g, i| { if let Some(o) = g.alive(&i.info) { g.stun(i, o) } Ok(()) })),
        "Conscription" => sp(vec![eu().bf().f(|g, i, o| i.paid(0) || g.might(o) <= 3)], |g, i| { if let Some(o) = i.a() { g.change_control(o, i.p); g.exhaust(o); g.recall(o) } Ok(()) }).extra(opt("Spend 5 XP to choose any enemy unit?").x(X::Xp(5))),
        "Evelynn, Entrancing" => s().a(on(play_me()).when(|g, o| g.active == g.ctrl(o) && g.how(o).map_or(false, |i| i.from == Zone::Facedown)).may().t(eu().free().f(|g, i, o| g.loc(o) != g.here(i))).text("Move an enemy unit to Evelynn's battlefield?").run(|g, i| { let l = g.here(i); if let Some(o) = i.a() { g.go(o, l, i.p)?; } Ok(()) })),
        "Heedless Resurrection" => sp(vec![], |g, i| { let Some(&k) = i.given.first() else { return Ok(()) }; let c = g.c(k).cost;
            let v: Vec<O> = g.pl[i.p].trash.iter().copied().filter(|&o| g.c(o).ty == Ty::Unit && g.c(o).cost.e <= c.e && g.c(o).cost.n <= c.n).collect(); if let Some(o) = g.pick1(i.p, "Choose a unit to play", i.src, &v)? { g.play(i.p, o, Alt::Free, None); } Ok(()) }).extra(must("Kill a friendly unit").x(X::KillUnit)),
        "Maduli the Gatekeeper" => s().me(|_, _, c| c.fl |= chf::NO_READY).a(act().cost(0, &[CHAOS]).t(bf().f(|g, i, b| { let Loc::Bf(k) = g.loc(b) else { return false }; let q = i.opp(); enemy_bf(g, i.src, k) && g.might(i.src) > g.my_at(q, g.loc(b)).map(|o| g.might(o)).sum::<i16>() })).text("Move to a weaker enemy battlefield").run(|g, i| { if let (Some(m), Some(b)) = (g.me(i), i.a()) { let l = g.loc(b); g.go(m, l, i.p)?; } Ok(()) })),
        "Pyke, Returned" => s().a(on(ev(E_DIE, |g, c, e| match *e { Ev::Die { o, .. } if g.is_unit(o) && g.ctrl(o) != c.p => Some(Info::default()), _ => None })).at_bf().once().run(golds(1))),
        "Syndra, Transcendent" => s().gives_rep(|g, m, i| if g.ctrl(m) == i.p && g.show.map_or(false, |x| g.loc(m) == Loc::Bf(x.bf)) { Some(Cost::pw(2, &[CHAOS])) } else { None }),
        "Cursed Sarcophagus" => s().a(on(play_me()).run(|g, i| { for o in g.pl[i.p].trash.clone() { if g.c(o).ty == Ty::Unit { g.banish(o); g.keep(i.src, i.ep, o) } } Ok(()) }))
            .a(act().exh().when(|g, o| !g.kept_by(o, g.o(o).ep).is_empty()).text("Play a unit banished with this").run(|g, i| { let v: Vec<O> = g.kept_by(i.src, i.ep).into_iter().filter(|&o| g.affords(i.p, o, Alt::Normal)).collect(); if let Some(o) = g.pick1(i.p, "Choose a unit to play", i.src, &v)? { g.play(i.p, o, Alt::Normal, None); } Ok(()) })),
        "Diana, No Longer Human" => s().a(on(you_play_spell()).run(grow_me(2))),
        "Bandle Soldier" => s().i_ready(|g, _, i| g.pl[i.p].xp >= 3),
        "Black Rose Dignitary" => s().a(on(die()).run(channels(1))),
        "Crimson Pigeons" => s().me(|g, m, c| if g.o(m).role == 1 && !g.alone(m) { c.might += 2 }),
        "Heroic Charge" => sp(vec![fu().f(|g, i, o| g.n_at(i.opp(), g.loc(o)) > 0), eu().dep().f(|g, i, o| i.t.first().map_or(false, |t| g.loc(t.o) == g.loc(o)))], |g, i| { if let Some(a) = i.a() { g.give(a, 1) } if let Some(b) = i.b() { g.stun(i, b) } Ok(()) }),
        "Loyal Poro" => s().a(on(die()).run(|g, i| { if i.info.x == 0 { g.draw(i.p, 1) } Ok(()) })),
        "Scrutinizing Sergeant" => s().a(on(play_me()).run(|g, i| { let n = g.my_units(i.p).count() as i16; g.xp(i.p, n); Ok(()) })),
        "Soul Harvest" => sp(vec![u().bf().mm(3)], kills()),
        "Ultrasoft Poro" => s().a(act().exh().at_bf().text("Play two 1 Might Birds with Deflect").run(|g, i| { for _ in 0..2 { g.token_i(i, db().tok.bird, false)?; } Ok(()) })),
        "Divining Shells" => s().a(action().exh().x(X::KillMe).t(u()).text("Kill this: give a unit +2 Might").run(gives(2))),
        "Mageseeker Investigator" => s().tax(|n| Cost::pw(0, &vec![ANY; (n - 1).clamp(0, 9) as usize])),
        "Safety Inspector" => s().extra(opt("Spend 3 XP so you don't kill a unit?").x(X::Xp(3))).a(on(play_me()).run(|g, i| {
            let mine = !paid0(g, i.src); let mut d = vec![]; for p in [g.active, 1 - g.active] { if p == i.p && !mine { continue } d.extend(edict(g, p, None, i.src)?) } g.kill_r(&d, i.p as u8)?; Ok(()) })),
        "Shadow's Call" => sp(vec![fu().f(|g, _, o| g.kw(o, Kw::Temporary) == 0)], |g, i| { for o in i.us() { g.add_mod(o, M::Kw(Kw::Temporary, 1), Dur::Perm) } g.draw(i.p, 2); Ok(()) }),
        "Stalking Wolf" => s().extra(must("Kill a Bird, Cat, Dog or Poro").x(X::KillAnimal)),
        "Starhound" => s().a(on(play_me()).t(trash().mine().f(|g, _, o| animal_card(g, o))).run(regrow())),
        "Undying Loyalty" => sp(vec![trash().mine().ty(Ty::Unit).cheap(2)], play_it()).my_cost(|g, _, pc, c| if pc.item.t.iter().any(|t| g.real(t.o) && animal_card(g, t.o)) { c.less_e(2, 0) }),
        "Atakhan" => s().extra(opt("Kill a friendly unit to pay less?").x(X::KillShown)).my_cost(|g, _, pc, c| if pc.item.paid(0) && pc.item.show != NO { let k = g.c(pc.item.show).cost; c.less_e(k.e, 0); for _ in 0..k.n { c.less_pip(ORDER); } })
            .a(on(attack()).run(|g, i| { let l = g.here(i); if let Some(o) = edict(g, i.opp(), Some(l), i.src)? { g.kill_r(&[o], i.p as u8)?; } Ok(()) })),
        "Galio, Indefatigable" => s().me(|_, _, c| c.fl |= chf::NO_COMBAT_DMG),
        "LeBlanc, Fragmented" => s().a(on(die()).run(|g, i| { let n = if g.active == i.p && matches!(g.phase, Ph::Begin | Ph::Score) { 2 } else { 1 }; g.draw(i.p, n); Ok(()) })),
        "Shard of Undoing" => s().a(on(friend_dies()).when(|g, o| g.active == g.ctrl(o) && matches!(g.phase, Ph::Begin | Ph::Score)).once().run(|g, i| { if let Some(o) = edict(g, i.opp(), None, i.src)? { g.kill_r(&[o], i.p as u8)?; } Ok(()) })),
        "Tactical Retreat" => sp(vec![fu()], |g, i| { for o in i.us() { g.add_mod(o, M::Save, Dur::Turn) } Ok(()) }),
        "Ivern, Friend to All" => s().as_play(|g, i| { let k = g.choose_text(i.p, "Choose the tag Ivern gains", i.src, &TAGS4)?; g.om(i.src).tagx = k as u8 + 1; Ok(()) }).a(on(conq_hold()).run(|g, i| { if g.tags4(i.p) == 4 { g.gain(i.p, 1, "Ivern, Friend to All") } Ok(()) })),
        "Poppy, Defender of the Meek" => s().extra(opt("Spend 3 XP to pay 3 less?").x(X::Xp(3)).less(3, &[])),
        "The Ruination" => sp(vec![], |g, i| { let v: Vec<O> = g.units().collect(); g.kill_r(&v, i.p as u8)?; Ok(()) }),
        "Jhin, Virtuoso" => s().a(on(you_play(big(4))).ok(|g, i| g.o(i.info.o).zone == Zone::Trash && g.o(i.info.o).ep == i.info.ep).may().text("Banish that spell with Jhin?").run(|g, i| {
            if g.o(i.info.o).zone == Zone::Trash { g.banish(i.info.o); g.keep(i.src, 0, i.info.o) } let v = g.kept_by(i.src, 0);
            if v.len() >= 4 { for o in v { g.to_zone(o, Zone::Trash, true) } g.channel(i.p, 4, false); g.draw(i.p, 1) } Ok(()) })),
        "Curtain Call" => sp_modes(1, vec![mode("Draw 1", vec![], draws(1)), mode("Deal 2 to a unit at a battlefield", vec![u().bf()], hits(2)), mode("Deal 3 to a unit at a base", vec![u().base()], hits(3)), mode("Give a unit at a battlefield -4 Might", vec![u().bf()], weakens(4, -99))])
            .flag2(flag2::UNIQUE_MODES).reps(1, &[]).reps(0, &[ANY]).reps(1, &[ANY]),
        "Rengar, Pridestalker" => s().a(on(you_play_unit()).t(u()).run(gives(1))),
        "Thrill of the Hunt" => sp(vec![fu()], |g, i| { if let Some(o) = i.a() { let (w, t) = (g.o(o).owner as P, g.o(o).token); if t { g.banish(o); return Ok(()) } let v: Vec<Loc> = g.all_bfs().into_iter().filter(|&l| g.place_ok(w, l)).collect(); let l = if v.is_empty() { None } else { Some(g.pick_loc(w, "Choose the battlefield it is played to", o, v)?) }; blink(g, o, l) } Ok(()) }),
        "Pyke, Bloodharbor Ripper" => s().a(act().cost(1, &[]).exh().t(fu().bf()).text("Return a friendly unit at a battlefield to hand: play a Gold").run(|g, i| { bounces()(g, i)?; g.gold(i.p, 1) })),
        "Death from Below" => sp(vec![u().bf()], |g, i| { if let Some(o) = i.a() { let n = g.might(o); g.kill_r(&[o], i.p as u8)?; if n <= 3 { g.do_this(i, 0, Info::default()) } } Ok(()) }).a(ab().may().text("Play Death from Below again for 1 power?").ok(|g, i| g.o(i.src).zone == Zone::Trash && g.affords(i.p, i.src, Alt::For(Cost::pw(0, &[ANY])))).run(from_trash(Alt::For(Cost::pw(0, &[ANY]))))),
        "Vi, Piltover Enforcer" => s().a(on(you_conquer()).when(|g, o| over(g, g.ctrl(o)) >= 3).may().exh().t(u()).text("Exhaust Vi to ready a unit?").run(readies())),
        "Hextech Gauntlets" => s().a(equips().cost(3, &[ANY]).costf(|g, i, c| if let Some(t) = i.t.first() { c.less_e(g.might(t.o), 0) })).a(on(conquer()).eff().when(|g, o| excess(g, o) >= 3).run(draws(1))),
        "Lillia, Bashful Bloom" => s().a(act().cost(4, &[]).exh().costf(|g, i, c| { let n = g.my_units(i.p).filter(|&o| g.kw(o, Kw::Temporary) > 0).count() as i16; c.less_e(n, 0) }).text("Play a ready 3 Might Sprite").run(|g, i| { g.token_i(i, db().tok.sprite, true)?; Ok(()) })),
        "Lilting Lullaby" => sp(vec![spell()], |g, i| { if let Some(o) = i.a() { if let Some(q) = g.chain_by(o).map(|x| x.p) { g.counter(o); g.add_pm(q, Pm::NoSpells) } } Ok(()) }),
        "Master Yi, Wuju Master" => s().stat(|g, m, o, c| if g.friends(m, o) && g.is_unit(o) && level(g, m, 6) { c.might += 1 }).ready(|g, m, _, i| i.p == g.ctrl(m) && level(g, m, 11)),
        "Alpha Strike" => sp(vec![fu(), eu().bf().any().say("Choose the units that share the damage")], |g, i| { if let Some(a) = i.a() { let n = g.might(a); let v: Vec<O> = i.all(1).into_iter().take(n.max(0) as usize).collect();
            for (o, x) in g.shares(i.p, n, &v)? { if g.strike(a, o, x, i) && g.lethal(o) { g.do_this(i, 0, Info::default()) } } } Ok(()) }).a(ab().run(xps(1))),
        "Vex, Gloomist" => s().a(on(you_hold()).may().exh().text("Exhaust Vex to draw 1?").run(draws(1))),
        "Shadow" => s().i_ready(|_, _, i| matches!(i.loc, Loc::Bf(_))).a(action().cost(1, &[ANY]).exh().t(eu().attacking().here()).text("Stun an enemy unit attacking here").run(stuns())),
        "Ivern, Green Father" => s().a(on(you_conq_hold()).may().exh().text("Exhaust Ivern to turn that battlefield into a Brush?").run(|g, i| { g.replace_bf(i.info.loc, db().tok.brush); Ok(()) })),
        "Brush" => s().stat(|g, m, o, c| if g.loc(o) == g.loc(m) && g.is_unit(o) && (g.animal(o) || g.c(o).tag("Ivern")) { c.might += 1 }).a(on(ev(E_CONQ | E_HOLD, |g, c, e| match *e { Ev::Conquer { p, bf } | Ev::Hold { p, bf } if g.loc(c.me) == Loc::Bf(bf) => Some(Info { loc: Loc::Bf(bf), p: p as u8, ..Info::default() }), _ => None })).ok(|g, i| matches!(i.info.loc, Loc::Bf(b) if !g.bfs[b as usize].under.is_empty())).may().text("Bring back the battlefield Brush replaced?").run(|g, i| g.swap_back(i.info.loc))),
        "Daisy!" => s().i_ready(|_, _, _| true).my_cost(|g, _, pc, c| c.less_e(g.tags4(pc.p), 0)).a(on(attack()).when(|g, o| g.tags4(g.ctrl(o)) == 4).t(eu().here()).run(stuns())),
        "Diana, Scorn of the Moon" => s().a(adds(Cost::e(1)).restr(4)),
        "Moonfall" => sp(vec![bf().f(|g, i, b| g.n_at(i.p, g.loc(b)) > 0), eu().upto(1).free().f(|g, i, o| i.t.first().map_or(true, |t| g.loc(t.o) != g.loc(o))).say("Move an enemy unit there?")], |g, i| { if let Some(b) = i.a() { let l = g.loc(b); if let Some(o) = i.b() { g.go(o, l, i.p)?; } for o in g.my_at(i.opp(), l).collect::<Vec<_>>() { g.weaken(i, o, 2, -99) } } Ok(()) }),
        "LeBlanc, Deceiver" => s().a(on(you_conq_hold()).may().x(X::Discard(1)).exh().text("Discard 1 and exhaust LeBlanc to play a copy of a unit there?").run(|g, i| {
            let l = i.info.loc; if !g.place_ok(i.p, l) { return Ok(()) } let old: Vec<O> = g.units_at(l).collect(); g.token(i.p, db().tok.reflection, l, true)?; let new: Vec<O> = g.units_at(l).filter(|o| !old.contains(o)).collect(); g.do_copy(i, &old, &new) })),
        "Mirror Image" => sp(vec![u()], |g, i| { let Some(o) = i.a() else { return Ok(()) }; let old: Vec<O> = g.units().collect(); g.token(i.p, db().tok.reflection, Loc::Base(i.p as u8), true)?; let new: Vec<O> = g.units().filter(|x| !old.contains(x)).collect(); g.do_copy(i, &[o], &new) }),
        "Kha'Zix, Voidreaver" => s().a(on(you_win_combat()).run(xps(1))).a(act().x(X::Xp(1)).exh().t(u()).text("Spend 1 XP: buff a unit").run(buffs())).a(act().x(X::Xp(2)).exh().t(fu().bf().exhausted()).text("Spend 2 XP: move an exhausted friendly unit to base").run(to_bases())),
        "Void Assault" => sp(vec![fu(), dest(), eu(), dest().f(|g, i, l| i.one(2).map_or(false, |o| g.can_move(o, g.as_loc(l), i.p)))], |g, i| { for (a, b) in [(0, 1), (2, 3)] { if let (Some(o), Some(l)) = (i.one(a), i.one(b)) { let l = g.as_loc(l); g.go(o, l, i.p)?; } } Ok(()) }),
        "Poppy, Keeper of the Hammer" => s().a(on(you_hold()).run(xps(1))).a(act().x(X::Xp(3)).exh().text("Spend 3 XP: draw 1").run(draws(1))),
        "Keeper's Verdict" => sp(vec![eu().bf()], |g, i| { if let Some(o) = i.a() { let w = g.o(o).owner as P; let t = g.choose_text(w, "Top or bottom of your deck?", o, &["Top", "Bottom"])? == 0; g.to_zone(o, Zone::Deck, t) } Ok(()) }),
        // ---- battlefields ----
        "Abandoned Hall" => s().a(on(ev(E_PLAY, |g, _, e| match *e { Ev::Play { o, p, .. } if g.c(o).ty == Ty::Spell => Some(Info { p: p as u8, ..Info::default() }), _ => None })).may().t(fu().here()).text("Give a unit at Abandoned Hall +1 Might?").run(gives(1))),
        "Altar of Blood" => s().save(|g, me, _, o| { if !g.is_unit(o) || g.loc(o) != g.loc(me) || !g.show.map_or(false, |x| x.combat) { return Ok(false) } let p = g.ctrl(o); if g.pay_may(p, Cost::pw(0, &[ANY; 3]), "Pay 3 power to save this unit?", o)? { g.save(o); Ok(true) } else { Ok(false) } }),
        "Black Flame Altar" => s().stat2(|g, m, o, c| if g.loc(o) == g.loc(m) && c.kw[Kw::Temporary as usize] > 0 { c.kw[Kw::Shield as usize] += 1 }),
        "Dusk Rose Lab" => s().a(on(ev(E_BEGIN, |g, c, e| match *e { Ev::Begin(p) if g.n_at(p, g.loc(c.me)) > 0 => Some(Info { p: p as u8, ..Info::default() }), _ => None })).may().x(X::KillHere).text("Kill a unit at Dusk Rose Lab to draw 1?").run(draws(1))),
        "Forgotten Library" => s().a(on(ev(E_PLAY, |g, c, e| match *e { Ev::Play { o, p, e, .. } if e >= 4 && g.c(o).ty == Ty::Spell && g.holds(c.me, p) => Some(Info { p: p as u8, ..Info::default() }), _ => None })).run(|g, i| g.predict(i.p, 1))),
        "Gardens of Becoming" => s().a(act().exh().grant(|g, b, o| g.on_board(o) && g.is_unit(o) && g.loc(o) == g.loc(b)).text("Gain 1 XP").run(xps(1))),
        "Ripper's Bay" => s().a(on(ev(E_TOHAND, |g, c, e| match *e { Ev::ToHand { o, loc } if loc == g.loc(c.me) && g.is_unit(o) && !g.o(o).token => Some(Info { p: g.o(o).owner, loc, ..Info::default() }), _ => None })).may().cost(1, &[]).text("Pay 1 to channel 1 rune exhausted?").run(channels(1))),
        "Star Spring" => s().a(on(ev(E_PLAY, |g, c, e| match *e { Ev::Play { o, p, tok: false, .. } if g.on_board(o) && g.is_unit(o) && g.loc(o) == g.loc(c.me) && matches!(g.loc(o), Loc::Bf(b) if g.bfs[b as usize].units[p] == 1) => Info::at(g, o).map(|n| Info { p: p as u8, ..n }), _ => None })).may().t(fu().here().f(|_, i, o| o != i.info.o)).text("Move another unit at Star Spring to base?").run(to_bases())),
        "The Academy" => s().a(on(hold_here()).run(|g, i| { g.add_pm(i.p, Pm::RepeatNext); Ok(()) })),
        "Trapping Grounds" => s().a(on(conquer_here()).ok(|_, _| true).when(|g, _| g.show.map_or(false, |x| x.combat && g.excess[x.att] >= 3)).run(|g, i| { g.token_i(i, db().tok.bird, false)?; Ok(()) })),
        "Vaults of Helia" => s().a(on(hold_here()).run(|g, i| { g.add_pm(i.p, Pm::UnitsCostMore); Ok(()) })),
    }
}
fn nurture(g: &mut G, i: &Item) -> R { if let Some(o) = g.dig(i.p, 3, i.src, true, |g, o| g.c(o).ty == Ty::Unit)? { if animal_card(g, o) { g.do_this(i, 2, Info::default()) } } Ok(()) }
/// "an occupied battlefield if an enemy unit is alone there"
fn lone_enemy(g: &G, o: O, b: u8) -> bool { g.n_at(1 - g.o(o).ctrl as P, Loc::Bf(b)) == 1 }
impl G {
    /// New Reflections become copies of a chosen unit and get [Temporary].
    fn do_copy(&mut self, i: &Item, from: &[O], new: &[O]) -> R {
        for &o in new { if let Some(x) = self.pick1(i.p, "Choose the unit to copy", i.src, from)? { self.become_copy(o, x) } self.add_mod(o, M::Kw(Kw::Temporary, 1), Dur::Perm) } Ok(())
    }
}
