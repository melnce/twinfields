//! Headless games: `sim <games> [deckA] [deckB] [botA] [botB] [seed]`, `sim cards`, `sim show <deckA> <deckB> <bot> <seed>`.
use riftbound_engine::{bot, db::*, g::*, game::*};
use std::time::Instant;

fn full(d: &Deck) -> Vec<&str> {
    let mut v: Vec<&str> = vec![&d.legend, &d.champion]; v.extend(d.battlefields.iter().map(|x| x.as_str())); v.extend(d.main.iter().map(|x| x.0.as_str()));
    v.retain(|n| find(n).map_or(true, |c| !card(c).supported)); v
}
fn check(g: &G) -> Result<(), String> {
    for p in 0..2 {
        let n = g.objs.iter().filter(|o| o.owner as usize == p && !o.token).count();
        let x = &g.pl[p];
        let z = x.deck.len() + x.hand.len() + x.trash.len() + x.banish.len() + x.rdeck.len() + x.champ.is_some() as usize + x.legends.len() + g.objs.iter().filter(|o| o.owner as usize == p && o.zone == Zone::Field && !o.token).count()
            + g.board.iter().chain(&g.pl[0].runes).chain(&g.pl[1].runes).filter(|&&o| g.o(o).owner as usize == p && !g.o(o).token).count()
            + g.chain.iter().filter(|i| i.kind != IK::Act && i.kind != IK::Trig && g.o(i.src).owner as usize == p && g.o(i.src).zone == Zone::Chain).count()
            + g.bfs.iter().flat_map(|b| &b.face).filter(|&&o| g.o(o).owner as usize == p).count() + g.objs.iter().filter(|o| o.owner as usize == p && o.zone == Zone::Gone && !o.token).count();
        if n != z { return Err(format!("player {p}: {n} cards but {z} found")) }
    }
    Ok(())
}
/// A random pile of supported cards in two domains: no good deck, but it makes every card meet every other one.
/// With `only`, those cards make up a third of it.
fn pile(seed: u64, only: &[CardId]) -> Deck {
    let mut x = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    let mut r = move |n: usize| -> usize { x ^= x << 13; x ^= x >> 7; x ^= x << 17; ((x.wrapping_mul(0x2545F4914F6CDD1D) >> 33) as usize) % n };
    let all: Vec<CardId> = (0..db().cards.len() as u16).filter(|&c| card(c).supported && !card(c).token).collect();
    let must = if only.is_empty() { None } else { Some(only[r(only.len())]) };
    let md = must.map_or(0, |c| card(c).dom);
    let (a, b) = loop { let (a, b) = (1u8 << r(6), 1u8 << r(6)); if a != b && md & !(a | b) == 0 { break (a, b) } };
    let fit = |c: &CardId| { let k = card(*c); k.dom & !(a | b) == 0 };
    let of = |f: &dyn Fn(&Card) -> bool| -> Vec<CardId> { all.iter().copied().filter(|c| fit(c) && f(card(*c))).collect() };
    let main = of(&|k| matches!(k.ty, Ty::Unit | Ty::Gear | Ty::Spell)); let champs = of(&|k| k.ty == Ty::Unit && k.champion); let mine: Vec<CardId> = only.iter().copied().filter(|c| main.contains(c)).collect();
    let leg: Vec<CardId> = all.iter().copied().filter(|&c| card(c).ty == Ty::Legend && (card(c).dom & (a | b) != 0)).collect(); let bfs: Vec<CardId> = all.iter().copied().filter(|&c| card(c).ty == Ty::Battlefield).collect();
    let n = |c: CardId| card(c).name.clone();
    let pick_leg = match must { Some(c) if card(c).ty == Ty::Legend => c, _ => leg[r(leg.len())] };
    let pick_bf = match must { Some(c) if card(c).ty == Ty::Battlefield => c, _ => bfs[r(bfs.len())] };
    let mut m = vec![]; for k in 0..39 { let v = if k % 3 == 0 && !mine.is_empty() { &mine } else { &main }; m.push((n(v[r(v.len())]), 1)) }
    if let Some(c) = must { if matches!(card(c).ty, Ty::Unit | Ty::Gear | Ty::Spell) { m[0] = (n(c), 3) } }
    let rune = |d: u8| (0..db().cards.len() as u16).find(|&c| card(c).ty == Ty::Rune && card(c).dom == d).map(n).unwrap();
    Deck { id: format!("pile {seed}"), name: String::new(), legend: n(pick_leg), champion: n(champs[r(champs.len())]), battlefields: vec![n(pick_bf)], runes: vec![(rune(a), 6), (rune(b), 6)], main: m, side: vec![], extra: { let mut e: Vec<String> = vec![]; for k in 0..3 { let c = n(leg[(seed as usize * 7 + k * 5) % leg.len()]); if c != n(pick_leg) && !e.contains(&c) { e.push(c) } } e }, source: String::new(), event: String::new(), placement: String::new() }
}
/// `sim fuzz <games> [seed] [id prefix]`: random play with random piles, and how often each card was played.
fn fuzz(n: u64, seed: u64, pre: &str) {
    let only: Vec<CardId> = if pre.is_empty() { vec![] } else { (0..db().cards.len() as u16).filter(|&c| card(c).supported && !card(c).token && pre.split(',').any(|p| card(c).id.starts_with(p))).collect() };
    let t = Instant::now(); let th = std::thread::available_parallelism().map_or(2, |x| x.get()) as u64;
    let res: Vec<(u64, u64, u64, Vec<u32>)> = std::thread::scope(|sc| { let hs: Vec<_> = (0..th).map(|w| { let only = &only; sc.spawn(move || {
        let (mut bad, mut turns, mut stuck) = (0, 0, 0); let mut seen = vec![0u32; db().cards.len()];
        for s in (seed..seed + n).filter(|s| s % th == w) {
            let (a, b) = (pile(s * 2, only), pile(s * 2 + 1, only));
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut g = Game::new([&a, &b], s, None).unwrap(); let mut bots = [bot::Bot::new("random", s), bot::Bot::new("random", s + 99)]; let mut k = 0;
                let mut sn = vec![];
                while !g.over() {
                    let w = g.dec().unwrap().p; let id = bots[w].pick(&g); g.apply(id).unwrap(); k += 1;
                    for n in g.take_notes() { if n.ty == "resolve" || n.ty == "play" || n.ty == "ability" { sn.push(n.card) } }
                    if let Err(e) = check(&g.g) { if n == 1 { for o in g.g.objs.iter().enumerate().filter(|(_, o)| !matches!(o.zone, Zone::Deck | Zone::Hand)) { println!("{} {} {:?} {:?} owner {} token {}", o.0, db().cards[o.1.card as usize].name, o.1.zone, o.1.loc, o.1.owner, o.1.token) } for i in &g.g.chain { println!("chain {} {:?}", i.src, i.kind) } println!("{:?}", sn.iter().rev().take(8).map(|&c| &db().cards[c as usize].name).collect::<Vec<_>>()) } panic!("{e}") }
                    if k > 20000 { panic!("game doesn't end, turn {}", g.g.turn) }
                }
                (g.g.turn as u64, g.stuck as u64, sn)
            }));
            match r { Ok((t, k, sn)) => { turns += t; stuck += k; for c in sn { seen[c as usize] += 1 } } Err(_) => { bad += 1; println!("  ^ fuzz seed {s}") } }
        }
        (bad, turns, stuck, seen) }) }).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
    let sum = |f: &dyn Fn(&(u64, u64, u64, Vec<u32>)) -> u64| res.iter().map(|r| f(r)).sum::<u64>();
    println!("{n} games in {:.1}s, {} failed, {:.1} turns, {:.1} illegal tries", t.elapsed().as_secs_f64(), sum(&|r| r.0), sum(&|r| r.1) as f64 / n as f64, sum(&|r| r.2) as f64 / n as f64);
    let never: Vec<&str> = (0..db().cards.len()).filter(|&c| { let k = &db().cards[c]; k.supported && !k.token && k.ty != Ty::Rune && k.ty != Ty::Battlefield && (only.is_empty() || only.contains(&(c as u16))) && !k.rest.is_empty() && res.iter().all(|r| r.3[c] == 0) }).map(|c| db().cards[c].name.as_str()).collect();
    println!("never used: {}", never.join(", "));
}
/// `sim values <games> <bot> [seed]`: what the board looks like at the end of every turn and whether that player won, one line each.
fn values(n: u64, a: &str, seed: u64) {
    let ok: Vec<&Deck> = db().decks.iter().filter(|d| full(d).is_empty()).collect(); let next = std::sync::atomic::AtomicU64::new(0);
    std::thread::scope(|sc| for _ in 0..std::thread::available_parallelism().map_or(2, |x| x.get()) { sc.spawn(|| loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if i >= n { break } let s = seed + i; let mut rows = vec![];
        let d = [ok[(s * 7 + 3) as usize % ok.len()], ok[(s / ok.len() as u64 + s * 11) as usize % ok.len()]];
        let mut g = Game::new(d, s, None).unwrap(); let mut bots = [bot::Bot::new(a, s * 2), bot::Bot::new(a, s * 2 + 7)];
        while !g.over() { let (p, k) = { let d = g.dec().unwrap(); (d.p, d.kind) }; let id = bots[p].pick(&g); if k == Dk::Main && g.dec().unwrap().opts[id as usize] == Opt::EndTurn { rows.push((p, bot::features(&g.g, p))) } g.apply(id).unwrap(); g.out.clear(); }
        let w = g.g.winner.unwrap(); let mut o = String::new();
        for (p, v) in rows { o += &format!("{i} {} {}\n", (p == w) as u8, v.iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>().join(" ")) } print!("{o}");
    }); });
}
/// `sim arena <pairs> <bot> <bot> [seed]`: every deal is played twice with the seats swapped, on all threads.
fn arena(n: u64, a: &str, b: &str, seed: u64) {
    let ok: Vec<&Deck> = db().decks.iter().filter(|d| full(d).is_empty()).collect(); let t = Instant::now(); let next = std::sync::atomic::AtomicU64::new(0);
    let th = std::thread::available_parallelism().map_or(2, |x| x.get());
    let r: Vec<(f64, f64, [f64; 2], [u64; 2], u64, f64)> = std::thread::scope(|sc| { let hs: Vec<_> = (0..th).map(|_| sc.spawn(|| {
        let (mut w, mut w2, mut think, mut moves, mut turns, mut worst) = (0.0, 0.0, [0f64; 2], [0u64; 2], 0, 0f64);
        loop {
            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if i >= n { break } let s = seed + i; let mut won = 0.0;
            let d = [ok[(s * 7 + 3) as usize % ok.len()], ok[(s / ok.len() as u64 + s * 11) as usize % ok.len()]];
            for sw in 0..2usize {
                let mut g = Game::new(d, s, None).unwrap(); let mut bots = [bot::Bot::new(a, s * 2 + sw as u64), bot::Bot::new(b, s * 2 + 7 + sw as u64)];
                while !g.over() { let k = g.dec().unwrap().p ^ sw; let t = Instant::now(); let id = bots[k].pick(&g); let e = t.elapsed().as_secs_f64(); think[k] += e; moves[k] += 1; if k == 0 { worst = worst.max(e) } g.apply(id).unwrap(); g.out.clear(); }
                if g.g.winner.unwrap() ^ sw == 0 { won += 1.0 } turns += g.g.turn as u64;
            }
            w += won; w2 += won * won;
        }
        (w, w2, think, moves, turns, worst) })).collect(); hs.into_iter().map(|h| h.join().unwrap()).collect() });
    let f = |k: &dyn Fn(&(f64, f64, [f64; 2], [u64; 2], u64, f64)) -> f64| r.iter().map(k).sum::<f64>(); let (w, w2, m) = (f(&|x| x.0), f(&|x| x.1), n as f64);
    let se = ((w2 / m - (w / m).powi(2)).max(0.0) / m).sqrt() / 2.0;
    println!("{a} beat {b} {:.1}% ± {:.1} ({} games, {:.1} turns, {:.0}s); {:.1} ms and {:.1} ms per decision, slowest {:.0} ms", w / m * 50.0, se * 100.0, n * 2, f(&|x| x.4 as f64) / m / 2.0, t.elapsed().as_secs_f64(), 1e3 * f(&|x| x.2[0]) / f(&|x| x.3[0] as f64), 1e3 * f(&|x| x.2[1]) / f(&|x| x.3[1] as f64), 1e3 * r.iter().map(|x| x.5).fold(0.0, f64::max));
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = |k: usize, d: &str| a.get(k).cloned().unwrap_or(d.into());
    if arg(0, "") == "cards" {
        let n = db().cards.iter().filter(|c| c.supported).count(); println!("{n} of {} cards supported", db().cards.len());
        for d in &db().decks { let f = full(d); println!("{:28} {}", d.id, if f.is_empty() { "full".into() } else { format!("missing {}: {}", f.len(), f.join(", ")) }) }
        if arg(1, "") == "list" { for c in &db().cards { if !c.supported { println!("{} {}", c.id, c.name) } } }
        return;
    }
    if arg(0, "") == "fuzz" { return fuzz(arg(1, "300").parse().unwrap(), arg(2, "1").parse().unwrap(), &arg(3, "")) }
    if arg(0, "") == "values" { return values(arg(1, "100").parse().unwrap(), &arg(2, "plan"), arg(3, "1").parse().unwrap()) }
    if arg(0, "") == "arena" { return arena(arg(1, "50").parse().unwrap(), &arg(2, "plan"), &arg(3, "greedy"), arg(4, "1").parse().unwrap()) }
    let ok: Vec<&Deck> = db().decks.iter().filter(|d| full(d).is_empty()).collect();
    let deck = |n: &str| db().decks.iter().find(|d| d.id == n);
    if arg(0, "") == "show" {
        let mut g = Game::new([deck(&arg(1, "")).unwrap(), deck(&arg(2, "")).unwrap()], arg(4, "1").parse().unwrap(), None).unwrap();
        let mut r = bot::Bot::new(&arg(3, "greedy"), 7);
        while !g.over() {
            for n in g.take_notes() { println!("{}", bot::line(&g.g, &n)) }
            let id = r.pick(&g); let d = g.dec().unwrap();
            if d.legal.len() > 1 { println!("    P{} {:?}: {} ({} options)", d.p, d.kind, bot::label(&g.g, d.opts[id as usize]), d.legal.len()) }
            g.apply(id).unwrap();
        }
        for n in g.take_notes() { println!("{}", bot::line(&g.g, &n)) }
        return;
    }
    let n: u64 = arg(0, "100").parse().unwrap(); let seed: u64 = arg(5, "1").parse().unwrap();
    let t = Instant::now(); let (mut wins, mut turns, mut decs, mut burn, mut stuck, mut first) = ([0; 2], 0u64, 0u64, 0, 0u64, 0); let mut pts = 0i64; let mut think = [0f64; 2]; let mut moves = [0u64; 2];
    for i in 0..n {
        let s = seed + i;
        let (x, y) = (deck(&arg(1, "")).unwrap_or(ok[(s * 7 + 3) as usize % ok.len()]), deck(&arg(2, "")).unwrap_or(ok[(s / ok.len() as u64 + s * 11) as usize % ok.len()]));
        // bots swap seats every other game
        let sw = i % 2 == 1;
        let mut bots = [bot::Bot::new(&arg(3, "random"), s), bot::Bot::new(&arg(4, "random"), s + 99)];
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut g = Game::new(if sw { [y, x] } else { [x, y] }, s, None).unwrap(); let mut k = 0u64;
            while !g.over() {
                let w = g.dec().unwrap().p ^ sw as usize; let t = Instant::now(); let id = bots[w].pick(&g); think[w] += t.elapsed().as_secs_f64(); moves[w] += 1; g.apply(id).unwrap(); g.out.clear(); k += 1;
                if let Err(e) = check(&g.g) { panic!("{e}") }
                if k > 20000 { panic!("game doesn't end, turn {}", g.g.turn) }
            }
            (g.g.winner.unwrap(), g.g.turn, k, g.g.reason, g.stuck, g.g.first, g.g.pl[0].score + g.g.pl[1].score)
        }));
        match r {
            Ok((w, tn, k, why, st, f, sc)) => { wins[w ^ sw as usize] += 1; turns += tn as u64; decs += k; burn += (why == "burn out") as u32; stuck += st as u64; first += (w == f) as u32; pts += sc as i64 }
            Err(_) => { println!("  ^ game seed {s}: {} vs {}", x.id, y.id) }
        }
    }
    let e = t.elapsed().as_secs_f64(); let d = (wins[0] + wins[1]).max(1) as f64;
    println!("{n} games in {e:.1}s. {} won {}, {} won {}. First player won {:.0}%. Average {:.1} turns, {:.0} decisions, {:.1} points, {burn} by burn out, {:.1} illegal tries", arg(3, "random"), wins[0], arg(4, "random"), wins[1], first as f64 / d * 100.0, turns as f64 / d, decs as f64 / d, pts as f64 / d, stuck as f64 / d);
    println!("time per decision: {:.3} ms and {:.3} ms", think[0] * 1e3 / moves[0].max(1) as f64, think[1] * 1e3 / moves[1].max(1) as f64);
}
