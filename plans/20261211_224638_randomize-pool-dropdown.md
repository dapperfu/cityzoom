# Randomize pool dropdown

## TODOs

- [x] Restructure examples.json into Michigan pairs and Big Ten stadiums, and select by pool name in randomize
- [x] Pass the pool name through the WASM randomize export and expose pool names
- [ ] Add the pool dropdown beside Randomize on the web page and pass the selection
- [ ] Add the same pool combo box beside Randomize in the desktop header
- [ ] Test both pools, publish docs, and check Michigan and Big Ten in the browser

Before any product edit, save this plan as `plans/<local timestamp>_randomize-pool-dropdown.md` and commit that file alone.

Randomize stays a button. A dropdown immediately to its right chooses the pool. The default is **Michigan**, so a click still draws the current pairs. Choosing **Big Ten** does not move the map until Randomize is clicked.

## Pools

Restructure [crates/cityzoom-core/examples.json](crates/cityzoom-core/examples.json) into named pools. [crates/cityzoom-core/src/lib.rs](crates/cityzoom-core/src/lib.rs) `randomize` takes the pool name: `randomize(view, pool, pick)`. An unknown name uses Michigan. Annotations stay as they are today, because only zoom and pane centers change.

**Michigan** is the six existing pairs, unchanged. Two panes apply one pair. Four panes apply two pairs. The toast stays the pair name, or `name + name` in four-pane mode.

**Big Ten** is eleven places, one per school, each centered on that school's football stadium at zoom 16 (the same zoom as the stadium pairs already in Michigan). Two panes pick 2 distinct schools. Four panes pick 4. The toast joins school names with ` vs. `. `pick` selects a lexicographic combination, skipping a school whose latitude matches pane 1 at five decimal places when enough schools remain. This is the same membership the user chose: the conference before Nebraska joined in 2011. Nebraska, Maryland, Rutgers, and the later west-coast members are not included.

Stadium centers, rounded to five decimal places:

- Illinois, Memorial Stadium, Champaign: 40.09931, -88.23599
- Indiana, Memorial Stadium, Bloomington: 39.18091, -86.52557
- Iowa, Kinnick Stadium: 41.65839, -91.55148
- Michigan, Michigan Stadium: 42.26587, -83.74873
- Michigan State, Spartan Stadium: 42.72817, -84.48488
- Minnesota, Huntington Bank Stadium: 44.97652, -93.22458
- Northwestern, Ryan Field: 42.06540, -87.69250
- Ohio State, Ohio Stadium: 40.00169, -83.01973
- Penn State, Beaver Stadium: 40.81215, -77.85620
- Purdue, Ross-Ade Stadium: 40.43432, -86.91849
- Wisconsin, Camp Randall Stadium: 43.06994, -89.41275

Ryan Field is the Northwestern site. Huntington Bank Stadium is Minnesota's on-campus stadium.

## UI

Web header in [crates/cityzoom-web/index.html](crates/cityzoom-web/index.html), styled in [crates/cityzoom-web/styles.css](crates/cityzoom-web/styles.css) to match the black header buttons. [crates/cityzoom-web/app.js](crates/cityzoom-web/app.js) reads the select and passes it to WASM.

[crates/cityzoom-web/src/lib.rs](crates/cityzoom-web/src/lib.rs) `randomize_view` gains the pool string. A `random_pool_names` export fills the dropdown so the labels live in the JSON.

Desktop header in [crates/cityzoom-desktop/src/main.rs](crates/cityzoom-desktop/src/main.rs) gets the same combo box beside Randomize, default Michigan.

## Checks

Extend the core tests beside `randomize_skips_current`: Michigan still leaves the default view, Big Ten returns distinct stadiums from this list of 11, and four-pane mode returns four.

Then `make test`, `make publish` so [docs/](docs/) matches the web crate, and check the page in the browser: Michigan still toasts a current pair, Big Ten centers two stadiums, and four-pane mode centers four.
