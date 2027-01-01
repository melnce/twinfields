import BotWorker from "./bot.worker.ts?worker&inline";
import type { Answer, Ask } from "./bot.worker.ts";

/** Asks the bot's worker for an action. Resolves to null when there is no working worker, so the caller can think on the page instead. */
export class Thinker {
  private worker: Worker | null = null;
  private next = 0;
  private waiting = new Map<number, (action: number | null) => void>();
  constructor(bytes: Uint8Array) {
    try {
      this.worker = new BotWorker();
      this.worker.onmessage = ({ data }: MessageEvent<Answer>) => { this.waiting.get(data.id)?.("action" in data ? data.action : null); this.waiting.delete(data.id); };
      this.worker.onerror = () => this.stop();
      this.worker.postMessage({ bytes });
    } catch { this.stop(); }
  }
  ask(q: Omit<Ask, "id">): Promise<number | null> {
    if (!this.worker) return Promise.resolve(null);
    const id = ++this.next;
    return new Promise((done) => { this.waiting.set(id, done); this.worker!.postMessage({ id, ...q }); });
  }
  private stop(): void {
    this.worker?.terminate();
    this.worker = null;
    for (const done of this.waiting.values()) done(null);
    this.waiting.clear();
  }
}
