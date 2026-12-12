//! Purpose: Expose share-URL and randomize helpers to the Leaflet page.
//! Rationale: The browser keeps Leaflet for map interaction and uses this crate for the URL contract.
//! Assumptions: The page passes the same View JSON the desktop app serializes.
//! Constraints: wasm-bindgen exports exist only on wasm32. Native builds stay an empty library.
//! Reference: plans/20261211_190358_rust-city-zoom.md

pub use cityzoom_core::parse_share;

#[cfg(target_arch = "wasm32")]
mod wasm_api {
    use cityzoom_core::{default_view, randomize, View};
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

    /// Pick example comparisons and return `{view, name}` JSON.
    #[wasm_bindgen]
    pub fn randomize_view(view_json: &str, pick: u32) -> String {
        let view: View = serde_json::from_str(view_json).unwrap_or_else(|_| default_view());
        let (next, name) = randomize(&view, "Michigan", u64::from(pick));
        serde_json::json!({ "view": next, "name": name }).to_string()
    }
}
