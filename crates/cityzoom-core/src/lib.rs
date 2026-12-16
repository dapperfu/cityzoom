//! Shared City Zoom view state, slippy-tile math, and share URLs.
//!
//! Purpose: Keep pane centers, zoom, and annotations identical for the desktop and web apps.
//! Rationale: The previous page encoded that state in the query string and URL fragment.
//! Assumptions: OpenStreetMap raster tiles use the standard Web Mercator slippy scheme.
//! Constraints: Visible pane count is only 2 or 4. Annotation coordinates use four decimal places.
//! Reference: plans/20261211_190358_rust-city-zoom.md

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Base used when copying a link that should open the public web app.
pub const SHARE_ORIGIN: &str = "https://cityzoom.link/";

/// Pixel size of one OpenStreetMap raster tile.
pub const TILE_SIZE: f64 = 256.0;

/// Clicks within this many pixels of the first vertex close a ring.
pub const CLOSE_POINT_PX: f64 = 15.0;

/// Smallest circle stored from a two-click draw, in meters.
pub const MIN_CIRCLE_RADIUS_M: f64 = 20.0;

const COORD_QUERY_DIGITS: i32 = 5;
const MAGIC_PLAIN: f32 = 1.0;
const MAGIC_CIRCLES: f32 = 2.0;
const MAGIC_MULTI: f32 = 3.0;
const MAGIC_MULTI_CIRCLES: f32 = 4.0;
const MAGIC_FOUR: f32 = 5.0;

/// Geographic point in WGS84 degrees.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LatLon {
    pub lat: f64,
    pub lon: f64,
}

/// Circle annotation. Radius is meters, matching Leaflet.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Circle {
    pub center: LatLon,
    pub radius_m: f64,
}

/// Lines and circles drawn on one map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Annotations {
    /// Each inner vec is one polyline. A closed ring repeats its first point.
    pub segments: Vec<Vec<LatLon>>,
    pub circles: Vec<Circle>,
}

/// One map pane.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pane {
    pub center: LatLon,
    pub annotations: Annotations,
}

/// How many panes are on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaneCount {
    Two,
    Four,
}

impl PaneCount {
    /// Number of visible panes.
    pub fn get(self) -> usize {
        match self {
            PaneCount::Two => 2,
            PaneCount::Four => 4,
        }
    }

    /// Parse `n`. Anything other than 4 is two panes.
    pub fn from_n(n: Option<i32>) -> Self {
        if n == Some(4) {
            PaneCount::Four
        } else {
            PaneCount::Two
        }
    }
}

/// Full comparison the URL can round-trip.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct View {
    pub zoom: u8,
    pub count: PaneCount,
    pub panes: [Pane; 4],
}

/// Result of reading a share link.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedShare {
    pub view: View,
    /// True when a fragment was present but was not a known annotation encoding.
    pub annotations_invalid: bool,
}

/// Failure while encoding or decoding a share payload supplied as JSON.
#[derive(Debug, Error)]
pub enum ShareError {
    /// JSON did not match [`View`].
    #[error("share JSON is invalid: {0}")]
    Json(#[from] serde_json::Error),
}

/// Default comparison at zoom 16, centered on each school's mechanical or engineering building.
///
/// Pane order is West Lafayette (Purdue Mechanical Engineering Building), Ann Arbor
/// (G.G. Brown Laboratory), Urbana-Champaign (Sidney Lu Mechanical Engineering Building),
/// and East Lansing (Michigan State Engineering Building).
pub fn default_view() -> View {
    View {
        zoom: 16,
        count: PaneCount::Two,
        panes: [
            pane(40.42827, -86.91288),
            pane(42.29318, -83.71373),
            pane(40.11101, -88.22473),
            pane(42.72494, -84.48134),
        ],
    }
}

fn pane(lat: f64, lon: f64) -> Pane {
    Pane {
        center: LatLon { lat, lon },
        annotations: Annotations::default(),
    }
}

/// A named two-place example from the previous app.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Example {
    pub name: String,
    pub zoom: u8,
    pub lat1: f64,
    pub lon1: f64,
    pub lat2: f64,
    pub lon2: f64,
}

/// One stadium in a place pool. The map centers on this point.
#[derive(Debug, Clone, PartialEq, Deserialize)]
struct Place {
    name: String,
    lat: f64,
    lon: f64,
}

/// A named set of comparisons the randomize button can draw from.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum RandomPool {
    Pairs {
        name: String,
        items: Vec<Example>,
    },
    Places {
        name: String,
        zoom: u8,
        items: Vec<Place>,
    },
}

fn pools() -> Vec<RandomPool> {
    serde_json::from_str(include_str!("../examples.json")).expect("examples.json")
}

fn pool_name(pool: &RandomPool) -> &str {
    match pool {
        RandomPool::Pairs { name, .. } | RandomPool::Places { name, .. } => name,
    }
}

/// Purpose: Return the Michigan pair list when that pool is stored as pairs.
/// Rationale: Michigan is a places pool of city halls, so this list is empty.
/// Assumptions: examples.json names the city pool Michigan and stores it as places.
/// Constraints: City centers are read by randomize, not by this function.
/// Reference: plans/20261215_195557_michigan-cities-only.md
pub fn examples() -> Vec<Example> {
    pools()
        .into_iter()
        .find_map(|pool| match pool {
            RandomPool::Pairs { name, items } if name == "Michigan" => Some(items),
            _ => None,
        })
        .unwrap_or_default()
}

/// Names of the randomize pools, in file order.
pub fn random_pool_names() -> Vec<String> {
    pools().iter().map(pool_name).map(str::to_string).collect()
}

/// Purpose: Apply one named randomize pool to the open panes.
/// Rationale: Michigan samples distinct city halls, and the other pools sample distinct stadiums, for however many panes are visible.
/// Assumptions: Pool names come from examples.json. An unknown name uses the Michigan pool.
/// Constraints: Only zoom and pane centers change. Annotations stay on the cloned view. A place pool uses a lexicographic combination of `pick`, skipping a place whose latitude matches pane 1 at five decimal places when enough places remain.
/// Reference: plans/20261211_224638_randomize-pool-dropdown.md
/// Reference: plans/20261215_195557_michigan-cities-only.md
pub fn randomize(view: &View, pool: &str, pick: u64) -> (View, String) {
    let all = pools();
    let selected = all
        .iter()
        .find(|item| pool_name(item) == pool)
        .or_else(|| all.iter().find(|item| pool_name(item) == "Michigan"));
    match selected {
        Some(RandomPool::Pairs { items, .. }) => randomize_pairs(view, items, pick),
        Some(RandomPool::Places { zoom, items, .. }) => randomize_places(view, *zoom, items, pick),
        None => (view.clone(), String::new()),
    }
}

fn randomize_pairs(view: &View, all: &[Example], pick: u64) -> (View, String) {
    let current = round_digits(view.panes[0].center.lat, COORD_QUERY_DIGITS);
    let others: Vec<&Example> = all
        .iter()
        .filter(|example| round_digits(example.lat1, COORD_QUERY_DIGITS) != current)
        .collect();
    let pool: Vec<&Example> = if others.is_empty() {
        all.iter().collect()
    } else {
        others
    };
    if pool.is_empty() {
        return (view.clone(), String::new());
    }
    let first = pool[(pick as usize) % pool.len()];
    let mut next = view.clone();
    next.zoom = first.zoom;
    next.panes[0].center = LatLon {
        lat: first.lat1,
        lon: first.lon1,
    };
    next.panes[1].center = LatLon {
        lat: first.lat2,
        lon: first.lon2,
    };
    if next.count == PaneCount::Four && pool.len() > 1 {
        let second = pool[(pick as usize + 1) % pool.len()];
        next.panes[2].center = LatLon {
            lat: second.lat1,
            lon: second.lon1,
        };
        next.panes[3].center = LatLon {
            lat: second.lat2,
            lon: second.lon2,
        };
        (next, format!("{} + {}", first.name, second.name))
    } else {
        (next, first.name.clone())
    }
}

fn randomize_places(view: &View, zoom: u8, places: &[Place], pick: u64) -> (View, String) {
    let n = view.count.get().min(places.len());
    if n == 0 {
        return (view.clone(), String::new());
    }
    let current = round_digits(view.panes[0].center.lat, COORD_QUERY_DIGITS);
    let filtered: Vec<usize> = places
        .iter()
        .enumerate()
        .filter(|(_, place)| round_digits(place.lat, COORD_QUERY_DIGITS) != current)
        .map(|(index, _)| index)
        .collect();
    let indexes = if filtered.len() >= n {
        filtered
    } else {
        (0..places.len()).collect()
    };
    let chosen = combination_at(indexes.len(), n, pick);
    let mut next = view.clone();
    next.zoom = zoom;
    let mut names = Vec::with_capacity(n);
    for (slot, offset) in chosen.iter().enumerate() {
        let place = &places[indexes[*offset]];
        next.panes[slot].center = LatLon {
            lat: place.lat,
            lon: place.lon,
        };
        names.push(place.name.as_str());
    }
    (next, names.join(" vs. "))
}

/// Lexicographic combination of `k` indexes from `0..n`, selected by `pick`.
fn combination_at(n: usize, k: usize, pick: u64) -> Vec<usize> {
    let total = binom(n, k);
    if total == 0 {
        return Vec::new();
    }
    let mut index = pick % total;
    let mut out = Vec::with_capacity(k);
    let mut start = 0usize;
    let mut left = k;
    while left > 0 {
        let ways = binom(n - start - 1, left - 1);
        if index < ways {
            out.push(start);
            left -= 1;
        } else {
            index -= ways;
        }
        start += 1;
    }
    out
}

fn binom(n: usize, k: usize) -> u64 {
    if k > n {
        return 0;
    }
    let k = k.min(n - k);
    let mut c = 1u64;
    for i in 0..k {
        c = c * (n - i) as u64 / (i as u64 + 1);
    }
    c
}

/// Web Mercator world pixel of `ll` at integer `zoom`.
pub fn world_px(ll: LatLon, zoom: u8) -> (f64, f64) {
    let n = 2_f64.powi(i32::from(zoom));
    let x = (ll.lon + 180.0) / 360.0 * n * TILE_SIZE;
    let lat = ll.lat.clamp(-85.051_128_78, 85.051_128_78).to_radians();
    let y = (1.0 - (lat.tan() + 1.0 / lat.cos()).ln() / std::f64::consts::PI) / 2.0 * n * TILE_SIZE;
    (x, y)
}

/// Inverse of [`world_px`].
pub fn latlon_from_world(x: f64, y: f64, zoom: u8) -> LatLon {
    let n = 2_f64.powi(i32::from(zoom));
    let lon = x / (n * TILE_SIZE) * 360.0 - 180.0;
    let merc = std::f64::consts::PI * (1.0 - 2.0 * y / (n * TILE_SIZE));
    let lat = merc.sinh().atan().to_degrees();
    LatLon { lat, lon }
}

/// Tile indices that contain world pixel `(x, y)`.
pub fn tile_index(x: f64, y: f64) -> (i32, i32) {
    (
        (x / TILE_SIZE).floor() as i32,
        (y / TILE_SIZE).floor() as i32,
    )
}

/// Raster tile URL. Subdomains `a`–`c` spread requests, matching `{s}.tile.openstreetmap.org`.
pub fn tile_url(zoom: u8, x: i32, y: i32) -> String {
    let sub = b"abc"[((x.unsigned_abs() + y.unsigned_abs()) as usize) % 3] as char;
    let n = 1_i32 << zoom;
    let x = x.rem_euclid(n);
    let y = y.clamp(0, n - 1);
    format!("https://{sub}.tile.openstreetmap.org/{zoom}/{x}/{y}.png")
}

/// Great-circle distance in meters.
pub fn distance_m(a: LatLon, b: LatLon) -> f64 {
    let r = 6_371_000.0;
    let p1 = a.lat.to_radians();
    let p2 = b.lat.to_radians();
    let dp = (b.lat - a.lat).to_radians();
    let dl = (b.lon - a.lon).to_radians();
    let h = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    2.0 * r * h.sqrt().asin()
}

/// Build `https://cityzoom.link/?...#...` for `view`.
pub fn share_url(view: &View) -> String {
    let mut q = format!(
        "zoom={}&lat1={}&lon1={}&lat2={}&lon2={}",
        view.zoom,
        fmt_query(view.panes[0].center.lat),
        fmt_query(view.panes[0].center.lon),
        fmt_query(view.panes[1].center.lat),
        fmt_query(view.panes[1].center.lon),
    );
    if view.count == PaneCount::Four {
        q.push_str(&format!(
            "&n=4&lat3={}&lon3={}&lat4={}&lon4={}",
            fmt_query(view.panes[2].center.lat),
            fmt_query(view.panes[2].center.lon),
            fmt_query(view.panes[3].center.lat),
            fmt_query(view.panes[3].center.lon),
        ));
    }
    let hash = encode_fragment(view);
    if hash.is_empty() {
        format!("{SHARE_ORIGIN}?{q}")
    } else {
        format!("{SHARE_ORIGIN}?{q}#{hash}")
    }
}

/// Read a full URL, a query string, or a raw fragment.
pub fn parse_share(input: &str) -> ParsedShare {
    let mut view = default_view();
    let (query, hash) = split_query_hash(input);
    apply_query(&mut view, &query);
    let annotations_invalid = if hash.is_empty() {
        false
    } else {
        match decode_fragment(&hash) {
            Some(notes) => {
                for (pane, note) in view.panes.iter_mut().zip(notes) {
                    pane.annotations = note;
                }
                false
            }
            None => true,
        }
    };
    ParsedShare {
        view,
        annotations_invalid,
    }
}

/// JSON form of [`share_url`] for the WASM page.
pub fn share_url_from_json(view_json: &str) -> Result<String, ShareError> {
    let view: View = serde_json::from_str(view_json)?;
    Ok(share_url(&view))
}

/// JSON form of [`parse_share`] for the WASM page.
pub fn parse_share_json(input: &str) -> String {
    serde_json::to_string(&parse_share(input).to_json_value()).expect("serialize")
}

impl ParsedShare {
    fn to_json_value(&self) -> serde_json::Value {
        serde_json::json!({
            "view": self.view,
            "annotations_invalid": self.annotations_invalid,
        })
    }
}

fn fmt_query(v: f64) -> String {
    format!("{:.5}", v)
}

fn round_digits(v: f64, digits: i32) -> f64 {
    let s = 10_f64.powi(digits);
    (v * s).round() / s
}

fn round4(v: f64) -> f32 {
    round_digits(v, 4) as f32
}

fn split_query_hash(input: &str) -> (String, String) {
    let trimmed = input.trim();
    let rest = trimmed.split_once("://").map(|(_, r)| r).unwrap_or(trimmed);
    let after_path = rest.find(['?', '#']).map(|i| &rest[i..]).unwrap_or("");
    let (q, h) = if let Some(stripped) = after_path.strip_prefix('?') {
        match stripped.split_once('#') {
            Some((q, h)) => (q.to_string(), h.to_string()),
            None => (stripped.to_string(), String::new()),
        }
    } else if let Some(stripped) = after_path.strip_prefix('#') {
        (String::new(), stripped.to_string())
    } else if trimmed.contains('=') && !trimmed.contains("://") {
        match trimmed.split_once('#') {
            Some((q, h)) => (q.to_string(), h.to_string()),
            None => (trimmed.to_string(), String::new()),
        }
    } else {
        (String::new(), String::new())
    };
    (q, h)
}

fn apply_query(view: &mut View, query: &str) {
    let mut n = None;
    let mut zoom: Option<u8> = None;
    let mut coords = [None; 8];
    for pair in query.split('&') {
        let Some((k, v)) = pair.split_once('=') else {
            continue;
        };
        match k {
            "zoom" => zoom = v.parse().ok(),
            "n" => n = v.parse().ok(),
            "lat1" => coords[0] = v.parse().ok(),
            "lon1" => coords[1] = v.parse().ok(),
            "lat2" => coords[2] = v.parse().ok(),
            "lon2" => coords[3] = v.parse().ok(),
            "lat3" => coords[4] = v.parse().ok(),
            "lon3" => coords[5] = v.parse().ok(),
            "lat4" => coords[6] = v.parse().ok(),
            "lon4" => coords[7] = v.parse().ok(),
            _ => {}
        }
    }
    if let Some(z) = zoom {
        view.zoom = z.min(19);
    }
    view.count = PaneCount::from_n(n);
    for i in 0..4 {
        if let (Some(lat), Some(lon)) = (coords[i * 2], coords[i * 2 + 1]) {
            view.panes[i].center = LatLon { lat, lon };
        }
    }
}

fn encode_fragment(view: &View) -> String {
    let mut any = false;
    for pane in &view.panes {
        if !pane.annotations.segments.is_empty() || !pane.annotations.circles.is_empty() {
            any = true;
        }
    }
    if !any {
        return String::new();
    }
    let mut vals: Vec<f32> = vec![MAGIC_FOUR];
    for pane in &view.panes {
        let segs: Vec<&Vec<LatLon>> = pane
            .annotations
            .segments
            .iter()
            .filter(|s| s.len() >= 2)
            .collect();
        vals.push(segs.len() as f32);
        for seg in segs {
            vals.push(seg.len() as f32);
            for p in seg {
                vals.push(round4(p.lat));
                vals.push(round4(p.lon));
            }
        }
    }
    for pane in &view.panes {
        let circles: Vec<&Circle> = pane
            .annotations
            .circles
            .iter()
            .filter(|c| c.radius_m > 0.0)
            .collect();
        vals.push(circles.len() as f32);
        for c in circles {
            vals.push(round4(c.center.lat));
            vals.push(round4(c.center.lon));
            vals.push(c.radius_m as f32);
        }
    }
    base64url_encode(&f32s_to_bytes(&vals))
}

fn decode_fragment(hash: &str) -> Option<[Annotations; 4]> {
    if let Some(bytes) = base64url_decode(hash) {
        if bytes.len() >= 4 && bytes.len() % 4 == 0 {
            if let Some(notes) = decode_binary(&bytes) {
                return Some(notes);
            }
        }
        if let Ok(text) = std::str::from_utf8(&bytes) {
            if let Some(notes) = decode_json_fragment(text) {
                return Some(notes);
            }
        }
    }
    decode_legacy_csv(hash)
}

fn decode_binary(bytes: &[u8]) -> Option<[Annotations; 4]> {
    let fa = bytes_to_f32s(bytes);
    if fa.is_empty() {
        return None;
    }
    let magic = fa[0];
    if (magic - MAGIC_FOUR).abs() < 0.1 {
        return decode_magic_four(&fa);
    }
    if (magic - MAGIC_PLAIN).abs() < 0.1
        || (magic - MAGIC_CIRCLES).abs() < 0.1
        || (magic - MAGIC_MULTI).abs() < 0.1
        || (magic - MAGIC_MULTI_CIRCLES).abs() < 0.1
    {
        return decode_legacy_binary(&fa, magic);
    }
    None
}

fn decode_magic_four(fa: &[f32]) -> Option<[Annotations; 4]> {
    let mut notes: [Annotations; 4] = Default::default();
    let mut i = 1;
    for note in &mut notes {
        if i >= fa.len() {
            break;
        }
        let n_seg = clamp_count(fa[i], 100);
        i += 1;
        for _ in 0..n_seg {
            if i >= fa.len() {
                break;
            }
            let len = clamp_count(fa[i], 5000);
            i += 1;
            let mut seg = Vec::new();
            for _ in 0..len {
                if i + 1 >= fa.len() {
                    break;
                }
                seg.push(LatLon {
                    lat: f64::from(fa[i]),
                    lon: f64::from(fa[i + 1]),
                });
                i += 2;
            }
            if seg.len() >= 2 {
                note.segments.push(seg);
            }
        }
    }
    for note in &mut notes {
        if i >= fa.len() {
            break;
        }
        let n_c = clamp_count(fa[i], 50);
        i += 1;
        for _ in 0..n_c {
            if i + 2 >= fa.len() {
                break;
            }
            let radius_m = f64::from(fa[i + 2]);
            if radius_m > 0.0 {
                note.circles.push(Circle {
                    center: LatLon {
                        lat: f64::from(fa[i]),
                        lon: f64::from(fa[i + 1]),
                    },
                    radius_m,
                });
            }
            i += 3;
        }
    }
    Some(notes)
}

fn decode_legacy_binary(fa: &[f32], magic: f32) -> Option<[Annotations; 4]> {
    let mut notes: [Annotations; 4] = Default::default();
    let mut i = 3;
    let multi = (magic - MAGIC_MULTI).abs() < 0.1 || (magic - MAGIC_MULTI_CIRCLES).abs() < 0.1;
    if multi {
        let n1 = clamp_count(fa.get(1).copied().unwrap_or(0.0), 100);
        let n2 = clamp_count(fa.get(2).copied().unwrap_or(0.0), 100);
        notes[0].segments = read_segs(fa, &mut i, n1);
        notes[1].segments = read_segs(fa, &mut i, n2);
    } else if (magic - MAGIC_PLAIN).abs() < 0.1 || (magic - MAGIC_CIRCLES).abs() < 0.1 {
        let n1 = clamp_count(fa.get(1).copied().unwrap_or(0.0), 10000);
        let n2 = clamp_count(fa.get(2).copied().unwrap_or(0.0), 10000);
        if let Some(seg) = read_points(fa, &mut i, n1) {
            notes[0].segments.push(seg);
        }
        if let Some(seg) = read_points(fa, &mut i, n2) {
            notes[1].segments.push(seg);
        }
    } else {
        return None;
    }
    if (magic - MAGIC_MULTI_CIRCLES).abs() < 0.1 && i + 1 < fa.len() {
        let n1 = clamp_count(fa[i], 50);
        i += 1;
        let n2 = clamp_count(fa[i], 50);
        i += 1;
        notes[0].circles = read_circles(fa, &mut i, n1);
        notes[1].circles = read_circles(fa, &mut i, n2);
    } else if ((magic - MAGIC_CIRCLES).abs() < 0.1 || (magic - MAGIC_MULTI).abs() < 0.1)
        && i + 5 < fa.len()
    {
        if fa[i + 2] > 0.0 {
            notes[0].circles.push(circle_at(fa, i));
        }
        if fa[i + 5] > 0.0 {
            notes[1].circles.push(circle_at(fa, i + 3));
        }
    }
    Some(notes)
}

fn read_segs(fa: &[f32], i: &mut usize, n: usize) -> Vec<Vec<LatLon>> {
    let mut segs = Vec::new();
    for _ in 0..n {
        if *i >= fa.len() {
            break;
        }
        let len = clamp_count(fa[*i], 5000);
        *i += 1;
        if let Some(seg) = read_points(fa, i, len) {
            segs.push(seg);
        }
    }
    segs
}

fn read_points(fa: &[f32], i: &mut usize, n: usize) -> Option<Vec<LatLon>> {
    let mut seg = Vec::new();
    for _ in 0..n {
        if *i + 1 >= fa.len() {
            break;
        }
        seg.push(LatLon {
            lat: f64::from(fa[*i]),
            lon: f64::from(fa[*i + 1]),
        });
        *i += 2;
    }
    if seg.len() >= 2 {
        Some(seg)
    } else {
        None
    }
}

fn read_circles(fa: &[f32], i: &mut usize, n: usize) -> Vec<Circle> {
    let mut out = Vec::new();
    for _ in 0..n {
        if *i + 2 >= fa.len() {
            break;
        }
        let c = circle_at(fa, *i);
        *i += 3;
        if c.radius_m > 0.0 {
            out.push(c);
        }
    }
    out
}

fn circle_at(fa: &[f32], i: usize) -> Circle {
    Circle {
        center: LatLon {
            lat: f64::from(fa[i]),
            lon: f64::from(fa[i + 1]),
        },
        radius_m: f64::from(fa[i + 2]),
    }
}

fn clamp_count(v: f32, max: usize) -> usize {
    if v.is_finite() && v > 0.0 {
        (v as usize).min(max)
    } else {
        0
    }
}

fn decode_json_fragment(text: &str) -> Option<[Annotations; 4]> {
    let data: serde_json::Value = serde_json::from_str(text).ok()?;
    let mut notes: [Annotations; 4] = Default::default();
    if let Some(seg) = points_from_json(data.get("1").or_else(|| data.get("line1"))) {
        notes[0].segments.push(seg);
    }
    if let Some(seg) = points_from_json(data.get("2").or_else(|| data.get("line2"))) {
        notes[1].segments.push(seg);
    }
    if let Some(c) = circle_from_json(data.get("circle1")) {
        notes[0].circles.push(c);
    }
    if let Some(c) = circle_from_json(data.get("circle2")) {
        notes[1].circles.push(c);
    }
    Some(notes)
}

fn points_from_json(value: Option<&serde_json::Value>) -> Option<Vec<LatLon>> {
    let arr = value?.as_array()?;
    let mut pts = Vec::new();
    for p in arr {
        if let Some(pair) = p.as_array() {
            if pair.len() >= 2 {
                if let (Some(lat), Some(lon)) = (pair[0].as_f64(), pair[1].as_f64()) {
                    pts.push(LatLon { lat, lon });
                }
            }
        }
    }
    if pts.len() >= 2 {
        Some(pts)
    } else {
        None
    }
}

fn circle_from_json(value: Option<&serde_json::Value>) -> Option<Circle> {
    let obj = value?;
    let radius_m = obj.get("radius").and_then(|r| r.as_f64())?;
    if radius_m <= 0.0 {
        return None;
    }
    let center = obj.get("center")?.as_array()?;
    Some(Circle {
        center: LatLon {
            lat: center.first()?.as_f64()?,
            lon: center.get(1)?.as_f64()?,
        },
        radius_m,
    })
}

fn decode_legacy_csv(hash: &str) -> Option<[Annotations; 4]> {
    let mut notes: [Annotations; 4] = Default::default();
    let mut found = false;
    for pair in hash.split('&') {
        let Some((k, v)) = pair.split_once('=') else {
            continue;
        };
        let idx = match k {
            "1" => 0,
            "2" => 1,
            _ => continue,
        };
        let parts: Vec<f64> = v
            .split(',')
            .map(|s| s.parse())
            .collect::<Result<_, _>>()
            .ok()?;
        if parts.len() < 4 || !parts.len().is_multiple_of(2) {
            continue;
        }
        let seg = parts
            .chunks(2)
            .map(|c| LatLon {
                lat: c[0],
                lon: c[1],
            })
            .collect();
        notes[idx].segments.push(seg);
        found = true;
    }
    if found {
        Some(notes)
    } else {
        None
    }
}

fn f32s_to_bytes(vals: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(vals.len() * 4);
    for v in vals {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

fn bytes_to_f32s(bytes: &[u8]) -> Vec<f32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect()
}

fn base64url_encode(bytes: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    let mut i = 0;
    while i + 3 <= bytes.len() {
        let n = ((bytes[i] as u32) << 16) | ((bytes[i + 1] as u32) << 8) | bytes[i + 2] as u32;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(T[((n >> 6) & 63) as usize] as char);
        out.push(T[(n & 63) as usize] as char);
        i += 3;
    }
    if i < bytes.len() {
        let b0 = bytes[i] as u32;
        let b1 = if i + 1 < bytes.len() {
            bytes[i + 1] as u32
        } else {
            0
        };
        let n = (b0 << 16) | (b1 << 8);
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        if i + 1 < bytes.len() {
            out.push(T[((n >> 6) & 63) as usize] as char);
        }
    }
    out.replace('+', "-").replace('/', "_")
}

fn base64url_decode(input: &str) -> Option<Vec<u8>> {
    let mut s = input.replace('-', "+").replace('_', "/");
    while !s.len().is_multiple_of(4) {
        s.push('=');
    }
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let chunk: Vec<u8> = bytes[i..i + 4]
            .iter()
            .filter(|b| **b != b'=')
            .copied()
            .collect();
        if chunk.len() < 2 {
            break;
        }
        let mut n = 0_u32;
        for (k, b) in chunk.iter().enumerate() {
            n |= u32::from(b64_val(*b)?) << (18 - 6 * k);
        }
        out.push((n >> 16) as u8);
        if chunk.len() >= 3 {
            out.push((n >> 8) as u8);
        }
        if chunk.len() == 4 {
            out.push(n as u8);
        }
        i += 4;
    }
    Some(out)
}

fn b64_val(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(actual: f64, expected: f64) -> bool {
        (actual - expected).abs() < 1e-6
    }

    #[test]
    fn default_is_two_panes() {
        let v = default_view();
        assert_eq!(v.count, PaneCount::Two);
        assert_eq!(v.zoom, 16);
        assert!((v.panes[0].center.lat - 40.42827).abs() < 1e-6);
    }

    #[test]
    fn query_round_trip_four() {
        let mut v = default_view();
        v.count = PaneCount::Four;
        v.zoom = 16;
        v.panes[2].annotations.segments.push(vec![
            LatLon { lat: 1.0, lon: 2.0 },
            LatLon { lat: 3.0, lon: 4.0 },
        ]);
        v.panes[3].annotations.circles.push(Circle {
            center: LatLon {
                lat: 5.25,
                lon: 6.5,
            },
            radius_m: 40.0,
        });
        let url = share_url(&v);
        assert!(url.contains("n=4"));
        assert!(url.contains('#'));
        let parsed = parse_share(&url);
        assert!(!parsed.annotations_invalid);
        assert_eq!(parsed.view.count, PaneCount::Four);
        assert_eq!(parsed.view.zoom, 16);
        assert_eq!(parsed.view.panes[2].annotations.segments.len(), 1);
        assert_eq!(parsed.view.panes[3].annotations.circles.len(), 1);
        assert!((parsed.view.panes[0].center.lon - v.panes[0].center.lon).abs() < 1e-4);
    }

    #[test]
    fn omitted_n_is_two() {
        let parsed =
            parse_share("?zoom=18&lat1=42.96445&lon1=-85.66956&lat2=42.96903&lon2=-85.67162");
        assert_eq!(parsed.view.count, PaneCount::Two);
        assert_eq!(parsed.view.zoom, 18);
        assert!((parsed.view.panes[1].center.lat - 42.96903).abs() < 1e-5);
    }

    #[test]
    fn legacy_csv_fragment() {
        let parsed = parse_share("#1=42.1,-85.2,42.2,-85.3&2=41.0,-83.0,41.1,-83.1");
        assert!(!parsed.annotations_invalid);
        assert_eq!(parsed.view.panes[0].annotations.segments[0].len(), 2);
        assert_eq!(parsed.view.panes[1].annotations.segments[0].len(), 2);
        assert!(parsed.view.panes[2].annotations.segments.is_empty());
    }

    #[test]
    fn invalid_fragment_flag() {
        let parsed = parse_share("#not-valid!!!");
        assert!(parsed.annotations_invalid);
    }

    #[test]
    fn tile_url_wraps() {
        let url = tile_url(2, -1, 0);
        assert!(url.contains("/2/3/0.png"));
    }

    #[test]
    fn world_px_round_trip() {
        let ll = LatLon {
            lat: 42.96,
            lon: -85.67,
        };
        let (x, y) = world_px(ll, 13);
        let back = latlon_from_world(x, y, 13);
        assert!((back.lat - ll.lat).abs() < 1e-6);
        assert!((back.lon - ll.lon).abs() < 1e-6);
    }

    /// Purpose: Open Michigan on Detroit and Grand Rapids instead of the old out-of-state pairs.
    /// Rationale: Pick 0 on the default view is the first lexicographic pair, and those panes are the two largest city halls.
    /// Assumptions: The default pane latitude does not match a Michigan city at five decimal places.
    /// Constraints: Two panes stay on zoom 13 and leave the hidden panes alone.
    /// Reference: plans/20261215_195557_michigan-cities-only.md
    #[test]
    fn randomize_skips_current() {
        let v = default_view();
        let (next, name) = randomize(&v, "Michigan", 0);
        assert_eq!(name, "Detroit vs. Grand Rapids");
        assert_eq!(next.zoom, 13);
        assert!(near(next.panes[0].center.lat, 42.32943));
        assert!(near(next.panes[0].center.lon, -83.04447));
        assert!(near(next.panes[1].center.lat, 42.96927));
        assert!(near(next.panes[1].center.lon, -85.67164));
        assert_ne!(next.panes[0].center.lat, v.panes[0].center.lat);
        assert_eq!(next.panes[2].center, v.panes[2].center);
        assert_eq!(next.panes[3].center, v.panes[3].center);
    }

    /// Purpose: Keep the Michigan pool to the ten city halls, in population order.
    /// Rationale: Randomize walks lexicographic pairs, so every city appears in file order, and four panes take the first four.
    /// Assumptions: examples.json stores Michigan as ten places and no longer as pairs.
    /// Constraints: The membership walk uses two-pane combinations only.
    /// Reference: plans/20261215_195557_michigan-cities-only.md
    #[test]
    fn michigan_pool_is_ten_cities() {
        assert!(examples().is_empty());
        let cities = [
            "Detroit",
            "Grand Rapids",
            "Warren",
            "Sterling Heights",
            "Ann Arbor",
            "Lansing",
            "Dearborn",
            "Muskegon",
            "Holland",
            "Traverse City",
        ];
        assert_labels("Michigan", &cities);
        let mut four = default_view();
        four.count = PaneCount::Four;
        let (next, name) = randomize(&four, "Michigan", 0);
        assert_eq!(
            name,
            "Detroit vs. Grand Rapids vs. Warren vs. Sterling Heights"
        );
        assert_eq!(next.zoom, 13);
    }

    #[test]
    fn unknown_pool_uses_michigan() {
        let v = default_view();
        let (known, known_name) = randomize(&v, "Michigan", 3);
        let (unknown, unknown_name) = randomize(&v, "not-a-pool", 3);
        assert_eq!(known_name, unknown_name);
        assert_eq!(known.panes[0].center, unknown.panes[0].center);
        assert_eq!(known.panes[1].center, unknown.panes[1].center);
    }

    /// Purpose: Keep the dropdown order equal to the pool file order.
    /// Rationale: The page fills the select from this list, and Michigan has to stay first.
    /// Assumptions: examples.json lists Michigan, Big Ten, NFL, MLB, then NBA.
    /// Constraints: The names are the pool names, not the team labels.
    /// Reference: plans/20261211_230452_league-stadium-pools.md
    #[test]
    fn pool_names_list_michigan_big_ten_then_leagues() {
        assert_eq!(
            random_pool_names(),
            vec![
                "Michigan".to_string(),
                "Big Ten".to_string(),
                "NFL".to_string(),
                "MLB".to_string(),
                "NBA".to_string()
            ]
        );
    }

    #[test]
    fn big_ten_two_panes_centers_two_stadiums() {
        let v = default_view();
        let (next, name) = randomize(&v, "Big Ten", 0);
        assert_eq!(next.zoom, 16);
        assert_eq!(name, "Illinois vs. Indiana");
        assert!(near(next.panes[0].center.lat, 40.09931));
        assert!(near(next.panes[0].center.lon, -88.23599));
        assert!(near(next.panes[1].center.lat, 39.18091));
        assert!(near(next.panes[1].center.lon, -86.52557));
        assert_eq!(next.panes[2].center, v.panes[2].center);
        assert_eq!(next.panes[3].center, v.panes[3].center);
        assert!(next.panes[0].annotations.segments.is_empty());
    }

    #[test]
    fn big_ten_four_panes_centers_four_stadiums() {
        let mut v = default_view();
        v.count = PaneCount::Four;
        let (next, name) = randomize(&v, "Big Ten", 0);
        assert_eq!(name, "Illinois vs. Indiana vs. Iowa vs. Michigan");
        let lats = [
            next.panes[0].center.lat,
            next.panes[1].center.lat,
            next.panes[2].center.lat,
            next.panes[3].center.lat,
        ];
        assert!(near(lats[0], 40.09931));
        assert!(near(lats[1], 39.18091));
        assert!(near(lats[2], 41.65839));
        assert!(near(lats[3], 42.26587));
        assert_eq!(next.zoom, 16);
    }

    #[test]
    fn big_ten_skips_stadium_already_on_pane_one() {
        let mut v = default_view();
        v.panes[0].center.lat = 40.09931;
        v.panes[0].center.lon = -88.23599;
        let (next, name) = randomize(&v, "Big Ten", 0);
        assert_eq!(name, "Indiana vs. Iowa");
        assert!(near(next.panes[0].center.lat, 39.18091));
        assert!(near(next.panes[1].center.lat, 41.65839));
    }

    #[test]
    fn big_ten_has_eleven_pre_nebraska_schools() {
        let schools = [
            "Illinois",
            "Indiana",
            "Iowa",
            "Michigan",
            "Michigan State",
            "Minnesota",
            "Northwestern",
            "Ohio State",
            "Penn State",
            "Purdue",
            "Wisconsin",
        ];
        let mut seen = Vec::new();
        let v = default_view();
        let total = binom(schools.len(), 2);
        for pick in 0..total {
            let (_, name) = randomize(&v, "Big Ten", pick);
            for school in name.split(" vs. ") {
                if !seen.contains(&school.to_string()) {
                    seen.push(school.to_string());
                }
            }
        }
        assert_eq!(seen, schools);
    }

    fn league_labels(pool: &str, total_teams: usize) -> Vec<String> {
        let mut seen = Vec::new();
        let v = default_view();
        let total = binom(total_teams, 2);
        for pick in 0..total {
            let (_, name) = randomize(&v, pool, pick);
            for label in name.split(" vs. ") {
                if !seen.contains(&label.to_string()) {
                    seen.push(label.to_string());
                }
            }
        }
        seen
    }

    fn assert_labels(pool: &str, expected: &[&str]) {
        let found = league_labels(pool, expected.len());
        let wanted: Vec<String> = expected.iter().map(|label| (*label).to_string()).collect();
        assert_eq!(found, wanted);
    }

    /// Purpose: Confirm each league pool is the December 2026 franchise list.
    /// Rationale: Randomize walks lexicographic pairs, so every label appears in file order.
    /// Assumptions: NFL has 32 rows and MLB and NBA have 30, stored alphabetically.
    /// Constraints: The walk uses two-pane combinations only.
    /// Reference: plans/20261211_230452_league-stadium-pools.md
    #[test]
    fn league_pairs_cover_every_franchise() {
        let nfl = [
            "Arizona Cardinals — State Farm Stadium",
            "Atlanta Falcons — Mercedes-Benz Stadium",
            "Baltimore Ravens — M&T Bank Stadium",
            "Buffalo Bills — Highmark Stadium",
            "Carolina Panthers — Bank of America Stadium",
            "Chicago Bears — Soldier Field",
            "Cincinnati Bengals — Paycor Stadium",
            "Cleveland Browns — Huntington Bank Field",
            "Dallas Cowboys — AT&T Stadium",
            "Denver Broncos — Empower Field at Mile High",
            "Detroit Lions — Ford Field",
            "Green Bay Packers — Lambeau Field",
            "Houston Texans — NRG Stadium",
            "Indianapolis Colts — Lucas Oil Stadium",
            "Jacksonville Jaguars — EverBank Stadium",
            "Kansas City Chiefs — Arrowhead Stadium",
            "Las Vegas Raiders — Allegiant Stadium",
            "Los Angeles Chargers — SoFi Stadium",
            "Los Angeles Rams — SoFi Stadium",
            "Miami Dolphins — Hard Rock Stadium",
            "Minnesota Vikings — U.S. Bank Stadium",
            "New England Patriots — Gillette Stadium",
            "New Orleans Saints — Caesars Superdome",
            "New York Giants — MetLife Stadium",
            "New York Jets — MetLife Stadium",
            "Philadelphia Eagles — Lincoln Financial Field",
            "Pittsburgh Steelers — Acrisure Stadium",
            "San Francisco 49ers — Levi's Stadium",
            "Seattle Seahawks — Lumen Field",
            "Tampa Bay Buccaneers — Raymond James Stadium",
            "Tennessee Titans — Nissan Stadium",
            "Washington Commanders — Northwest Stadium",
        ];
        let mlb = [
            "Arizona Diamondbacks — Chase Field",
            "Athletics — Sutter Health Park",
            "Atlanta Braves — Truist Park",
            "Baltimore Orioles — Oriole Park at Camden Yards",
            "Boston Red Sox — Fenway Park",
            "Chicago Cubs — Wrigley Field",
            "Chicago White Sox — Rate Field",
            "Cincinnati Reds — Great American Ball Park",
            "Cleveland Guardians — Progressive Field",
            "Colorado Rockies — Coors Field",
            "Detroit Tigers — Comerica Park",
            "Houston Astros — Daikin Park",
            "Kansas City Royals — Kauffman Stadium",
            "Los Angeles Angels — Angel Stadium",
            "Los Angeles Dodgers — Dodger Stadium",
            "Miami Marlins — loanDepot park",
            "Milwaukee Brewers — American Family Field",
            "Minnesota Twins — Target Field",
            "New York Mets — Citi Field",
            "New York Yankees — Yankee Stadium",
            "Philadelphia Phillies — Citizens Bank Park",
            "Pittsburgh Pirates — PNC Park",
            "San Diego Padres — Petco Park",
            "San Francisco Giants — Oracle Park",
            "Seattle Mariners — T-Mobile Park",
            "St. Louis Cardinals — Busch Stadium",
            "Tampa Bay Rays — Tropicana Field",
            "Texas Rangers — Globe Life Field",
            "Toronto Blue Jays — Rogers Centre",
            "Washington Nationals — Nationals Park",
        ];
        let nba = [
            "Atlanta Hawks — State Farm Arena",
            "Boston Celtics — TD Garden",
            "Brooklyn Nets — Barclays Center",
            "Charlotte Hornets — Spectrum Center",
            "Chicago Bulls — United Center",
            "Cleveland Cavaliers — Rocket Arena",
            "Dallas Mavericks — American Airlines Center",
            "Denver Nuggets — Ball Arena",
            "Detroit Pistons — Little Caesars Arena",
            "Golden State Warriors — Chase Center",
            "Houston Rockets — Toyota Center",
            "Indiana Pacers — Gainbridge Fieldhouse",
            "Los Angeles Clippers — Intuit Dome",
            "Los Angeles Lakers — Crypto.com Arena",
            "Memphis Grizzlies — FedExForum",
            "Miami Heat — Kaseya Center",
            "Milwaukee Bucks — Fiserv Forum",
            "Minnesota Timberwolves — Target Center",
            "New Orleans Pelicans — Smoothie King Center",
            "New York Knicks — Madison Square Garden",
            "Oklahoma City Thunder — Paycom Center",
            "Orlando Magic — Kia Center",
            "Philadelphia 76ers — Xfinity Mobile Arena",
            "Phoenix Suns — Mortgage Matchup Center",
            "Portland Trail Blazers — Moda Center",
            "Sacramento Kings — Golden 1 Center",
            "San Antonio Spurs — Frost Bank Center",
            "Toronto Raptors — Scotiabank Arena",
            "Utah Jazz — Delta Center",
            "Washington Wizards — Capital One Arena",
        ];
        assert_labels("NFL", &nfl);
        assert_labels("MLB", &mlb);
        assert_labels("NBA", &nba);
    }

    /// Purpose: Check that pick 0 centers the first two alphabetical homes.
    /// Rationale: The rows are stored alphabetically, so the first combination is stable.
    /// Assumptions: Each league pool uses zoom 16 and leaves the hidden panes alone.
    /// Constraints: This covers two-pane mode only.
    /// Reference: plans/20261211_230452_league-stadium-pools.md
    #[test]
    fn league_two_panes_start_with_the_first_pair() {
        let v = default_view();
        let (nfl, nfl_name) = randomize(&v, "NFL", 0);
        assert_eq!(nfl.zoom, 16);
        assert_eq!(
            nfl_name,
            "Arizona Cardinals — State Farm Stadium vs. Atlanta Falcons — Mercedes-Benz Stadium"
        );
        assert!(near(nfl.panes[0].center.lat, 33.52800));
        assert!(near(nfl.panes[0].center.lon, -112.26300));
        assert!(near(nfl.panes[1].center.lat, 33.75556));
        assert!(near(nfl.panes[1].center.lon, -84.40000));
        assert_eq!(nfl.panes[2].center, v.panes[2].center);
        assert_eq!(nfl.panes[3].center, v.panes[3].center);
        let (_, mlb_name) = randomize(&v, "MLB", 0);
        assert_eq!(
            mlb_name,
            "Arizona Diamondbacks — Chase Field vs. Athletics — Sutter Health Park"
        );
        let (nba, nba_name) = randomize(&v, "NBA", 0);
        assert_eq!(nba.zoom, 16);
        assert_eq!(
            nba_name,
            "Atlanta Hawks — State Farm Arena vs. Boston Celtics — TD Garden"
        );
    }

    /// Purpose: Put the 2026 Highmark Stadium on the Bills pane.
    /// Rationale: The new Orchard Park building is the Bills home, and four-pane pick 0 includes it.
    /// Assumptions: Buffalo is the fourth NFL row, so it lands on pane 4 of the first combination.
    /// Constraints: The expected center is the Wikipedia coordinate rounded to five decimal places.
    /// Reference: plans/20261211_230452_league-stadium-pools.md
    #[test]
    fn nfl_four_panes_centers_the_new_highmark_stadium() {
        let mut v = default_view();
        v.count = PaneCount::Four;
        let (next, name) = randomize(&v, "NFL", 0);
        assert_eq!(
            name,
            "Arizona Cardinals — State Farm Stadium vs. Atlanta Falcons — Mercedes-Benz Stadium vs. Baltimore Ravens — M&T Bank Stadium vs. Buffalo Bills — Highmark Stadium"
        );
        assert_eq!(next.zoom, 16);
        assert!(near(next.panes[3].center.lat, 42.77306));
        assert!(near(next.panes[3].center.lon, -78.79222));
    }

    /// Purpose: Give both tenants of a shared building the same map center.
    /// Rationale: MetLife and SoFi each host two franchises, and a draw can show that building twice.
    /// Assumptions: The Giants and Jets are adjacent NFL rows, as are the Chargers and Rams.
    /// Constraints: The centers are compared after the same five-decimal rounding used in the file.
    /// Reference: plans/20261211_230452_league-stadium-pools.md
    #[test]
    fn shared_nfl_stadiums_use_one_center() {
        let v = default_view();
        let mut giants_jets = None;
        let mut chargers_rams = None;
        for pick in 0..binom(32, 2) {
            let (next, name) = randomize(&v, "NFL", pick);
            if name == "New York Giants — MetLife Stadium vs. New York Jets — MetLife Stadium" {
                giants_jets = Some(next);
            } else if name
                == "Los Angeles Chargers — SoFi Stadium vs. Los Angeles Rams — SoFi Stadium"
            {
                chargers_rams = Some(next);
            }
        }
        let giants_jets = giants_jets.expect("Giants and Jets combination");
        assert_eq!(giants_jets.panes[0].center, giants_jets.panes[1].center);
        assert!(near(giants_jets.panes[0].center.lat, 40.81361));
        assert!(near(giants_jets.panes[0].center.lon, -74.07444));
        let chargers_rams = chargers_rams.expect("Chargers and Rams combination");
        assert_eq!(chargers_rams.panes[0].center, chargers_rams.panes[1].center);
        assert!(near(chargers_rams.panes[0].center.lat, 33.95300));
        assert!(near(chargers_rams.panes[0].center.lon, -118.33900));
    }

    /// Purpose: Skip an NFL row whose latitude is already on pane 1.
    /// Rationale: A second click should leave the building the reader is already viewing.
    /// Assumptions: The Cardinals latitude is the first NFL row, so pick 0 advances to the next pair.
    /// Constraints: The skip matches latitude at five decimal places, the same rule as the Big Ten pool.
    /// Reference: plans/20261211_230452_league-stadium-pools.md
    #[test]
    fn nfl_skips_stadium_already_on_pane_one() {
        let mut v = default_view();
        v.panes[0].center.lat = 33.52800;
        let (next, name) = randomize(&v, "NFL", 0);
        assert_eq!(
            name,
            "Atlanta Falcons — Mercedes-Benz Stadium vs. Baltimore Ravens — M&T Bank Stadium"
        );
        assert!(near(next.panes[0].center.lat, 33.75556));
        assert!(near(next.panes[1].center.lat, 39.27806));
    }

    #[test]
    fn json_helpers() {
        let v = default_view();
        let raw = serde_json::to_string(&v).unwrap();
        let url = share_url_from_json(&raw).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&parse_share_json(&url)).unwrap();
        assert_eq!(parsed["annotations_invalid"], false);
    }

    #[test]
    fn distance_is_positive() {
        let d = distance_m(LatLon { lat: 0.0, lon: 0.0 }, LatLon { lat: 0.0, lon: 1.0 });
        assert!(d > 100_000.0 && d < 120_000.0);
    }
}
