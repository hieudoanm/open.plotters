# 08 — Tech stack

- Rust 2024 edition, serde/serde_json only in the core
- `wasm-bindgen` for the WASM boundary (`--target web`)
- pnpm 12 + Turborepo + Node 26
- Next.js 16 static export, Tailwind CSS 4, DaisyUI 5, React 19
- Vitest + Testing Library (80% coverage gate), Playwright screenshots
- Conventional Commits via Husky + commitlint; Renovate for deps
