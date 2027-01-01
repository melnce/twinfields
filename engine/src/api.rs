//! One function in, one out: JSON requests from JavaScript.
use crate::{bot, db::*, g::*, game::*, view};
use serde_json::{json, Value};
use std::cell::RefCell;

thread_local! { static GAMES: RefCell<Vec<Option<(Game, bot::Bot)>>> = const { RefCell::new(vec![]) }; static PANIC: RefCell<String> = const { RefCell::new(String::new()) }; }

fn deck(v: &Value) -> Result<Deck, String> {
    if let Some(s) = v.as_str() { return db().decks.iter().find(|d| d.id == s).cloned().ok_or_else(|| format!("unknown deck {s}")) }
    serde_json::from_value(v.clone()).map_err(|e| format!("bad deck list: {e}"))
}
fn seat(v: &Value) -> Option<P> { v.as_u64().map(|x| x as P & 1) }
pub fn call(q: &Value) -> Result<Value, String> {
    let h = q["h"].as_u64().unwrap_or(0) as usize;
    let m = q["m"].as_str().unwrap_or("");
    match m {
        "cards" => return Ok(view::all_cards()),
        "decks" => return Ok(json!(db().decks.iter().filter(|d| view::deck_ok(d)).map(|d| json!({ "id": d.id, "name": d.name, "legend": d.legend, "champion": d.champion, "battlefields": d.battlefields, "runes": d.runes, "main": d.main, "side": d.side, "source": d.source, "event": d.event, "placement": d.placement })).collect::<Vec<_>>())),
        "new" => {
            let (a, b) = (deck(&q["decks"][0])?, deck(&q["decks"][1])?); let seed = q["seed"].as_u64().unwrap_or(1);
            let mut g = Game::new([&a, &b], seed, seat(&q["first"]))?;
            if let Some(l) = q["log"].as_array() { for x in l { g.apply(x.as_u64().unwrap_or(9999) as u16)? } g.out.clear() }
            return GAMES.with(|v| { let mut v = v.borrow_mut(); let k = v.iter().position(|x| x.is_none()).unwrap_or_else(|| { v.push(None); v.len() - 1 }); v[k] = Some((g, bot::Bot::new("greedy", seed + 1))); Ok(json!(k)) });
        }
        "free" => { GAMES.with(|v| if let Some(x) = v.borrow_mut().get_mut(h) { *x = None }); return Ok(Value::Null) }
        "clone" => return GAMES.with(|v| { let mut v = v.borrow_mut(); let (g, r) = v.get(h).and_then(|x| x.as_ref()).ok_or("no such game")?; let n = Some((g.clone(), bot::Bot { kind: r.kind, rng: r.rng, iters: r.iters, w: r.w })); let k = v.iter().position(|x| x.is_none()).unwrap_or_else(|| { v.push(None); v.len() - 1 }); v[k] = n; Ok(json!(k)) }),
        _ => {}
    }
    GAMES.with(|v| {
        let mut v = v.borrow_mut(); let (g, b) = v.get_mut(h).and_then(|x| x.as_mut()).ok_or("no such game")?;
        Ok(match m {
            "view" => view::view(g, seat(&q["seat"])), "decision" => view::decision(g), "log" => json!(g.log),
            "start" => view::events(g, seat(&q["seat"])),
            "apply" => { g.apply(q["id"].as_u64().unwrap_or(9999) as u16)?; view::events(g, seat(&q["seat"])) }
            "bot" => {
                if g.dec().is_none() { return Err("the game is over".into()) }
                b.kind = match q["level"].as_str() { Some("random") => 0, Some("greedy") => 1, Some("search") => 2, _ => 3 }; b.iters = q["iterations"].as_u64().unwrap_or(20) as u32; json!(b.pick(g))
            }
            _ => return Err(format!("unknown call {m}")),
        })
    })
}

#[no_mangle] pub extern "C" fn rb_alloc(n: usize) -> *mut u8 { let mut v = Vec::<u8>::with_capacity(n.max(1)); let p = v.as_mut_ptr(); std::mem::forget(v); p }
/// # Safety
/// `p` and `n` must come from `rb_alloc`.
#[no_mangle] pub unsafe extern "C" fn rb_free(p: *mut u8, n: usize) { drop(Vec::from_raw_parts(p, 0, n.max(1))) }
fn out(s: String) -> *mut u8 { let b = s.into_bytes(); let p = rb_alloc(b.len() + 4); unsafe { std::ptr::copy_nonoverlapping((b.len() as u32).to_le_bytes().as_ptr(), p, 4); std::ptr::copy_nonoverlapping(b.as_ptr(), p.add(4), b.len()) } p }
/// Takes a JSON request and returns a length-prefixed JSON answer, to be freed with `rb_free(p, len + 4)`.
/// # Safety
/// `p` must point to `n` bytes.
#[no_mangle] pub unsafe extern "C" fn rb_call(p: *const u8, n: usize) -> *mut u8 {
    std::panic::set_hook(Box::new(|i| PANIC.with(|x| *x.borrow_mut() = i.to_string())));
    let r = serde_json::from_slice::<Value>(std::slice::from_raw_parts(p, n)).map_err(|e| e.to_string()).and_then(|q| call(&q));
    out(match r { Ok(v) => json!({ "ok": v }), Err(e) => json!({ "err": e }) }.to_string())
}
/// Message of the crash that made the last call trap.
#[no_mangle] pub extern "C" fn rb_panic() -> *mut u8 { out(PANIC.with(|x| x.borrow().clone())) }
