.PHONY: help build run run-web test lint format clean

help:
	@printf '%s\n' \
		'build    cargo build --workspace' \
		'run      desktop egui app' \
		'run-web  wasm-pack and serve crates/cityzoom-web on :8080' \
		'test     cargo test --workspace' \
		'lint     cargo clippy --workspace --all-targets' \
		'format   cargo fmt --all' \
		'clean    cargo clean'

build:
	cargo build --workspace

run:
	cargo run -p cityzoom-desktop

run-web:
	rustup target add wasm32-unknown-unknown
	command -v wasm-pack >/dev/null || cargo install wasm-pack --locked
	cd crates/cityzoom-web && wasm-pack build --target web --out-dir pkg
	python3 -m http.server 8080 --directory crates/cityzoom-web

test:
	cargo test --workspace

lint:
	cargo clippy --workspace --all-targets -- -D warnings

format:
	cargo fmt --all

clean:
	cargo clean
