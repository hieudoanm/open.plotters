# @open.plotters/landing

Next.js 16 static-export site for OpenPlotters — the open-source charting
library. Routes: `/` (home), `/playground/` (live WASM chart renderer), `/docs/`
(Markdown documentation).

Deployed to GitHub Pages at `https://hieudoanm.github.io/open.plotters/`.

## Commands

```bash
pnpm install
pnpm --filter @open.plotters/wasm build:wasm   # once — generates pkg/ for the playground
pnpm dev
pnpm build        # static export -> out/
pnpm lint && pnpm typecheck && pnpm test:coverage
pnpm e2e:screenshots
```

See `AGENTS.md` for conventions (basePath, themes, docs link rules, WASM
JSON-string contract).
