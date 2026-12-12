# cityzoom

Compare two or four places at the same zoom. The desktop app is egui. The browser page is Leaflet plus a WASM module that builds the share URL.

```
make build
make run
make run-web
make test
```

`make run-web` serves `http://localhost:8080/`. Copied links use `https://cityzoom.link/`. OpenStreetMap raster tiles and Nominatim search are the same services the previous page used. `previous/` is the earlier JavaScript app and is not part of the build.
