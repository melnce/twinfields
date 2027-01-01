/// <reference lib="webworker" />
import { load, type Engine, type Seat, type Setup } from "./wasm/engine.js";

/** The bot's turn, off the page's thread. The game is rebuilt from its log each time, which takes a few milliseconds. */
export type Ask = { id: number; setup: Setup; log: number[]; seat: Seat };
export type Answer = { id: number; action: number } | { id: number; error: string };
let engine: Promise<Engine> | undefined;
self.onmessage = async ({ data }: MessageEvent<{ bytes: Uint8Array } | Ask>): Promise<void> => {
  if ("bytes" in data) { engine = load(data.bytes); engine.catch(() => { /* reported with the first answer */ }); return; }
  try {
    const game = (await engine!).replay({ ...data.setup, log: data.log });
    const action = game.botAction(data.seat);
    game.free();
    self.postMessage({ id: data.id, action } satisfies Answer);
  } catch (e) { self.postMessage({ id: data.id, error: String(e) } satisfies Answer); }
};
