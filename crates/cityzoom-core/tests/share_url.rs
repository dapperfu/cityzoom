//! Purpose: Check the public share API the way an external crate would.
//! Rationale: Legacy two-map links and four-map round trips are the contract both UIs share.
//! Reference: plans/20261211_190358_rust-city-zoom.md

use cityzoom_core::{parse_share, share_url, Circle, LatLon, PaneCount, View};

#[test]
fn legacy_two_map_query_defaults_count() {
    let parsed = parse_share(
        "https://cityzoom.link/?zoom=18&lat1=42.96445&lon1=-85.66956&lat2=42.96903&lon2=-85.67162",
    );
    assert_eq!(parsed.view.count, PaneCount::Two);
    assert_eq!(parsed.view.zoom, 18);
    assert!(!parsed.annotations_invalid);
}

#[test]
fn magic_five_round_trip() {
    let mut view: View = cityzoom_core::default_view();
    view.count = PaneCount::Four;
    view.panes[0].annotations.segments.push(vec![
        LatLon {
            lat: 10.0,
            lon: 20.0,
        },
        LatLon {
            lat: 11.0,
            lon: 21.0,
        },
    ]);
    view.panes[1].annotations.circles.push(Circle {
        center: LatLon { lat: 1.5, lon: 2.5 },
        radius_m: 30.0,
    });
    let parsed = parse_share(&share_url(&view));
    assert_eq!(parsed.view.count.get(), 4);
    assert_eq!(parsed.view.panes[0].annotations.segments.len(), 1);
    assert_eq!(parsed.view.panes[1].annotations.circles[0].radius_m, 30.0);
    assert!(parsed.view.panes[2].annotations.segments.is_empty());
}

#[test]
fn missing_coordinates_keep_defaults() {
    let parsed = parse_share("zoom=10");
    assert_eq!(parsed.view.zoom, 10);
    assert!((parsed.view.panes[3].center.lat - 42.72494).abs() < 1e-4);
}
