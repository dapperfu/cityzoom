//! Purpose: Expose share-URL and randomize helpers to the Leaflet page.
//! Rationale: The browser keeps Leaflet for map interaction and uses this crate for the URL contract.
//! Assumptions: The page passes the same View JSON the desktop app serializes.
//! Constraints: wasm-bindgen exports exist only on wasm32. Native builds stay an empty library.
//! Reference: plans/20261211_190358_rust-city-zoom.md

pub use cityzoom_core::parse_share;

#[cfg(target_arch = "wasm32")]
mod wasm_api {
    use cityzoom_core::{default_view, random_pool_names as pool_names, randomize, View};
    use wasm_bindgen::prelude::*;

    /// Parse a share URL or the current page location into JSON.
    #[wasm_bindgen]
    pub fn parse_share(input: &str) -> String {
        cityzoom_core::parse_share_json(input)
    }

    /// Build a cityzoom.link URL from View JSON.
    #[wasm_bindgen]
    pub fn build_share(view_json: &str) -> String {
        match cityzoom_core::share_url_from_json(view_json) {
            Ok(url) => url,
            Err(err) => err.to_string(),
        }
    }

    /// Purpose: Tell the page which randomize pools exist.
    /// Rationale: The dropdown labels should come from the same JSON the core crate uses.
    /// Assumptions: examples.json lists Michigan first, and that order is the dropdown order.
    /// Constraints: The return value is a JSON array of pool name strings.
    /// Reference: plans/20261211_224638_randomize-pool-dropdown.md
    #[wasm_bindgen]
    pub fn random_pool_names() -> String {
        serde_json::to_string(&pool_names()).unwrap_or_else(|_| "[]".to_string())
    }

    /// Purpose: Pick a comparison from the named pool and return the next view.
    /// Rationale: The browser dropdown passes the pool, and the page still receives view and name JSON.
    /// Assumptions: view_json is the View the page serializes. Invalid JSON uses the default view.
    /// Constraints: pick is widened to u64. An unknown pool name uses Michigan inside randomize.
    /// Reference: plans/20261211_224638_randomize-pool-dropdown.md
    #[wasm_bindgen]
    pub fn randomize_view(view_json: &str, pool: &str, pick: u32) -> String {
        let view: View = serde_json::from_str(view_json).unwrap_or_else(|_| default_view());
        let (next, name) = randomize(&view, pool, u64::from(pick));
        serde_json::json!({ "view": next, "name": name }).to_string()
    }
}
