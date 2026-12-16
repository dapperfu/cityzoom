# Horizontal zoom and locate icon

## TODOs

- [x] Make the Leaflet +/- control a 30px horizontal pair at the top of each map and shift the address bar clear of it.
- [x] Replace the Location text button with a 30px crosshair aligned to the address bar.
- [ ] Copy app.js and styles.css to docs/ and check two-pane, four-pane, and a narrow viewport in the browser.

Each map in [crates/cityzoom-web/app.js](crates/cityzoom-web/app.js) uses Leaflet’s default zoom control (`zoomControl: true`), a vertical stack at the top-left. The address field in [crates/cityzoom-web/styles.css](crates/cityzoom-web/styles.css) is 30px tall and starts at `left: 52px` to clear that stack. The locate control is a black **Location** text button appended to the map container.

The top of each map becomes one row:

```
[+]    [-]   [ address field          × ] [crosshair]   [Line] [Circle]
```

`+` and `-` stay at the top-left only. They sit side by side with a gap, each 30px tall, so the minus control no longer hangs below the address bar. The locate control is a white 30×30 button with a crosshair (circle and four ticks), `title` and `aria-label` “Use my location”, immediately to the right of the address bar and to the left of Line/Circle. Geolocation behavior stays the same.

The desktop app has no `+`/`-` control. This change is the web page only.

## Zoom

In [crates/cityzoom-web/styles.css](crates/cityzoom-web/styles.css), lay `.leaflet-control-zoom` out as a row with about an 8px gap. Give each zoom link its own 30×30 box, radius, and shadow, including the Leaflet touch sizes, so both buttons match the address bar and read as `+` then `-`. Move `.search` right so it starts after that wider pair (about `left: 88px`).

## Locate

In `layout()` in [crates/cityzoom-web/app.js](crates/cityzoom-web/app.js), stop creating the **Location** text button. In `addSearch`, add the crosshair button on the map wrap, stop map clicks from passing through it, and keep the existing `useLocation` handler. Style `.locate` in the CSS file: 30×30, white, top-aligned with the address bar, sitting just left of `.tools`. Shorten the address bar’s right edge so the field, crosshair, and Line/Circle do not overlap.

## Check

Copy [crates/cityzoom-web/app.js](crates/cityzoom-web/app.js) and [crates/cityzoom-web/styles.css](crates/cityzoom-web/styles.css) into [docs/](docs/) the same way `make publish` copies those two files. Rust and the wasm package do not change, so skip a wasm rebuild.

Open the page and confirm, on a two-pane layout and a four-pane layout: zoom is only the top `+` and `-`, both the same height as the address bar; the locate control is a crosshair of that same height; search, clear, Line, and Circle still work and do not overlap. Check a narrow viewport so the address field still shrinks instead of covering the icons.
