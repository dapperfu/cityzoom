# Publish WASM into docs/ and serve it

## TODOs

- [ ] Exempt docs/pkg and docs wasm files from .gitignore
- [ ] Add make publish and make web (web depends on publish, serves docs/ on :8080)
- [ ] Document make publish and make web in README.md
- [ ] Run make publish, confirm docs/ is tracked, and load the served page

`make run-web` in [Makefile](Makefile) builds `crates/cityzoom-web/pkg` and serves that crate on port 8080. The page loads the module from a relative path:

```1:1:crates/cityzoom-web/app.js
import init, { parse_share, build_share, randomize_view } from "./pkg/cityzoom_web.js";
```

`docs/` does not exist yet. [.gitignore](.gitignore) does not name `docs/`, but `pkg/` and `*.wasm` would still ignore `docs/pkg/` and the binary inside it. Those two patterns get exceptions so a published `docs/` tree can be committed. `make clean` will not delete `docs/`. `previous/CNAME` stays where it is.

Before any other edit, write this plan to `plans/<local YYYYMMDD_HHMMSS>_publish-wasm-docs.md` and commit that file alone. Later checkoffs stay in that same file. Each later edit is committed on its own before the next edit.

## `make publish`

Shared toolchain step used by `run-web` and `publish`: add the `wasm32-unknown-unknown` target and install `wasm-pack` when it is missing.

`publish` always rebuilds with `wasm-pack build --target web --out-dir pkg` inside `crates/cityzoom-web` (that `pkg/` stays ignored). It then copies only what the browser loads:

- `index.html`, `styles.css`, and `app.js` to `docs/`
- `pkg/cityzoom_web.js` and `pkg/cityzoom_web_bg.wasm` to `docs/pkg/`
- `pkg/snippets/` when wasm-pack emitted one

It does not copy wasm-pack’s `package.json`, `README.md`, or `.gitignore`. If `docs/pkg/.gitignore` is present, delete it so a generated `*` ignore cannot hide the published package. Leave any other files already in `docs/` in place.

## `make web`

`web` depends on `publish`, then runs `python3 -m http.server 8080 --directory docs`. `run-web` stays the crate-local server. Help text lists both targets.

## Ignore exceptions

Append after the existing `pkg/` and `*.wasm` rules:

```
!docs/pkg/
!docs/pkg/**
!docs/**/*.wasm
```

The wasm negation has to come after `*.wasm`, and `docs/pkg/` has to be un-ignored before the files inside it.

## Docs

[README.md](README.md) gains `make publish` and `make web`, and says `make web` serves `http://localhost:8080/` from `docs/` after building.

## Check

Run `make publish` and confirm `docs/index.html`, `docs/app.js`, `docs/styles.css`, `docs/pkg/cityzoom_web.js`, and `docs/pkg/cityzoom_web_bg.wasm` exist and are not ignored (`git check-ignore` should not match them). Start `make web`, load `http://localhost:8080/`, and confirm the page initializes the WASM module, then stop the server. Commit the published `docs/` files together; the page does not load if those files come from different publishes.
