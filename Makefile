.PHONY: fmt check test build verify install verity

fmt:
	cargo fmt --all

check:
	cargo check

test:
	cargo test

build:
	cargo build --release

verify: fmt check test build

install: build
	install -Dm755 target/release/1154codeagent $(HOME)/.local/bin/1154codeagent

verity:
	@printf '%s\n' 'hey its me its verity ask me anything i know about a million things please touch grass stop talking about verity'
