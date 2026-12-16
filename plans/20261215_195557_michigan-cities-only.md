# Michigan cities only

## TODOs

- [ ] Replace the Michigan pairs with the ten-city places pool and update the core comments and tests that still expect the old pairs.
- [ ] Run make test and make publish, then confirm Michigan Randomize centers these cities in the browser.

The Michigan entry in [crates/cityzoom-core/examples.json](crates/cityzoom-core/examples.json) is a `pairs` pool. Several endpoints are outside Michigan (Disneyland, Disney World, Cedar Point, Chicago Loop, SoFi Stadium, Dodger Stadium). Replace that pool with a `places` pool, the same shape as Big Ten, NFL, MLB, and NBA, so Randomize centers each open pane on one Michigan city.

Detroit was named twice. It is one city. The other pools stay as they are.

## Cities

Named: Grand Rapids, Traverse City, Detroit, Muskegon, Holland.

Five more, the next largest incorporated cities by U.S. Census Vintage 2024 population (city limits, not metros or townships): Warren (137,686), Sterling Heights (134,342), Ann Arbor (122,925), Lansing (114,336), Dearborn (106,377).

File order is that same population ranking, largest first, so the first two-pane draw is Detroit vs. Grand Rapids:

- Detroit, Grand Rapids, Warren, Sterling Heights, Ann Arbor, Lansing, Dearborn, Muskegon, Holland, Traverse City

Each point is that city's city hall, stored at five decimal degrees. Zoom is 13, the city-scale default from the original map (stadium pools stay at 16). Two panes toast `City vs. City`. Four panes toast four names joined the same way.

## Code and tests

`randomize` already handles a `places` pool in [crates/cityzoom-core/src/lib.rs](crates/cityzoom-core/src/lib.rs). Update the comments on `examples` and `randomize` that still describe Michigan as the old pairs. `examples()` only returns a pairs pool named Michigan, so it returns an empty list after this change. Nothing else in the repo calls it.

`randomize_skips_current` currently expects `Disneyland vs. Disney World`. Point it at Detroit vs. Grand Rapids for pick 0 on the default view, and assert both centers. Add a check that the ten labels above are the whole Michigan pool, including a four-pane draw.

Big Ten, NFL, MLB, and NBA tests stay unchanged.

## Check

`make test`, then `make publish` so [docs/](docs/) picks up the wasm bundle. In the browser, Randomize with Michigan selected and confirm the toast and both panes are these cities. League pools still randomize their own stadiums.

Before any of that, save this plan as `plans/<local timestamp>_michigan-cities-only.md` and commit that file alone. Later edits follow the repo commit rules: the examples file and the core test that must pass with it go together, and the plan checkoff for that work goes in the same commit.
