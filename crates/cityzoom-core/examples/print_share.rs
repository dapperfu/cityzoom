//! Purpose: Show a share URL built from the default view.
//! Rationale: The example exercises the public library API without a window.
//! Reference: plans/20261211_190358_rust-city-zoom.md

use cityzoom_core::{default_view, share_url, PaneCount};

fn main() {
    let mut view = default_view();
    view.count = PaneCount::Four;
    println!("{}", share_url(&view));
}
