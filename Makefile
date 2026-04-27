.PHONY: test build deploy-testnet fmt lint

test:
	cargo test --workspace

build:
	stellar contract build

fmt:
	cargo fmt --all

lint:
	cargo clippy --workspace -- -D warnings

deploy-testnet:
	bash scripts/deploy_testnet.sh

invoke-escrow:
	bash scripts/invoke_escrow.sh
