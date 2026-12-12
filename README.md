# cityzoom

Compare two or four places at the same zoom. The desktop app is egui. The browser page is Leaflet plus a WASM module that builds the share URL.

```
make build
make run
make run-web
make publish
make web
make test
```

`make run-web` serves `http://localhost:8080/` from the web crate. `make publish` builds the wasm page into `docs/`. `make web` builds that page and serves `http://localhost:8080/` from `docs/`. Copied links use `https://cityzoom.link/`. OpenStreetMap raster tiles and Nominatim search are the same services the previous page used. `previous/` is the earlier JavaScript app and is not part of the build.
