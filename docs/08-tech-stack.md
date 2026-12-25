# 08 — Tech stack

- Rust 2024 edition, serde/serde_json and pure-Rust `miniz_oxide` in the core
- `wasm-bindgen` for the WASM boundary (`--target web`)
- PyO3 + maturin (`abi3-py311`) for Python; uv for the consumer package
- pnpm 12 + Turborepo + Node 26
- Next.js 16 static export, Tailwind CSS 4, DaisyUI 5, React 19
- Vitest + Testing Library (80% coverage gate), Playwright screenshots
- pytest for the Python consumer CLI
- Conventional Commits via Husky + commitlint; Renovate for deps
