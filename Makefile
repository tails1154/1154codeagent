.PHONY: fmt check test build verify install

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
	install -Dm755 target/release/tailscode $(HOME)/.local/bin/tailscode
