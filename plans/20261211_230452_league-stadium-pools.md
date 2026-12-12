# NFL, MLB, and NBA stadium pools

## TODOs

- [x] Add alphabetical NFL, MLB, and NBA place pools to examples.json, one franchise per row, labeled Team — Stadium, zoom 16, December 2026 homes
- [x] Assert pool order, full membership, pick 0, the new Highmark center, and identical centers for MetLife and SoFi
- [x] Draw a full u32 pick in the web Randomize handler so four-pane league draws cover the combination space
- [ ] Run make test, make publish, and check NFL, MLB, NBA, and Michigan in the browser

Before any product edit, save this plan as `plans/<local timestamp>_league-stadium-pools.md` and commit that file alone.

The dropdown already lists pool names from [crates/cityzoom-core/examples.json](crates/cityzoom-core/examples.json) through `random_pool_names()`. Web ([crates/cityzoom-web/app.js](crates/cityzoom-web/app.js)) and desktop ([crates/cityzoom-desktop/src/main.rs](crates/cityzoom-desktop/src/main.rs)) both read that list. Michigan stays the default. Choosing a league does not move the map until Randomize is clicked.

```mermaid
flowchart LR
  dropdown[Pool dropdown]
  button[Randomize]
  michigan[Michigan pairs]
  bigTen[Big Ten]
  nfl[NFL teams]
  mlb[MLB teams]
  nba[NBA teams]
  panes[Visible panes]
  dropdown --> button
  button --> michigan
  button --> bigTen
  button --> nfl
  button --> mlb
  button --> nba
  nfl --> panes
  mlb --> panes
  nba --> panes
```

## Pools

Append three `places` pools after Big Ten, in this order: **NFL**, **MLB**, **NBA**. Each uses zoom 16. Two panes pick 2 distinct rows. Four panes pick 4. The toast joins labels with ` vs. `, the same path as `randomize_places` in [crates/cityzoom-core/src/lib.rs](crates/cityzoom-core/src/lib.rs). Rows are stored alphabetically by the full label so `pick` 0 is the first names in that list.

Each label is `{Team} — {Stadium}` with a space, an em dash, and a space. The map center is that club’s regular-season home as of December 2026. Take the coordinate from that venue’s Wikipedia article and round it to five decimal places, the same precision as the Big Ten rows. Both tenants of a shared building get that same rounded pair, so one draw can show the building on two panes. The existing latitude skip then drops both tenants when pane 1 is already on that latitude.

Venues that moved or were renamed, and the building this list uses:

- Buffalo Bills: the 2026 Highmark Stadium in Orchard Park, `42.77306, -78.79222`
- Kansas City Chiefs: Arrowhead Stadium
- Tennessee Titans: Nissan Stadium in Nashville
- Washington Commanders: Northwest Stadium in Landover
- Chicago Bears: Soldier Field
- Cleveland Browns: Huntington Bank Field on the lakefront
- Jacksonville Jaguars: EverBank Stadium
- Athletics: Sutter Health Park in West Sacramento
- Tampa Bay Rays: Tropicana Field
- Houston Astros: Daikin Park
- Chicago White Sox: Rate Field
- Miami Marlins: loanDepot park
- Los Angeles Clippers: Intuit Dome
- Los Angeles Lakers: Crypto.com Arena
- Cleveland Cavaliers: Rocket Arena
- Phoenix Suns: Mortgage Matchup Center
- Philadelphia 76ers: Xfinity Mobile Arena

The Athletics’ official name has no city. Their June 2026 series at Las Vegas Ballpark stays off this list; the center is Sutter Health Park.

### NFL

- Arizona Cardinals — State Farm Stadium
- Atlanta Falcons — Mercedes-Benz Stadium
- Baltimore Ravens — M&T Bank Stadium
- Buffalo Bills — Highmark Stadium
- Carolina Panthers — Bank of America Stadium
- Chicago Bears — Soldier Field
- Cincinnati Bengals — Paycor Stadium
- Cleveland Browns — Huntington Bank Field
- Dallas Cowboys — AT&T Stadium
- Denver Broncos — Empower Field at Mile High
- Detroit Lions — Ford Field
- Green Bay Packers — Lambeau Field
- Houston Texans — NRG Stadium
- Indianapolis Colts — Lucas Oil Stadium
- Jacksonville Jaguars — EverBank Stadium
- Kansas City Chiefs — Arrowhead Stadium
- Las Vegas Raiders — Allegiant Stadium
- Los Angeles Chargers — SoFi Stadium
- Los Angeles Rams — SoFi Stadium
- Miami Dolphins — Hard Rock Stadium
- Minnesota Vikings — U.S. Bank Stadium
- New England Patriots — Gillette Stadium
- New Orleans Saints — Caesars Superdome
- New York Giants — MetLife Stadium
- New York Jets — MetLife Stadium
- Philadelphia Eagles — Lincoln Financial Field
- Pittsburgh Steelers — Acrisure Stadium
- San Francisco 49ers — Levi's Stadium
- Seattle Seahawks — Lumen Field
- Tampa Bay Buccaneers — Raymond James Stadium
- Tennessee Titans — Nissan Stadium
- Washington Commanders — Northwest Stadium

### MLB

- Arizona Diamondbacks — Chase Field
- Athletics — Sutter Health Park
- Atlanta Braves — Truist Park
- Baltimore Orioles — Oriole Park at Camden Yards
- Boston Red Sox — Fenway Park
- Chicago Cubs — Wrigley Field
- Chicago White Sox — Rate Field
- Cincinnati Reds — Great American Ball Park
- Cleveland Guardians — Progressive Field
- Colorado Rockies — Coors Field
- Detroit Tigers — Comerica Park
- Houston Astros — Daikin Park
- Kansas City Royals — Kauffman Stadium
- Los Angeles Angels — Angel Stadium
- Los Angeles Dodgers — Dodger Stadium
- Miami Marlins — loanDepot park
- Milwaukee Brewers — American Family Field
- Minnesota Twins — Target Field
- New York Mets — Citi Field
- New York Yankees — Yankee Stadium
- Philadelphia Phillies — Citizens Bank Park
- Pittsburgh Pirates — PNC Park
- San Diego Padres — Petco Park
- San Francisco Giants — Oracle Park
- Seattle Mariners — T-Mobile Park
- St. Louis Cardinals — Busch Stadium
- Tampa Bay Rays — Tropicana Field
- Texas Rangers — Globe Life Field
- Toronto Blue Jays — Rogers Centre
- Washington Nationals — Nationals Park

### NBA

- Atlanta Hawks — State Farm Arena
- Boston Celtics — TD Garden
- Brooklyn Nets — Barclays Center
- Charlotte Hornets — Spectrum Center
- Chicago Bulls — United Center
- Cleveland Cavaliers — Rocket Arena
- Dallas Mavericks — American Airlines Center
- Denver Nuggets — Ball Arena
- Detroit Pistons — Little Caesars Arena
- Golden State Warriors — Chase Center
- Houston Rockets — Toyota Center
- Indiana Pacers — Gainbridge Fieldhouse
- Los Angeles Clippers — Intuit Dome
- Los Angeles Lakers — Crypto.com Arena
- Memphis Grizzlies — FedExForum
- Miami Heat — Kaseya Center
- Milwaukee Bucks — Fiserv Forum
- Minnesota Timberwolves — Target Center
- New Orleans Pelicans — Smoothie King Center
- New York Knicks — Madison Square Garden
- Oklahoma City Thunder — Paycom Center
- Orlando Magic — Kia Center
- Philadelphia 76ers — Xfinity Mobile Arena
- Phoenix Suns — Mortgage Matchup Center
- Portland Trail Blazers — Moda Center
- Sacramento Kings — Golden 1 Center
- San Antonio Spurs — Frost Bank Center
- Toronto Raptors — Scotiabank Arena
- Utah Jazz — Delta Center
- Washington Wizards — Capital One Arena

Michigan’s six pairs stay as they are. SoFi Stadium and the Lakers’ Crypto.com Arena are separate from the league rows.

## Web pick range

[crates/cityzoom-web/app.js](crates/cityzoom-web/app.js) draws `pick` from `0..999`. Four-pane NFL has 35,960 combinations, so that range only reaches combinations of the alphabetically earliest teams. The click handler will draw a full `u32` with `crypto.getRandomValues`. `randomize_view` already takes a `u32`. Desktop already passes a full `u64` from `rand_u64()` and needs no change.

## Checks

Extend the tests beside `pool_names_list_michigan_then_big_ten` in [crates/cityzoom-core/src/lib.rs](crates/cityzoom-core/src/lib.rs):

- Pool names are Michigan, Big Ten, NFL, MLB, NBA, in that order.
- Walking every two-pane combination collects 32 NFL labels, 30 MLB labels, and 30 NBA labels, equal to the lists above.
- `pick` 0 in two-pane mode is the first pair in each list, at zoom 16. Four-pane NFL is the first four labels. Bills’ pane for a combination that includes them is `42.77306, -78.79222`.
- A two-pane result whose toast is the Giants and Jets labels has equal centers. The same check for the Chargers and Rams.
- A view whose pane 1 is already the first NFL latitude skips that row, same rule as `big_ten_skips_stadium_already_on_pane_one`.

Then `make test` and `make publish` so [docs/](docs/) includes the new pools in the wasm bundle. In the browser, confirm the dropdown lists NFL, MLB, and NBA; Randomize on each league toasts two `Team — Stadium` labels and recenters both panes; four-pane mode toasts four labels; Michigan still toasts a current pair.
