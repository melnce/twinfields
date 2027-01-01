# Play screen

Browser table for playing Riftbound against the bot. Plain TypeScript and Vite, no framework.

- `npm ci && npm run engine && npm run dev` starts it. `npm run engine` copies the built engine in (from `tools/build_engine.sh`). `npm run build` checks types and builds. `npm test` runs the browser tests.
- `src/engine.ts` is the only file that knows the engine's shapes (`docs/INTERFACE.md`). Everything else draws `src/types.ts`.
- `src/mock.ts` holds example positions: open `/?scene=main`, `combat`, `target`, `mulligan`, `crowded` or `over`. Rules are not checked there.
- `scripts/single-file.mjs out.html` packs the app into one page that opens by double-click.
- `scripts/build-data.py` refreshes `src/data/` from a card file.

Card pictures load from Riot's server. Without them each card is drawn from its data.
