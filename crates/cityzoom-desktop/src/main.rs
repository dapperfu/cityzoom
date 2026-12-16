//! Purpose: Desktop City Zoom with egui maps, synced zoom, and share links.
//! Rationale: Tiles come from the same OpenStreetMap raster URLs as the previous web app.
//! Assumptions: The process can reach tile.openstreetmap.org and nominatim.openstreetmap.org.
//! Constraints: Native geolocation is not available, so the location button reports that.
//! Reference: plans/20261211_190358_rust-city-zoom.md

use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use cityzoom_core::{
    distance_m, latlon_from_world, random_pool_names, randomize, share_url, tile_index, tile_url,
    world_px, Annotations, Circle, LatLon, PaneCount, View, CLOSE_POINT_PX, MIN_CIRCLE_RADIUS_M,
    TILE_SIZE,
};
use eframe::egui::{
    self, Color32, ColorImage, Context, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle,
    TextureOptions, Vec2,
};

const USER_AGENT: &str = "CityZoom/0.1 (https://cityzoom.link; desktop)";
const STROKE: Color32 = Color32::from_rgb(0, 136, 255);

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1200.0, 800.0]),
        ..Default::default()
    };
    eframe::run_native(
        "City Zoom",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}

struct TileBytes {
    key: (u8, i32, i32),
    png: Option<Vec<u8>>,
}

struct Hit {
    pane: usize,
    label: String,
    at: LatLon,
}

enum Tool {
    Line,
    Circle,
}

struct Draw {
    pane: usize,
    tool: Tool,
    points: Vec<LatLon>,
    circle_center: Option<LatLon>,
}

struct App {
    view: View,
    status: String,
    search: [String; 4],
    draw: Option<Draw>,
    tiles: HashMap<(u8, i32, i32), TextureHandle>,
    loading: HashMap<(u8, i32, i32), ()>,
    tile_tx: Sender<TileBytes>,
    tile_rx: Receiver<TileBytes>,
    hit_tx: Sender<Result<Hit, String>>,
    hit_rx: Receiver<Result<Hit, String>>,
    dragging: Option<(usize, Pos2)>,
    sync_drag: bool,
    split: f32,
    pool: String,
    pools: Vec<String>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let (tile_tx, tile_rx) = mpsc::channel();
        let (hit_tx, hit_rx) = mpsc::channel();
        cc.egui_ctx.request_repaint();
        Self {
            view: cityzoom_core::default_view(),
            status: String::new(),
            search: Default::default(),
            draw: None,
            tiles: HashMap::new(),
            loading: HashMap::new(),
            tile_tx,
            tile_rx,
            hit_tx,
            hit_rx,
            dragging: None,
            sync_drag: false,
            split: 0.5,
            pool: "Michigan".to_string(),
            pools: random_pool_names(),
        }
    }

    fn set_zoom(&mut self, zoom: u8) {
        self.view.zoom = zoom.clamp(1, 19);
    }

    fn visible(&self) -> usize {
        self.view.count.get()
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        while let Ok(msg) = self.tile_rx.try_recv() {
            self.loading.remove(&msg.key);
            if let Some(png) = msg.png {
                if let Ok(img) = image::load_from_memory(&png) {
                    let rgba = img.to_rgba8();
                    let color = ColorImage::from_rgba_unmultiplied(
                        [rgba.width() as usize, rgba.height() as usize],
                        rgba.as_raw(),
                    );
                    let tex = ctx.load_texture(
                        format!("tile-{}-{}-{}", msg.key.0, msg.key.1, msg.key.2),
                        color,
                        TextureOptions::LINEAR,
                    );
                    self.tiles.insert(msg.key, tex);
                }
            }
        }
        if let Ok(hit) = self.hit_rx.try_recv() {
            match hit {
                Ok(hit) => {
                    if hit.pane < 4 {
                        self.view.panes[hit.pane].center = hit.at;
                        self.status = hit.label;
                    }
                }
                Err(err) => self.status = err,
            }
        }

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.on_escape();
        }

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("City Zoom");
                ui.label("Compare locations with synchronized zoom levels.");
                if ui.button("+").on_hover_text("Zoom in").clicked() {
                    self.set_zoom(self.view.zoom.saturating_add(1));
                }
                ui.add_space(12.0);
                if ui.button("−").on_hover_text("Zoom out").clicked() {
                    self.set_zoom(self.view.zoom.saturating_sub(1));
                }
                /*
                 * Purpose: Choose which randomize pool the next click uses.
                 * Rationale: The desktop header should offer the same pools as the web dropdown.
                 * Assumptions: The pool list starts with Michigan, and that is the stored default.
                 * Constraints: Changing the combo does not move the map. Randomize reads the selected name.
                 * Reference: plans/20261211_224638_randomize-pool-dropdown.md
                 */
                if ui.button("Randomize").clicked() {
                    let (next, name) = randomize(&self.view, &self.pool, rand_u64());
                    self.view.zoom = next.zoom;
                    for i in 0..4 {
                        self.view.panes[i].center = next.panes[i].center;
                    }
                    self.status = name;
                }
                egui::ComboBox::from_id_salt("random-pool")
                    .selected_text(&self.pool)
                    .show_ui(ui, |ui| {
                        for name in &self.pools {
                            ui.selectable_value(&mut self.pool, name.clone(), name);
                        }
                    })
                    .response
                    .on_hover_text("What is randomized");
                let two = self.view.count == PaneCount::Two;
                if ui.selectable_label(two, "2").clicked() {
                    self.view.count = PaneCount::Two;
                }
                if ui.selectable_label(!two, "4").clicked() {
                    self.view.count = PaneCount::Four;
                }
                ui.checkbox(&mut self.sync_drag, "Sync drag")
                    .on_hover_text("Dragging one map pans the others by the same amount.");
                if ui.button("Copy URL").clicked() {
                    let url = share_url(&self.view);
                    ui.ctx().copy_text(url);
                    self.status = "Copied".to_string();
                }
            });
            ui.label(share_url(&self.view));
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status);
                ui.hyperlink_to("OpenStreetMap", "https://www.openstreetmap.org/copyright");
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let rect = ui.max_rect();
            let n = self.visible();
            if n == 2 {
                self.paint_wipe(ui, ctx, rect);
            } else {
                let cols = 2;
                let rows = n / cols;
                let size = Vec2::new(rect.width() / cols as f32, rect.height() / rows as f32);
                for i in 0..n {
                    let col = i % cols;
                    let row = i / cols;
                    let pane_rect = Rect::from_min_size(
                        rect.min + Vec2::new(col as f32 * size.x, row as f32 * size.y),
                        size,
                    )
                    .shrink(6.0);
                    self.paint_pane(ui, ctx, i, pane_rect, pane_rect);
                }
            }
        });

        if self.loading.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        } else {
            ctx.request_repaint();
        }
    }
}

impl App {
    fn on_escape(&mut self) {
        let Some(draw) = self.draw.as_ref() else {
            return;
        };
        match draw.tool {
            Tool::Circle => self.draw = None,
            Tool::Line => {
                let pane = draw.pane;
                let points = draw.points.clone();
                self.commit_line(pane, points);
                self.draw = None;
            }
        }
    }

    fn commit_line(&mut self, pane: usize, points: Vec<LatLon>) {
        if points.len() < 2 {
            return;
        }
        self.view.panes[pane].annotations.segments.push(points);
    }

    /// Purpose: Show both two-up maps in one wide frame and reveal them with a vertical bar.
    /// Rationale: A before/after wipe keeps each map full-frame, and the bar only changes which side is visible.
    /// Assumptions: Pane 1 is left of the bar and pane 2 is right. The split starts at one half and is not part of the share URL.
    /// Constraints: Hit testing uses the visible slice. Tile drawing and clicks use the full frame.
    /// Reference: plans/20261215_200128_two-up-wipe.md
    fn paint_wipe(&mut self, ui: &mut egui::Ui, ctx: &Context, full: Rect) {
        let shown = self.split.clamp(0.0, 1.0);
        let x = full.left() + full.width() * shown;
        let left = Rect::from_min_max(full.min, Pos2::new(x, full.bottom()));
        let right = Rect::from_min_max(Pos2::new(x, full.top()), full.max);
        self.paint_pane(ui, ctx, 1, full, right);
        self.paint_pane(ui, ctx, 0, full, left);

        let bar_w = 16.0_f32.min(full.width().max(0.0));
        let max_left = full.right() - bar_w;
        let bar_left = (x - bar_w * 0.5).clamp(full.left(), max_left);
        let bar = Rect::from_min_size(
            Pos2::new(bar_left, full.top()),
            Vec2::new(bar_w, full.height()),
        );
        let response = ui
            .interact(bar, ui.id().with("wipe-bar"), Sense::click_and_drag())
            .on_hover_and_drag_cursor(egui::CursorIcon::ResizeHorizontal);
        if response.drag_started() || response.dragged() {
            if let Some(pos) = response.interact_pointer_pos() {
                let width = full.width().max(1.0);
                self.split = ((pos.x - full.left()) / width).clamp(0.0, 1.0);
            }
        }
        if response.double_clicked() {
            self.split = 0.5;
        }
        let painter = ui.painter();
        painter.vline(
            x.clamp(full.left(), full.right()),
            full.y_range(),
            Stroke::new(2.0_f32, Color32::WHITE),
        );
        let grip_x = if full.width() <= 16.0 {
            full.center().x
        } else {
            x.clamp(full.left() + 8.0, full.right() - 8.0)
        };
        let grip =
            Rect::from_center_size(Pos2::new(grip_x, full.center().y), Vec2::new(16.0, 36.0));
        painter.rect_filled(grip, 4.0, Color32::WHITE);
        painter.rect_stroke(
            grip,
            4.0,
            Stroke::new(2.0_f32, Color32::BLACK),
            StrokeKind::Inside,
        );
    }

    fn paint_pane(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &Context,
        index: usize,
        view_rect: Rect,
        hit_rect: Rect,
    ) {
        let zoom = self.view.zoom;
        let center = self.view.panes[index].center;
        let painter = ui.painter().with_clip_rect(hit_rect);
        painter.rect_filled(view_rect, 0.0, Color32::BLACK);
        self.draw_tiles(&painter, ctx, view_rect, center, zoom);

        let notes = self.view.panes[index].annotations.clone();
        draw_annotations(&painter, view_rect, center, zoom, &notes);
        if let Some(draw) = &self.draw {
            if draw.pane == index {
                draw_in_progress(&painter, view_rect, center, zoom, draw);
            }
        }

        if hit_rect.width() <= 1.0 || hit_rect.height() <= 1.0 {
            return;
        }
        let response = ui.interact(hit_rect, ui.id().with(index), Sense::click_and_drag());
        if response.hovered() {
            let scroll = ui.input(|i| i.raw_scroll_delta.y);
            if scroll.abs() > 0.0 {
                let next = if scroll > 0.0 {
                    zoom.saturating_add(1)
                } else {
                    zoom.saturating_sub(1)
                };
                self.set_zoom(next);
            }
        }
        if response.drag_started() && self.draw.is_none() {
            self.dragging = Some((
                index,
                response.interact_pointer_pos().unwrap_or(hit_rect.center()),
            ));
        }
        if response.dragged() && self.draw.is_none() {
            if let Some((pane, _)) = self.dragging {
                if pane == index {
                    let delta = response.drag_delta();
                    let first = if self.sync_drag { 0 } else { index };
                    let last = if self.sync_drag {
                        self.visible()
                    } else {
                        index + 1
                    };
                    for pane_index in first..last {
                        let pane_center = self.view.panes[pane_index].center;
                        let (cx, cy) = world_px(pane_center, zoom);
                        self.view.panes[pane_index].center = latlon_from_world(
                            cx - f64::from(delta.x),
                            cy - f64::from(delta.y),
                            zoom,
                        );
                    }
                }
            }
        }
        if response.drag_stopped() {
            self.dragging = None;
        }
        if response.clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                self.on_click(index, view_rect, pos, response.double_clicked());
            }
        }

        if hit_rect.width() < 48.0 {
            return;
        }
        let chrome = Rect::from_min_size(hit_rect.min, Vec2::new(hit_rect.width(), 28.0));
        let search_w = (hit_rect.width() - 320.0).clamp(40.0, 160.0);
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(chrome), |ui| {
            ui.shrink_clip_rect(hit_rect);
            ui.horizontal(|ui| {
                ui.label(format!("{}", index + 1));
                /*
                 * Purpose: Keep the map search field white when egui uses the dark theme.
                 * Rationale: The field sits on the light map toolbar, and the dark fill reads as a black bar.
                 * Assumptions: Typed text, the caret, and the selection stay dark enough to read on white.
                 */
                let search_text = Color32::from_rgb(34, 34, 34);
                let edit = ui
                    .scope(|ui| {
                        let edge = Stroke::new(1.0_f32, Color32::from_rgb(204, 204, 204));
                        ui.visuals_mut().widgets.inactive.bg_stroke = edge;
                        ui.visuals_mut().widgets.hovered.bg_stroke = edge;
                        ui.visuals_mut().text_cursor.stroke.color = search_text;
                        ui.visuals_mut().selection.bg_fill = Color32::from_rgb(144, 209, 255);
                        ui.visuals_mut().selection.stroke =
                            Stroke::new(1.0_f32, Color32::from_rgb(0, 83, 125));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.search[index])
                                .desired_width(search_w)
                                .background_color(Color32::WHITE)
                                .text_color(search_text),
                        )
                    })
                    .inner;
                if ui.button("Search").clicked()
                    || (edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                {
                    let q = self.search[index].clone();
                    let tx = self.hit_tx.clone();
                    thread::spawn(move || {
                        let _ = tx.send(search_nominatim(index, &q));
                    });
                }
                if ui.button("Location").clicked() {
                    self.status = "Could not get location".to_string();
                }
                let line_on = self
                    .draw
                    .as_ref()
                    .is_some_and(|d| d.pane == index && matches!(d.tool, Tool::Line));
                if ui.selectable_label(line_on, "Line").clicked() {
                    self.toggle_tool(index, Tool::Line);
                }
                let circle_on = self
                    .draw
                    .as_ref()
                    .is_some_and(|d| d.pane == index && matches!(d.tool, Tool::Circle));
                if ui.selectable_label(circle_on, "Circle").clicked() {
                    self.toggle_tool(index, Tool::Circle);
                }
                if ui.button("Clear").clicked() {
                    self.view.panes[index].annotations = Annotations::default();
                    if self.draw.as_ref().is_some_and(|d| d.pane == index) {
                        self.draw = None;
                    }
                }
            });
        });
    }

    fn toggle_tool(&mut self, pane: usize, tool: Tool) {
        let same = self.draw.as_ref().is_some_and(|d| {
            d.pane == pane && std::mem::discriminant(&d.tool) == std::mem::discriminant(&tool)
        });
        if same {
            if let Some(draw) = self.draw.take() {
                if matches!(draw.tool, Tool::Line) {
                    self.commit_line(pane, draw.points);
                }
            }
            return;
        }
        self.draw = Some(Draw {
            pane,
            tool,
            points: Vec::new(),
            circle_center: None,
        });
    }

    fn on_click(&mut self, index: usize, rect: Rect, pos: Pos2, double: bool) {
        let zoom = self.view.zoom;
        let center = self.view.panes[index].center;
        let ll = screen_to_ll(rect, center, zoom, pos);
        let Some(draw) = self.draw.as_mut() else {
            return;
        };
        if draw.pane != index {
            return;
        }
        match draw.tool {
            Tool::Circle => {
                if draw.circle_center.is_none() {
                    draw.circle_center = Some(ll);
                    return;
                }
                let origin = draw.circle_center.unwrap();
                let radius = distance_m(origin, ll).max(MIN_CIRCLE_RADIUS_M);
                self.view.panes[index].annotations.circles.push(Circle {
                    center: origin,
                    radius_m: radius,
                });
                self.draw = None;
            }
            Tool::Line => {
                if double {
                    let points = draw.points.clone();
                    self.draw = None;
                    self.commit_line(index, points);
                    return;
                }
                if draw.points.len() >= 2 {
                    let first = ll_to_pos(rect, center, zoom, draw.points[0]);
                    let dx = f64::from(pos.x - first.x);
                    let dy = f64::from(pos.y - first.y);
                    if dx * dx + dy * dy <= CLOSE_POINT_PX * CLOSE_POINT_PX {
                        draw.points.push(draw.points[0]);
                        let points = draw.points.clone();
                        self.draw = None;
                        self.commit_line(index, points);
                        return;
                    }
                }
                draw.points.push(ll);
            }
        }
    }

    fn draw_tiles(
        &mut self,
        painter: &egui::Painter,
        ctx: &Context,
        rect: Rect,
        center: LatLon,
        zoom: u8,
    ) {
        let (cx, cy) = world_px(center, zoom);
        let left = cx - f64::from(rect.width()) / 2.0;
        let top = cy - f64::from(rect.height()) / 2.0;
        let (x0, y0) = tile_index(left, top);
        let (x1, y1) = tile_index(
            cx + f64::from(rect.width()) / 2.0,
            cy + f64::from(rect.height()) / 2.0,
        );
        let n = 1_i32 << zoom;
        for ty in y0..=y1 {
            if ty < 0 || ty >= n {
                continue;
            }
            for tx in x0..=x1 {
                let key = (zoom, tx.rem_euclid(n), ty);
                let world_x = f64::from(tx) * TILE_SIZE;
                let world_y = f64::from(ty) * TILE_SIZE;
                let origin = Pos2::new(
                    rect.center().x + (world_x - cx) as f32,
                    rect.center().y + (world_y - cy) as f32,
                );
                let tile_rect = Rect::from_min_size(origin, Vec2::splat(TILE_SIZE as f32));
                if let Some(tex) = self.tiles.get(&key) {
                    painter.image(
                        tex.id(),
                        tile_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else if let std::collections::hash_map::Entry::Vacant(slot) =
                    self.loading.entry(key)
                {
                    slot.insert(());
                    let tx_ch = self.tile_tx.clone();
                    let url = tile_url(zoom, key.1, key.2);
                    thread::spawn(move || {
                        let png = fetch_bytes(&url);
                        let _ = tx_ch.send(TileBytes { key, png });
                    });
                    ctx.request_repaint();
                }
            }
        }
    }
}

fn draw_annotations(
    painter: &egui::Painter,
    rect: Rect,
    center: LatLon,
    zoom: u8,
    notes: &Annotations,
) {
    for seg in &notes.segments {
        stroke_line(painter, rect, center, zoom, seg, false);
        if is_closed(seg) {
            let pts: Vec<Pos2> = seg
                .iter()
                .map(|p| ll_to_pos(rect, center, zoom, *p))
                .collect();
            painter.add(egui::Shape::convex_polygon(
                pts,
                Color32::from_rgba_unmultiplied(0, 136, 255, 50),
                Stroke::NONE,
            ));
        }
    }
    for circle in &notes.circles {
        stroke_circle(painter, rect, center, zoom, circle);
    }
}

fn draw_in_progress(painter: &egui::Painter, rect: Rect, center: LatLon, zoom: u8, draw: &Draw) {
    if draw.points.len() >= 2 {
        stroke_line(painter, rect, center, zoom, &draw.points, true);
    }
    if let Some(origin) = draw.circle_center {
        let marker = ll_to_pos(rect, center, zoom, origin);
        painter.circle_filled(marker, 4.0, STROKE);
    }
}

fn stroke_line(
    painter: &egui::Painter,
    rect: Rect,
    center: LatLon,
    zoom: u8,
    seg: &[LatLon],
    dashed: bool,
) {
    let pts: Vec<Pos2> = seg
        .iter()
        .map(|p| ll_to_pos(rect, center, zoom, *p))
        .collect();
    painter.line(pts.clone(), Stroke::new(8.0_f32, Color32::WHITE));
    let _ = dashed;
    painter.line(pts, Stroke::new(4.0_f32, STROKE));
}

fn stroke_circle(painter: &egui::Painter, rect: Rect, center: LatLon, zoom: u8, circle: &Circle) {
    let c = ll_to_pos(rect, center, zoom, circle.center);
    let edge = LatLon {
        lat: circle.center.lat,
        lon: circle.center.lon + meters_to_lon(circle.radius_m, circle.center.lat),
    };
    let e = ll_to_pos(rect, center, zoom, edge);
    let r = (e.x - c.x).abs().max(1.0);
    painter.circle_stroke(c, r + 2.0, Stroke::new(4.0_f32, Color32::WHITE));
    painter.circle_stroke(c, r, Stroke::new(4.0_f32, STROKE));
    painter.circle_filled(c, r, Color32::from_rgba_unmultiplied(0, 136, 255, 40));
}

fn is_closed(seg: &[LatLon]) -> bool {
    if seg.len() < 4 {
        return false;
    }
    let a = seg[0];
    let b = seg[seg.len() - 1];
    (a.lat - b.lat).abs() < 1e-6 && (a.lon - b.lon).abs() < 1e-6
}

fn meters_to_lon(meters: f64, lat: f64) -> f64 {
    meters / (111_320.0 * lat.to_radians().cos().max(0.01))
}

fn ll_to_pos(rect: Rect, center: LatLon, zoom: u8, ll: LatLon) -> Pos2 {
    let (cx, cy) = world_px(center, zoom);
    let (x, y) = world_px(ll, zoom);
    Pos2::new(
        rect.center().x + (x - cx) as f32,
        rect.center().y + (y - cy) as f32,
    )
}

fn screen_to_ll(rect: Rect, center: LatLon, zoom: u8, pos: Pos2) -> LatLon {
    let (cx, cy) = world_px(center, zoom);
    latlon_from_world(
        cx + f64::from(pos.x - rect.center().x),
        cy + f64::from(pos.y - rect.center().y),
        zoom,
    )
}

fn fetch_bytes(url: &str) -> Option<Vec<u8>> {
    let response = ureq::get(url).set("User-Agent", USER_AGENT).call().ok()?;
    let mut buf = Vec::new();
    response.into_reader().read_to_end(&mut buf).ok()?;
    Some(buf)
}

fn search_nominatim(pane: usize, query: &str) -> Result<Hit, String> {
    if query.trim().is_empty() {
        return Err("Enter a place to search".to_string());
    }
    let url = format!(
        "https://nominatim.openstreetmap.org/search?format=jsonv2&limit=1&q={}",
        urlencoding_min(query)
    );
    let response = ureq::get(&url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|err| err.to_string())?;
    let json: serde_json::Value = response.into_json().map_err(|err| err.to_string())?;
    let first = json
        .as_array()
        .and_then(|a| a.first())
        .ok_or_else(|| "No results".to_string())?;
    let lat: f64 = first
        .get("lat")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| "No results".to_string())?;
    let lon: f64 = first
        .get("lon")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| "No results".to_string())?;
    let label = first
        .get("display_name")
        .and_then(|v| v.as_str())
        .unwrap_or("Result")
        .to_string();
    Ok(Hit {
        pane,
        label,
        at: LatLon { lat, lon },
    })
}

fn urlencoding_min(q: &str) -> String {
    let mut out = String::new();
    for b in q.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn rand_u64() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

use std::io::Read;
