//! Simple bots: random, greedy (one-ply evaluation) and search (sampled look-ahead).
use crate::{db::*, g::*, game::*};

pub struct Bot { pub kind: u8, pub rng: u64, pub iters: u32, pub w: Weights }
impl Bot {
    /// `greedy`, `plan:20`; for experiments also `greedy@8=7.5,2=3` to change weights.
    pub fn new(kind: &str, seed: u64) -> Bot { let (kind, set) = kind.split_once('@').unwrap_or((kind, "")); let mut w = WEIGHTS; for x in set.split(',') { if let Some((a, b)) = x.split_once('=') { if let (Ok(a), Ok(b)) = (a.parse::<usize>(), b.parse()) { if a < w.len() { w[a] = b } } } } let (k, n) = kind.split_once(':').unwrap_or((kind, "")); Bot { kind: match k { "random" => 0, "greedy" => 1, "plan" => 3, _ => 2 }, rng: seed.wrapping_mul(0x9E3779B97F4A7C15) | 1, iters: n.parse().unwrap_or(20), w } }
    fn rand(&mut self, n: usize) -> usize { let mut x = self.rng; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.rng = x; ((x.wrapping_mul(0x2545F4914F6CDD1D) >> 33) as usize) % n.max(1) }
    /// An option id for the open decision.
    pub fn pick(&mut self, g: &Game) -> u16 {
        let v = options(g);
        if v.len() == 1 { return v[0] }
        W.with(|x| x.set(self.w)); WORK.with(|x| x.set(0));
        match self.kind {
            0 => v[self.rand(v.len())],
            1 => greedy(g, &v, 0, self.rand(1 << 16)).0,
            3 => self.plan(g, &v),
            _ => self.search(g, &v),
        }
    }
    /// Samples what the opponent could hold, plays the best few options out to the end of the next turns, and keeps the best on average.
    fn search(&mut self, g: &Game, v: &[u16]) -> u16 {
        let p = g.dec().unwrap().p;
        let mut c: Vec<(f32, u16)> = v.iter().map(|&i| (try_option(g, i, p, 0, 0), i)).collect();
        c.sort_by(|a, b| b.0.total_cmp(&a.0)); c.truncate(5);
        if c.len() < 2 || c[0].0 > c[1].0 + 60.0 { return c[0].1 }
        let mut sum = vec![0f32; c.len()]; let n = (self.iters as usize / c.len()).max(1);
        for _ in 0..n {
            let seed = self.rand(1 << 30) as u64;
            for k in 0..c.len() {
                let mut s = g.sim(|x| determinize(x, p, seed));
                if step(&mut s, c[k].1).is_err() { sum[k] -= 50.0; continue }
                let stop = s.g.turn + 2; let mut guard = 0;
                while !s.over() && s.g.turn < stop && guard < 150 { let o = options(&s); let a = if o.len() == 1 { o[0] } else { greedy(&s, &o, 1, self.rand(1 << 16)).0 }; if step(&mut s, a).is_err() { break } guard += 1 }
                sum[k] += eval(&s.g, p) + c[k].0 * 0.05;
            }
        }
        c[(0..c.len()).max_by(|&a, &b| sum[a].total_cmp(&sum[b])).unwrap()].1
    }
}
impl Bot {
    /// Plans whole turns: a beam of action orders for this turn, and the opponent's likely answer to the best few.
    fn plan(&mut self, g: &Game, v: &[u16]) -> u16 {
        let p = g.dec().unwrap().p; let salt = self.rand(1 << 16); let seed = self.rng ^ 0x5bd1;
        if let Some(i) = self.hunt(g, v, p, salt) { return i }
        let main = matches!(g.dec().unwrap().kind, Dk::Main);
        // (value now, first step, state) of every way to stop
        let mut ends: Vec<(f32, u16, Game)> = vec![];
        let width = if main { self.w[26] as usize } else { 1 };
        let root = g.sim(|x| determinize(x, p, seed));
        let mut beam: Vec<(f32, u16, Game)> = vec![(0.0, u16::MAX, root)];
        for depth in 0..if main { self.w[27] as usize } else { 1 } {
            if work() > 8000 { break }
            let mut next: Vec<(f32, u16, Game)> = vec![];
            for (_, first, s) in &beam {
                let o = if depth == 0 { v.to_vec() } else { options(s) };
                for &i in &o {
                    let Some(x) = s.g.dec.as_ref().and_then(|d| d.opts.get(i as usize)).copied() else { continue };
                    let f = if depth == 0 { i } else { *first };
                    if matches!(x, Opt::EndTurn) { ends.push((if opt(8) { eval(&s.g, p) } else { at_end(&s.g, p) }, f, s.sim(|_| {}))); continue }
                    let Some(n) = settle(s, i, p, salt, 0) else { continue };
                    let e = eval(&n.g, p);
                    if n.over() || !main || n.g.active != p { ends.push((if main && !opt(8) { at_end(&n.g, p) } else { e }, f, n)) } else { next.push((e, f, n)) }
                }
            }
            next.sort_by(|a, b| b.0.total_cmp(&a.0));
            // different orders often reach the same position
            let mut seen: Vec<(u32, usize, usize)> = vec![]; next.retain(|n| { let k = (n.0.to_bits(), n.2.g.pl[p].hand.len(), n.2.g.board.len()); let new = !seen.contains(&k); seen.push(k); new });
            next.truncate(width); if next.is_empty() { break } beam = next.into_iter().map(|(e, f, s)| (e, f, s.sim(|x| x.auto = 27))).collect();
        }
        if ends.is_empty() { return greedy(g, v, 0, salt).0 }
        ends.sort_by(|a, b| b.0.total_cmp(&a.0));
        if ends[0].0 > 5e3 { return ends[0].1 }
        let keep = self.w[24] as usize; ends.truncate(keep);
        if ends.iter().all(|e| e.1 == ends[0].1) { return ends[0].1 }
        let n = (self.iters as usize / ends.len()).max(1); let mut best = (f32::MIN, v[0]);
        let seeds: Vec<u64> = (0..n).map(|_| self.rand(1 << 30) as u64).collect();
        for (e, f, s) in &ends {
            let mut sum = 0.0; for &sd in &seeds { sum += after(s, p, sd) }
            let x = sum / n as f32 + e * self.w[25]; if x > best.0 { best = (x, *f) }
        }
        best.1
    }
}
impl Bot {
    /// Looks for a win this turn when the points for it are on the table. Early moves of such a line can look like losses, so it has its own search and its own idea of progress.
    fn hunt(&mut self, g: &Game, v: &[u16], p: P, salt: usize) -> Option<u16> {
        if !reachable(&g.g, p) { return None }
        HUNT.with(|h| h.set(p as u8 + 1)); let r = self.hunt1(g, v, p, salt); HUNT.with(|h| h.set(0)); r
    }
    fn hunt1(&mut self, g: &Game, v: &[u16], p: P, salt: usize) -> Option<u16> {
        let mut firsts = wins(&g.sim(|x| determinize(x, p, salt as u64)), v, p, salt, 12, 7, 20000);
        firsts.truncate(4); if firsts.is_empty() { return None }
        // the line assumed an opponent who does nothing: does it survive one who answers?
        let n = (self.iters / 4).clamp(2, 6); let seeds: Vec<u64> = (0..n).map(|_| self.rand(1 << 30) as u64).collect(); let mut best = (0, 0);
        for i in firsts {
            let won = seeds.iter().filter(|&&sd| {
                let mut s = g.sim(|x| determinize(x, p, sd)); if step(&mut s, i).is_err() { return false } let mut guard = 0;
                while !s.over() && !resting(&s.g) && guard < 80 { guard += 1; let o = options(&s); let a = if o.len() == 1 { o[0] } else if s.dec().unwrap().p == p { greedy(&s, &o, 1, salt).0 } else { HUNT.with(|h| h.set(0)); let a = greedy(&s, &o, 1, sd as usize & 0xffff).0; HUNT.with(|h| h.set(p as u8 + 1)); a }; if step(&mut s, a).is_err() { return false } }
                if s.over() { return s.g.winner == Some(p) }
                s.g.active == p && reachable(&s.g, p) && !wins(&s, &options(&s), p, salt, 6, 6, 6000).is_empty()
            }).count();
            if won > best.0 { best = (won, i) }
        }
        if best.0 * 3 >= n as usize { Some(best.1) } else { None }
    }
}
/// Could `p` still score every battlefield this turn and win with it?
fn reachable(g: &G, p: P) -> bool {
    let baron = |v: &[O]| v.iter().any(|&o| g.c(o).name == "Baron Nashor");
    let more = g.bfs.len() == 2 && (baron(&g.pl[p].hand) || baron(&g.pl[p].trash));
    g.active == p && g.winner.is_none() && g.pl[p].score + g.bfs.iter().filter(|b| !b.scored[p]).count() as i16 + more as i16 >= g.victory()
}
/// First steps of action orders that win this turn against an opponent who doesn't respond.
fn wins(root: &Game, v: &[u16], p: P, salt: usize, width: usize, depth: usize, most: u32) -> Vec<u16> {
    let mut won: Vec<u16> = vec![]; let mut beam: Vec<(f32, u16, Game)> = vec![(0.0, u16::MAX, root.sim(|x| x.auto = 27 & !(9 << p)))];
    let start = work();
    for d in 0..depth {
        let mut next: Vec<(f32, u16, Game)> = vec![]; let mut seen: Vec<(u32, usize, usize)> = vec![];
        for (_, first, s) in &beam {
            let o = if d == 0 { v.to_vec() } else { options(s) };
            for &i in &o {
                if work() - start > most || work() > 40000 { return won }
                let Some(x) = s.g.dec.as_ref().and_then(|d| d.opts.get(i as usize)).copied() else { continue };
                if matches!(x, Opt::EndTurn) { continue }
                let f = if d == 0 { i } else { *first }; if won.contains(&f) { continue }
                for style in 0..if matches!(x, Opt::Move(..)) { 3 } else { 1 } {
                    let Some(n) = settle(s, i, p, salt, style) else { continue };
                    if n.over() { if n.g.winner == Some(p) && !won.contains(&f) { won.push(f) } continue }
                    if n.g.active != p { continue }
                    let e = eval(&n.g, p); let k = (e.to_bits(), n.g.pl[p].hand.len(), n.g.board.len());
                    if !seen.contains(&k) { seen.push(k); next.push((e, f, n)) }
                }
            }
        }
        if !won.is_empty() || next.is_empty() { break }
        next.sort_by(|a, b| b.0.total_cmp(&a.0));
        // the easy battlefield first is often the wrong order, so positions compete only with those that scored as many
        let mut kept = [0; 4]; next.retain(|n| { let k = n.2.g.bfs.iter().filter(|b| b.scored[p]).count().min(3); kept[k] += 1; kept[k] <= width });
        beam = next.into_iter().map(|(e, f, s)| (e, f, s.sim(|x| x.auto = 27))).collect();
    }
    won
}
fn opt(k: u32) -> bool { W.with(|x| x.get())[23] as u32 & k != 0 }
/// Takes an option and answers everything that follows until the turn player is free to act. Style 1 moves every unit that can join, 2 moves one alone.
fn settle(g: &Game, id: u16, p: P, salt: usize, style: u8) -> Option<Game> {
    let mut s = g.sim(|_| {}); s.auto(if opt(1) { 7 | 8 << (1 - p) } else { 31 }); if step(&mut s, id).is_err() { return None }
    let mut guard = 0;
    while !s.over() && !resting(&s.g) && guard < 80 {
        guard += 1; let v = options(&s); let d = s.dec().unwrap();
        let done = |o: &u16| d.opts[*o as usize] == Opt::Done;
        let a = if v.len() == 1 { v[0] } else if matches!(d.kind, Dk::Priority | Dk::Focus) && d.p != p { v[0] }
            else if style > 0 && d.kind == Dk::MoveMore && v.iter().any(done) { *v.iter().find(|o| done(o) == (style == 2)).unwrap() }
            else { quick(&s, &v, salt) };
        if step(&mut s, a).is_err() { return None }
    }
    Some(s)
}
/// The position once the opponent has had a simple turn with cards it could hold, at the start of our next main phase.
fn after(g: &Game, p: P, seed: u64) -> f32 {
    let mut s = g.sim(|x| { determinize(x, p, seed); x.auto = if opt(2) { 3 } else if opt(4) { 3 | 8 << (1 - x.active) } else { 27 } }); let mut guard = 0; let mut theirs = s.g.active != p;
    while !s.over() && guard < 120 {
        guard += 1; let d = s.dec().unwrap(); if s.g.active != p { theirs = true }
        if theirs && s.g.active == p && matches!(d.kind, Dk::Main) { break }
        let v = options(&s);
        let a = if s.g.active == p && matches!(d.kind, Dk::Main) { let e = d.opts.iter().position(|o| *o == Opt::EndTurn).unwrap() as u16; if v.contains(&e) { e } else { v[0] } } else if v.len() == 1 { v[0] } else { quick(&s, &v, seed as usize & 0xffff) };
        if step(&mut s, a).is_err() { break }
    }
    eval(&s.g, p)
}
/// Legal options without the ones only a human would want.
fn options(g: &Game) -> Vec<u16> {
    let d = g.dec().unwrap();
    let mut v: Vec<u16> = d.legal.iter().copied().filter(|&i| !matches!(d.opts[i as usize], Opt::RuneExh(_) | Opt::RuneRec(_) | Opt::Cancel)).collect();
    // of several identical cards one is enough
    let mut kept: Vec<Opt> = vec![];
    v.retain(|&i| { let a = d.opts[i as usize]; let twin = kept.iter().any(|b| match (a, *b) { (Opt::Play(x), Opt::Play(y)) | (Opt::Pick(x), Opt::Pick(y)) => same(&g.g, x, y), (Opt::Move(x, l), Opt::Move(y, m)) => l == m && same(&g.g, x, y), _ => false }); if !twin { kept.push(a) } !twin });
    if v.is_empty() { vec![d.legal[0]] } else { v }
}
/// Two copies of a card in the same state, with nothing attached to either, lasting on it or aimed at it.
fn same(g: &G, a: O, b: O) -> bool {
    if !g.real(a) || !g.real(b) || g.o(a).card != g.o(b).card { return false }
    let (x, y) = (g.o(a), g.o(b));
    let state = |x: &Obj| (x.zone, x.loc, x.owner, x.ctrl, x.exhausted, x.stunned, x.emp, x.buffs, x.damage, x.role, x.moves, x.mem);
    let plain = |o: O| !g.mods.iter().any(|m| m.o == o) && !g.board.iter().any(|&e| g.o(e).host == o) && !g.chain.iter().any(|i| i.src == o || i.info.o == o || i.t.iter().any(|t| t.o == o));
    state(x) == state(y) && x.host == NO && y.host == NO && (x.was, x.hurt, x.named, x.unit) == (y.was, y.hurt, y.named, y.unit) && plain(a) && plain(b)
}
/// Redeals everything player `p` can't see.
pub fn determinize(g: &mut G, p: P, seed: u64) {
    g.rng = seed.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    for q in 0..2 {
        let mut v: Vec<O> = g.pl[q].deck.clone(); if q != p { v.extend(&g.pl[q].hand); for b in &g.bfs { v.extend(b.face.iter().filter(|&&o| g.o(o).owner as P == q)) } }
        let mut c: Vec<(CardId, CardId)> = v.iter().map(|&o| (g.o(o).card, g.o(o).print)).collect();
        for i in (1..c.len()).rev() { let j = g.rand(i + 1); c.swap(i, j) }
        // facedown cards must be ones that can be hidden
        for (k, &o) in v.iter().enumerate() { if g.o(o).zone == Zone::Facedown && card(c[k].0).kw[Kw::Hidden as usize] == 0 { if let Some(j) = (0..c.len()).find(|&j| g.o(v[j]).zone != Zone::Facedown && card(c[j].0).kw[Kw::Hidden as usize] > 0) { c.swap(k, j) } } }
        for (k, &o) in v.iter().enumerate() { let x = g.om(o); x.card = c[k].0; x.print = c[k].1 }
        let mut r: Vec<O> = std::mem::take(&mut g.pl[q].rdeck); g.shuffle(&mut r); g.pl[q].rdeck = r;
    }
}
fn resting(g: &G) -> bool { g.chain.is_empty() && g.show.is_none() && matches!(g.dec.as_ref().map(|d| d.kind), Some(Dk::Main) | None) }
/// Value of an option: play it, answer what follows sensibly, look at the result.
fn try_option(g: &Game, id: u16, p: P, depth: u8, salt: usize) -> f32 {
    let d = g.dec().unwrap(); let o = d.opts[id as usize];
    if matches!(o, Opt::EndTurn) { return eval(&g.g, p) + 0.05 }
    let mut s = g.sim(|_| {}); s.auto(31); if step(&mut s, id).is_err() { return -1e9 }
    let mut guard = 0;
    while !s.over() && !resting(&s.g) && guard < 60 {
        guard += 1; let v = options(&s); let d = s.dec().unwrap();
        let a = if v.len() == 1 { v[0] } else if matches!(d.kind, Dk::Priority | Dk::Focus) { v[0] } else if depth < 2 && d.p == p { greedy(&s, &v, depth + 1, salt).0 } else if depth < 1 { greedy(&s, &v, depth + 1, salt).0 } else { v[salt % v.len().min(4)] };
        if step(&mut s, a).is_err() { return -1e9 }
    }
    let mut e = eval(&s.g, p);
    // what it cost only shows in the cards and runes left, so break ties towards keeping options
    if matches!(o, Opt::Pass | Opt::No | Opt::Done) { e += 0.1 }
    e
}
/// A greedy answer inside a simulation: looks at up to ten options and settles what follows each of them roughly.
fn quick(g: &Game, v: &[u16], salt: usize) -> u16 { choose(g, v, 2, 10, salt).0 }
fn greedy(g: &Game, v: &[u16], depth: u8, salt: usize) -> (u16, f32) { choose(g, v, depth, match depth { 0 => 60, 1 => 10, _ => 4 }, salt) }
fn choose(g: &Game, v: &[u16], depth: u8, lim: usize, salt: usize) -> (u16, f32) {
    let p = g.dec().unwrap().p;
    let mut best = (v[0], -1e9f32);
    for (k, &i) in v.iter().enumerate() {
        if k >= lim { break }
        let e = try_option(g, i, p, depth, salt) + ((salt.wrapping_mul(31).wrapping_add(k * 7919)) % 97) as f32 * 1e-4;
        if e > best.1 { best = (i, e) }
    }
    best
}
/// Might without boosts that end this turn.
fn lasting(g: &G, o: O) -> i16 { let ep = g.o(o).ep; let t: i16 = g.mods.iter().filter(|m| m.o == o && m.ep == ep && m.d == Dur::Turn).map(|m| if let M::Might(n) = m.m { n } else { 0 }).sum(); (g.might_raw(o) - t).max(0) }
/// What a position is worth, in units of about one Might on the board. The order matches `eval`.
pub type Weights = [f32; 28];
pub const WEIGHTS: Weights = [7.0, 9.0, 2.2, 2.0, 1.3, 0.3, 1.2, 1.05, 8.5, 3.0, 4.0, 0.12, 0.8, 0.5, 2.6, 0.5, 0.3, 1.0, 0.6, 0.3, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0, 6.0, 7.0];
/// The same for the end of a turn, to choose between whole turns. Worked out from the results of 5,500 games the bot played against itself (`sim values`), scaled so that a point of Might is a little over 1.
pub const ENDS: Weights = [1.23, 7.51, 1.39, 4.11, 2.51, 0.71, 0.03, 1.2, 0.96, -3.3, 1.8, 0.0, 0.88, 0.17, 2.43, -2.1, -0.07, 6.4, 0.52, 1.37, 0.64, 0.1, 0.18, 1.0, 1.0, 1.0, 6.0, 7.0];
// Positions tried since the decision began: bounds the time a decision can take.
thread_local! { static WORK: std::cell::Cell<u32> = const { std::cell::Cell::new(0) } }
fn work() -> u32 { WORK.with(|x| x.get()) }
fn step(s: &mut Game, id: u16) -> Result<(), String> { WORK.with(|x| x.set(x.get() + 1)); s.apply(id) }
thread_local! { static HUNT: std::cell::Cell<u8> = const { std::cell::Cell::new(0) } }
thread_local! { static W: std::cell::Cell<Weights> = const { std::cell::Cell::new(WEIGHTS) } }
/// What each weight is multiplied with in `eval`; weight 11 multiplies 8 to 10, so these follow at the end as extra columns. For working weights out from game results.
pub fn features(g: &G, p: P) -> Vec<f32> {
    let keep = W.with(|x| x.get()); let one = |k: usize, u: f32| { let mut w = [0.0; 28]; w[k] = 1.0; w[11] = u; W.with(|x| x.set(w)); eval(g, p) };
    let zero = one(27, 0.0); let mut v: Vec<f32> = (0..27).map(|k| if k == 11 { 0.0 } else { one(k, 0.0) - zero }).collect();
    for k in 8..11 { v.push(one(k, 1.0) - zero - v[k]) } v.push(zero); W.with(|x| x.set(keep)); v
}
/// How good the state looks for `p`.
pub fn eval(g: &G, p: P) -> f32 { g.frozen(|g| eval1(g, p)) }
/// How good it looks for `p` to end the turn here.
fn at_end(g: &G, p: P) -> f32 { let w = W.with(|x| x.get()); W.with(|x| x.set(ENDS)); let e = eval(g, p); W.with(|x| x.set(w)); e }
fn eval1(g: &G, p: P) -> f32 {
    if let Some(w) = g.winner { return if w == p { 1e4 } else { -1e4 } }
    let w = W.with(|x| x.get()); let mut r = 0.0;
    let h = HUNT.with(|x| x.get());
    if h > 0 {
        // progress towards scoring every battlefield this turn
        let q = h as P - 1; let mut v = 0.0;
        for b in &g.bfs { let l = g.loc(b.o); if b.scored[q] { v += 20.0 } else { v -= g.my_at(1 - q, l).map(|o| g.might(o) as f32 * 1.5 + 1.0).sum::<f32>() } }
        // a unit is worth its Might for each place it can still go to, and something while it waits at home to be readied
        let left: Vec<(Loc, bool)> = g.bfs.iter().filter(|b| !b.scored[q]).map(|b| { let l = g.loc(b.o); (l, g.flagged(crate::dsl::flag::ANY_MOVE_HERE).any(|f| g.loc(f) == l)) }).collect();
        for o in g.my_units(q) {
            let home = matches!(g.loc(o), Loc::Base(_)); let gank = g.kw(o, Kw::Ganking) > 0;
            let k = if g.o(o).exhausted { if home { 0.4 } else { 0.0 } } else { left.iter().filter(|(l, open)| *l != g.loc(o) && (home || gank || *open)).count() as f32 / left.len().max(1) as f32 };
            v += k * (2.0 + g.might(o) as f32);
        }
        r += if q == p { v } else { -v };
    }
    for q in 0..2 {
        let x = &g.pl[q]; let mut v = 0.0; let goal = g.victory();
        for k in 0..x.score { v += w[0] + w[1] * (k as f32 / goal as f32) }
        v += (x.hand.len().min(8) as f32) * w[2] + x.champ.is_some() as i32 as f32 * w[3] + x.runes.len() as f32 * w[4] + x.xp.min(10) as f32 * w[5];
        for o in g.my_units(q) {
            let m = lasting(g, o) as f32; let b = g.o(o);
            v += w[6] + m * w[7] + if g.c(o).s.abs.is_empty() { 0.0 } else { 0.5 } - if b.exhausted && g.active != q { w[15] } else { 0.0 } - if b.stunned { m * w[16] } else { 0.0 } + (g.kw(o, Kw::Tank) + g.kw(o, Kw::Deflect) + g.kw(o, Kw::Ganking)) as f32 * w[19];
            if b.exhausted && g.active == q { v -= m * w[21] }
            if g.kw(o, Kw::Temporary) > 0 { v -= w[17] + m * w[18] }
        }
        for o in g.gears() { if g.ctrl(o) == q { v += if g.o(o).host != NO { w[20] } else { w[12] + g.c(o).cost.e as f32 * w[13] } } }
        for b in &g.bfs {
            let l = g.loc(b.o);
            if b.ctrl as P == q {
                let mine: i16 = g.my_at(q, l).map(|o| lasting(g, o) + g.kw(o, Kw::Shield)).sum();
                let open = g.flagged(crate::dsl::flag::ANY_MOVE_HERE).any(|f| g.loc(f) == l);
                // who could come and take it before it scores again
                let threat: i16 = g.my_units(1 - q).filter(|&o| g.loc(o) != l && (open || matches!(g.loc(o), Loc::Base(_)) || g.kw(o, Kw::Ganking) > 0) && (!g.o(o).exhausted || g.active == q)).map(|o| lasting(g, o) + g.kw(o, Kw::Assault)).sum();
                let urgency = 1.0 + x.score as f32 * w[11];
                v += urgency * if mine as f32 >= threat as f32 * 1.0 { w[8] + w[22] * (mine - threat).min(6) as f32 } else { w[9] + w[10] * mine as f32 / threat.max(1) as f32 };
            }
            v += b.face.iter().filter(|&&o| g.ctrl(o) == q).count() as f32 * w[14];
        }
        r += if q == p { v } else { -v };
    }
    r
}

pub fn zone(z: Zone) -> &'static str { match z { Zone::Deck => "deck", Zone::Hand => "hand", Zone::Trash => "trash", Zone::Banish => "banished", Zone::RuneDeck => "runeDeck", Zone::Champion => "champion", Zone::Board => "board", Zone::Chain => "chain", Zone::Facedown => "hidden", Zone::Legend => "legend", Zone::Field => "battlefield", Zone::Gone => "none" } }
pub fn loc(l: Loc) -> String { match l { Loc::Base(p) => format!("base{p}"), Loc::Bf(b) => format!("bf{b}"), Loc::None => "".into() } }
pub fn name(g: &G, o: O) -> String {
    if o == NO { return String::new() } if o >= PLAYER0 { return format!("player {}", o - PLAYER0 + 1) }
    if let Some(i) = g.chain_by(o) { return card(i.card).name.trim_start_matches('*').to_string() + if i.kind == IK::Spell { "" } else { " ability" } }
    if g.real(o) { g.c(o).name.clone() } else { String::new() }
}
fn place(g: &G, l: Loc) -> String { match l { Loc::Base(_) => "base".into(), Loc::Bf(b) => g.c(g.bfs[b as usize].o).name.clone(), Loc::None => "".into() } }
pub fn label(g: &G, o: Opt) -> String {
    match o {
        Opt::Pass => "Pass".into(), Opt::EndTurn => "End turn".into(), Opt::Play(o) | Opt::FromTrash(o) | Opt::Flow(o) => format!("Play {}", name(g, o)), Opt::Hidden(o) => format!("Play {} from hidden", name(g, o)),
        Opt::Hide(o, b) => format!("Hide {} at {}", name(g, o), place(g, Loc::Bf(b))), Opt::Move(o, l) => format!("Move {} to {}", name(g, o), place(g, l)),
        Opt::Act(me, via, ix) => { let t = ab_text(g, me, via, ix); format!("{}: {t}", name(g, if via == me { me } else { via })) }
        Opt::RuneExh(o) => format!("Exhaust {}", name(g, o)), Opt::RuneRec(o) => format!("Recycle {}", name(g, o)), Opt::Pick(o) => name(g, o), Opt::At(l) => { let mut s = place(g, l); if let Some(c) = s.get(0..1) { s = c.to_uppercase() + &s[1..] } s }
        Opt::Yes => "Yes".into(), Opt::No => "No".into(), Opt::Done => "Done".into(), Opt::Cancel => "Cancel".into(), Opt::Num(n) => n.to_string(), Opt::Mode(k) => format!("Option {}", k + 1), Opt::Card(c) => card(c).name.clone(), Opt::Tag(t) => t.to_string(), Opt::Kind(k) => k.to_string(),
        Opt::Player(p) => format!("Player {}", p + 1), Opt::Text(t) => t.into(),
    }
}
pub fn ab_text(g: &G, me: O, via: O, ix: u8) -> String {
    if ix == crate::play::KWAB { return "Equip".into() } if ix > crate::play::KWAB { return "Empower".into() }
    let a = &g.c(via).s.abs[ix as usize]; if !a.text.is_empty() { a.text.into() } else if a.add.is_some() { "Add resources".into() } else { let _ = me; "use ability".into() }
}
pub fn line(g: &G, n: &Note) -> String {
    let nm = if g.real(n.o) { card(n.card).name.clone() } else { String::new() };
    format!("{:10} P{} {nm} {} {} {} {} {}{}", n.ty, n.p, if n.n != 0 || n.m != 0 { format!("{}/{}", n.n, n.m) } else { "".into() }, if n.from != n.to { format!("{}>{}", zone(n.from), zone(n.to)) } else { "".into() }, if n.lf != n.lt { format!("{}>{}", loc(n.lf), loc(n.lt)) } else { "".into() }, n.s, name(g, n.a), n.list.iter().map(|&o| name(g, o)).collect::<Vec<_>>().join(", "))
}
