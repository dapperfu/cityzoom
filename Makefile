.PHONY: help build run run-web web-tools publish web test lint format clean

WEB_SRC := crates/cityzoom-web
SITE := docs

help:
	@printf '%s\n' \
		'build    cargo build --workspace' \
		'run      desktop egui app' \
		'run-web  wasm-pack and serve crates/cityzoom-web on :8080' \
		'publish  build the wasm page into docs/' \
		'web      publish, then serve docs/ on :8080' \
		'test     cargo test --workspace' \
		'lint     cargo clippy --workspace --all-targets' \
		'format   cargo fmt --all' \
		'clean    cargo clean'

build:
	cargo build --workspace

run:
	cargo run -p cityzoom-desktop

web-tools:
	rustup target add wasm32-unknown-unknown
	command -v wasm-pack >/dev/null || cargo install wasm-pack --locked

run-web: web-tools
	cd $(WEB_SRC) && wasm-pack build --target web --out-dir pkg
	python3 -m http.server 8080 --directory $(WEB_SRC)

# Purpose: Copy the Leaflet page and its wasm package into docs/.
# Rationale: The page imports ./pkg/cityzoom_web.js, so the published tree keeps that layout.
# Assumptions: wasm-pack --target web writes cityzoom_web.js and cityzoom_web_bg.wasm.
# Constraints: Leave other files in docs/ in place, and do not copy wasm-pack's gitignore.
# Reference: plans/20261211_191807_publish-wasm-docs.md
publish: web-tools
	cd $(WEB_SRC) && wasm-pack build --target web --out-dir pkg
	mkdir -p $(SITE)/pkg
	cp $(WEB_SRC)/index.html $(WEB_SRC)/styles.css $(WEB_SRC)/app.js $(SITE)/
	cp $(WEB_SRC)/pkg/cityzoom_web.js $(WEB_SRC)/pkg/cityzoom_web_bg.wasm $(SITE)/pkg/
	if [ -d $(WEB_SRC)/pkg/snippets ]; then rm -rf $(SITE)/pkg/snippets && cp -a $(WEB_SRC)/pkg/snippets $(SITE)/pkg/; fi
	rm -f $(SITE)/pkg/.gitignore

# Purpose: Serve the published docs/ site on port 8080.
# Rationale: The server should show the same tree make publish just wrote.
# Assumptions: python3 http.server is available and serves the wasm file.
# Constraints: The server stays in the foreground on port 8080.
# Reference: plans/20261211_191807_publish-wasm-docs.md
web: publish
	python3 -m http.server 8080 --directory $(SITE)

test:
	cargo test --workspace

lint:
	cargo clippy --workspace --all-targets -- -D warnings

format:
	cargo fmt --all

clean:
	cargo clean
