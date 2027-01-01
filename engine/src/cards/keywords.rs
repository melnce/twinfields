//! Keyword abilities that use the chain, and the standard tokens.
use super::Map;
use crate::{cards, db::*, dsl::*, g::*};

pub fn add(m: &mut Map) {
    cards! { m;
        // order matters: 0 = Equip, 1 = Empower (see play::KW_EQUIP)
        "*keywords" => s()
            .a(act().t(fu().say("Choose a unit to equip")).costf(|g, i, c| if let Some(e) = g.c(i.src).equip { c.add(&e) })
                .run(|g, i| { if let (Some(e), Some(u)) = (g.me(i), i.a()) { g.attach(e, u); } Ok(()) }))
            .a(act().when(|g, o| g.o(o).emp == 0 || (g.c(o).s.flag & flag::MULTI_EMP3 != 0 && g.o(o).emp < 3)).costf(|g, i, c| if let Some(e) = g.c(i.src).empower { c.add(&e) })
                .run(|g, i| { if g.o(i.src).ep == i.ep { g.empower(i.src, i.p) } Ok(()) }))
            .a(on(begin()).when(|g, o| g.kw(o, Kw::Temporary) > 0 && !g.flagged(flag::NO_TEMP_HERE).any(|x| g.ctrl(x) == g.ctrl(o) && g.loc(x) == g.loc(o)))
                .run(|g, i| { if let Some(o) = g.me(i) { g.kill_r(&[o], i.p as u8)?; } Ok(()) }))
            .a(on(conq_hold()).when(|g, o| g.is_unit(o) && g.kw(o, Kw::Hunt) > 0).run(|g, i| { let n = if g.on_board(i.src) { g.kw(i.src, Kw::Hunt) } else { 1 }; g.xp(i.p, n); Ok(()) }))
            .a(on(play_me()).when(|g, o| g.kw(o, Kw::Vision) > 0).run(|g, i| g.predict(i.p, 1)))
            .a(on(play_me()).when(|g, o| g.is_unit(o) && g.kw(o, Kw::Weaponmaster) > 0).may().t(gear().friendly().equipment()).text("Weaponmaster: attach an Equipment for its Equip cost, less 1 power?")
                .run(|g, i| {
                    let (Some(u), Some(e)) = (g.me(i), i.a()) else { return Ok(()) };
                    if let Some(mut c) = g.c(e).equip { c.less_pip(ANY); if g.pay_may(i.p, c, "Pay to attach it?", e)? { g.attach(e, u); } }
                    else if let Some(a) = g.c(e).s.abs.iter().find(|a| a.equip) {
                        let mut c = a.cost; c.less_pip(ANY);
                        if a.x.iter().all(|&x| g.x_ok(i.p, e, e, x)) && g.pay_may(i.p, c, "Pay to attach it?", e)? { let mut v = vec![]; for &x in &a.x { g.x_pay(i.p, e, x, &mut v)? } g.attach(e, u); }
                    } Ok(())
                }))
            .a(on(play_me()).when(|g, o| g.is_gear(o) && g.card_kw(o, Kw::QuickDraw) > 0).t(fu().say("Choose a unit to equip")).run(|g, i| { if let (Some(e), Some(u)) = (g.me(i), i.a()) { g.attach(e, u); } Ok(()) }))
            .a(on(attack()).when(|g, o| g.kw(o, Kw::Disarm) > 0).t(eu().here()).run(|g, i| { let n = if g.on_board(i.src) { g.kw(i.src, Kw::Disarm) } else { 1 }; if let Some(o) = i.a() { g.weaken(i, o, n, -99) } Ok(()) }))
            .a(on(ev(E_HOLD, |g, c, e| match *e { Ev::Hold { p, bf } if p != c.p && g.loc(c.me) == Loc::Bf(bf) => Some(Info::default()), _ => None })).when(|g, o| g.is_gear(o) && g.kw(o, Kw::Deploy) > 0)
                .run(|g, i| { if let Some(o) = g.me(i) { g.kill_r(&[o], 255)?; } Ok(()) })),
        "Bomb" => s().a(on(die()).t(eu().here().soft()).run(|g, i| { if let Some(o) = i.a() { g.deal(i, o, 2); } let l = g.here(i); let v: Vec<O> = g.gears().filter(|&o| g.o(o).card == db().tok.bomb && g.ctrl(o) == i.p && g.loc(o) == l).collect(); g.kill_r(&v, i.p as u8)?; Ok(()) })),
        "Shadow Clone" => s().a(on(attack()).may().x(X::BanishTrashUnit).text("Banish a unit from your trash for Assault 4?").run(|g, i| { if let Some(o) = g.me(i) { g.give_kw(o, Kw::Assault, 4) } Ok(()) })),
        "Gold" => s().a(adds(Cost::pw(0, &[ANY])).x(X::KillMe)),
    }
}
