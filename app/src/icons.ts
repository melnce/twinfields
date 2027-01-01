import type { Domain } from "./types.ts";
/** One simple shape per domain, so a domain can be told apart without colour. */
const P: Record<Domain, string> = {
  fury: `<path d="M12 2c1 4 6 6 6 12a6 6 0 0 1-12 0c0-3 2-4 2-7 2 1 3 2 3 4 1-2 2-5 1-9z"/>`,
  calm: `<path d="M21 3C10 3 4 8 4 15l.6 2.600C7.500 13.500 11 10.500 15.500 8.500 11.500 11.500 8 15.500 6 20l2.500 1C16.500 21 21 15 21 3z"/>`,
  mind: `<path d="M12 2l4.500 7.500L24 12l-7.500 2.500L12 22l-4.500-7.500L0 12l7.500-2.500z"/>`,
  body: `<path d="M12 2l9 5v10l-9 5-9-5V7zm0 5.500L8 10v4l4 2.500 4-2.500v-4z" fill-rule="evenodd"/>`,
  chaos: `<path d="M12 2a10 10 0 1 0 10 10h-4a6 6 0 1 1-6-6 3 3 0 0 1 0 6v3a6 6 0 0 0 0-13z"/>`,
  order: `<path d="M12 2l9 3v7c0 5-4 8.500-9 10-5-1.500-9-5-9-10V5zm-1.500 5v4H7v3h3.500v4h3v-4H17v-3h-3.500V7z" fill-rule="evenodd"/>`,
};
export const domainIcon = (d: Domain): string =>
  `<svg class="dom dom-${d}" viewBox="0 0 24 24" aria-hidden="true">${P[d]}</svg>`;
const svg = (b: string, c = ""): string => `<svg class="ico ${c}" viewBox="0 0 24 24" aria-hidden="true">${b}</svg>`;
export const ICON = {
  might: svg(`<path d="M14 2h8v8l-9.500 9.500-3-3L18 8V6h-2L7.500 14.500l-3-3zM3 13l8 8-2 1-2.500-2.500L3.500 22.500 1.500 20.500 4.500 17.500 2 15z"/>`, "might"),
  deck: svg(`<path d="M5 5h10v15H5zM8 2h11v15h-2V4H8z"/>`),
  hand: svg(`<path d="M3 7l7-2 4 14-7 2zM12 4h8v14h-4z"/>`),
  trash: svg(`<path d="M4 6h16v2H4zm2 3h12l-1 12H7zM9 3h6v2H9z"/>`),
  flag: svg(`<path d="M5 2h2v20H5zM8 3h12l-3 5 3 5H8z"/>`),
  eye: svg(`<path d="M12 5c5 0 9 4 11 7-2 3-6 7-11 7S3 15 1 12c2-3 6-7 11-7zm0 3a4 4 0 1 0 0 8 4 4 0 0 0 0-8z" fill-rule="evenodd"/>`),
};
