.PHONY: all check rust-check wasm wasm-build landing-check assets clean \
	rust-fmt rust-clippy rust-test landing-format landing-lint landing-typecheck \
	landing-test landing-build

LANDING_DIR := packages/landing
WASM_DIR := crates/plotters-wasm
DATA_DIR := packages/data

all: check

rust-fmt:
	cargo fmt --all -- --check

rust-clippy:
	cargo clippy --workspace --all-targets -- -D warnings

rust-test:
	cargo test --workspace

rust-check: rust-fmt rust-clippy rust-test

wasm:
	cargo build -p plotters-core -p plotters-wasm --target wasm32-unknown-unknown

wasm-build:
	cd $(WASM_DIR) && make build-wasm

landing-format:
	cd $(LANDING_DIR) && pnpm format:check

landing-lint:
	cd $(LANDING_DIR) && pnpm lint

landing-typecheck:
	cd $(LANDING_DIR) && pnpm typecheck

landing-test:
	cd $(LANDING_DIR) && pnpm test:coverage

landing-build:
	cd $(LANDING_DIR) && pnpm build

landing-check: landing-lint landing-typecheck landing-test landing-build

data-sync:
	cd $(DATA_DIR) && uv sync --frozen --reinstall-package open-plotters

data-test:
	cd $(DATA_DIR) && uv run pytest

data-check: data-sync data-test

assets:
	./assets/svg-to-png.sh
	./assets/sync-assets.sh

check: rust-check wasm wasm-build landing-check data-check

clean:
	cargo clean
	rm -rf $(LANDING_DIR)/.next $(LANDING_DIR)/out .turbo
