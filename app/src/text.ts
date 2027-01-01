import type { CardDef, Domain } from "./types.ts";
import { domainIcon, ICON } from "./icons.ts";

export function esc(s: string): string {
  return s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);
}
export const cap = (s: string): string => s.charAt(0).toUpperCase() + s.slice(1);

/** One Power symbol: a domain, "any", or "a/b". */
export function powerIcon(p: string): string {
  if (p === "any") return `<span class="anypow" title="Power of any domain"></span>`;
  const both = p.split("/") as Domain[];
  return both.length > 1 ? `<span class="hyb" title="${both.map(cap).join(" or ")} Power">${both.map(domainIcon).join("")}</span>` : domainIcon(both[0]!);
}
const LETTER: Record<string, string> = { R: "fury", G: "calm", B: "mind", O: "body", P: "chaos", Y: "order", A: "any" };

/** Card text with keywords in bold and the printed symbols drawn. */
export function cardText(raw: string): string {
  return esc(raw).replace(/\[([^\]]+)\]/g, (_, k: string) => {
    if (/^\d+$/.test(k)) return `<span class="en">${k}</span>`;
    if (k === "M") return ICON.might;
    if (k === "E") return `<b class="kw">Exhaust</b>`;
    if (k === "C") return `<span class="anypow" title="Power of this card's domain"></span>`;
    if (LETTER[k]) return powerIcon(LETTER[k]);
    if (/^(&gt;)+$/.test(k)) return "→";
    return `<b class="kw">${k}</b>`;
  }).replace(/\n/g, "<br>");
}

export interface CostNow { energy: number; power: string[] }
export function costHtml(c: CardDef, now?: CostNow | null): string {
  if (c.energy == null && !c.power.length && !now) return "";
  const e = now?.energy ?? c.energy ?? 0;
  const cls = c.energy != null && e < c.energy ? " down" : c.energy != null && e > c.energy ? " up" : "";
  const pow = now?.power ?? c.power;
  return `<span class="cost"><span class="en${cls}">${e}</span>${pow.length ? `<span class="pw">${pow.map(powerIcon).join("")}</span>` : ""}</span>`;
}
export function costWords(c: CardDef, now?: CostNow | null): string {
  const parts: string[] = [];
  const e = now?.energy ?? c.energy;
  if (e != null) parts.push(`${e} Energy`);
  const pow = now?.power ?? c.power;
  for (const p of new Set(pow)) parts.push(`${pow.filter((x) => x === p).length} ${p === "any" ? "" : `${p.split("/").map(cap).join(" or ")} `}Power`);
  return parts.join(" and ");
}
