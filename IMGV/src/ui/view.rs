//! Drawing of the viewer page (the state and actions live in ui.rs; other pages in pages.rs).

use super::*;

pub(super) fn visuals(dark: bool) -> egui::Visuals {
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    let (bg, raised, field, text) = if dark {
        (
            Color32::from_rgb(0x20, 0x20, 0x20),
            Color32::from_rgb(0x2c, 0x2c, 0x2c),
            Color32::from_rgb(0x1c, 0x1c, 0x1c),
            Color32::from_rgb(0xff, 0xff, 0xff),
        )
    } else {
        (
            Color32::from_rgb(0xf3, 0xf3, 0xf3),
            Color32::from_rgb(0xfb, 0xfb, 0xfb),
            Color32::from_rgb(0xff, 0xff, 0xff),
            Color32::from_rgb(0x1a, 0x1a, 0x1a),
        )
    };
    let accent = if dark { ACCENT_DARK } else { ACCENT_LIGHT };
    v.panel_fill = bg;
    v.window_fill = raised;
    v.extreme_bg_color = field;
    v.faint_bg_color = raised;
    v.override_text_color = Some(text);
    v.selection.bg_fill = accent;
    v.selection.stroke = Stroke::new(1.0, if dark { Color32::BLACK } else { Color32::WHITE });
    v.hyperlink_color = accent;
    v.window_corner_radius = CornerRadius::same(8);
    v.menu_corner_radius = CornerRadius::same(8);
    v.window_stroke = Stroke::new(
        1.0,
        if dark {
            Color32::from_rgb(0x3a, 0x3a, 0x3a)
        } else {
            Color32::from_rgb(0xe0, 0xe0, 0xe0)
        },
    );
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(4);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(
        1.0,
        if dark {
            Color32::from_rgb(0x33, 0x33, 0x33)
        } else {
            Color32::from_rgb(0xe5, 0xe5, 0xe5)
        },
    );
    v.widgets.inactive.weak_bg_fill = if dark {
        Color32::from_rgb(0x2d, 0x2d, 0x2d)
    } else {
        Color32::from_rgb(0xfd, 0xfd, 0xfd)
    };
    v.widgets.inactive.bg_fill = v.widgets.inactive.weak_bg_fill;
    v.widgets.hovered.weak_bg_fill = if dark {
        Color32::from_rgb(0x3d, 0x3d, 0x3d)
    } else {
        Color32::from_rgb(0xea, 0xea, 0xea)
    };
    v.widgets.hovered.bg_fill = v.widgets.hovered.weak_bg_fill;
    v.widgets.active.weak_bg_fill = if dark {
        Color32::from_rgb(0x33, 0x33, 0x33)
    } else {
        Color32::from_rgb(0xdd, 0xdd, 0xdd)
    };
    v.slider_trailing_fill = true;
    v
}

pub(super) fn color_image(img: &RgbaImage) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw())
}

pub(super) fn strip_unc(p: PathBuf) -> PathBuf {
    let s = p.display().to_string();
    match s.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC") => PathBuf::from(rest),
        _ => p,
    }
}

pub(super) fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub(super) fn stem(p: &Path) -> String {
    p.file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub(super) fn ext_or(p: &Path, d: &str) -> String {
    let e = p
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let e = if e == "jpeg" { "jpg".to_string() } else { e };
    if imaging::SAVE_FORMATS.contains(&e.as_str()) {
        e
    } else {
        d.to_string()
    }
}

/// A made-up landscape used when IMGV is started for a screenshot without a picture.
pub(super) fn demo_picture(i: u32, w: u32, h: u32) -> RgbaImage {
    let hue = i as f32 * 0.7;
    RgbaImage::from_fn(w, h, |x, y| {
        let (fx, fy) = (x as f32 / w as f32, y as f32 / h as f32);
        let ridge = 0.55 + 0.08 * (fx * 6.0 + hue).sin() + 0.05 * (fx * 15.0 + hue * 2.0).cos();
        let near = 0.75 + 0.05 * (fx * 4.0 - hue).sin();
        let sun =
            ((fx - 0.25 - (0.06 * i as f32) % 0.5).powi(2) + (fy - 0.28).powi(2) * 1.6).sqrt();
        let (r, g, b) = if fy > near {
            let k = (fy - near) * 2.0;
            (
                40.0 + 60.0 * k,
                90.0 + 40.0 * hue.sin().abs() - 30.0 * k,
                70.0 + 30.0 * k,
            )
        } else if fy > ridge {
            (70.0 + 30.0 * hue.cos(), 80.0 + 20.0 * fy, 110.0 + 30.0 * fy)
        } else if sun < 0.07 {
            (255.0, 236.0, 180.0)
        } else {
            let glow = (0.35 - sun).max(0.0) * 1.6;
            (
                90.0 + 120.0 * fy + 200.0 * glow,
                140.0 + 70.0 * fy + 120.0 * glow,
                210.0 + 30.0 * fy,
            )
        };
        image::Rgba([
            r.clamp(0.0, 255.0) as u8,
            g.clamp(0.0, 255.0) as u8,
            b.clamp(0.0, 255.0) as u8,
            255,
        ])
    })
}

/// zoomIn .33, zoomOut .33, panLeft .17, panRight .17 (slideshowNative.js)
pub(super) fn pick_motion(rng: &mut u64) -> u8 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 7;
    *rng ^= *rng << 17;
    let r = (*rng % 1000) as f32 / 1000.0;
    if r < 0.33 {
        0
    } else if r < 0.66 {
        1
    } else if r < 0.83 {
        2
    } else {
        3
    }
}

pub(super) fn fit_rect(area: Rect, w: f32, h: f32) -> Rect {
    let k = (area.width() / w).min(area.height() / h);
    Rect::from_center_size(area.center(), vec2(w * k, h * k))
}

/// Vertical wheel movement this frame in points (lines count as 50).
fn wheel_dy(i: &egui::InputState) -> f32 {
    i.raw
        .events
        .iter()
        .map(|e| match e {
            egui::Event::MouseWheel {
                unit,
                delta,
                modifiers,
                ..
            } if !modifiers.command => match unit {
                egui::MouseWheelUnit::Point => delta.y,
                egui::MouseWheelUnit::Line => delta.y * 50.0,
                egui::MouseWheelUnit::Page => delta.y * 500.0,
            },
            _ => 0.0,
        })
        .sum()
}

pub(super) fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(13.0).strong());
}

pub(super) fn accent_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let fill = ui.visuals().selection.bg_fill;
    let ink = if ui.visuals().dark_mode {
        Color32::BLACK
    } else {
        Color32::WHITE
    };
    ui.add(
        egui::Button::new(RichText::new(text).color(ink))
            .fill(fill)
            .min_size(vec2(120.0, 32.0)),
    )
}

// Previous / next, from Lightbox/NavigationControl.xbf and Photos' UI Automation tree:
/// width of the invisible repeat button at each edge (PreviousButton / NextButton frames)
const NAV_ZONE: f32 = 94.0;
/// show / hide storyboards 0:0:0.2, hide begins 0:0:0.5 after the pointer leaves
const NAV_FADE: f32 = 0.2;
const NAV_HIDE_AFTER: f64 = 0.5;
/// NavigationButtonScalePressed (float 0.875 in the compiled XAML)
const NAV_PRESSED_SCALE: f32 = 0.875;
/// hold-to-repeat timing (estimated: the repeat button's Delay / Interval were not found)
const NAV_REPEAT_DELAY: f64 = 0.4;
const NAV_REPEAT: f64 = 0.15;

/// Crossfade between pictures, in seconds (estimated: Photos' timing was not measured).
const FADE_S: f64 = 0.18;
/// How fast the shown zoom catches up with the target (1/s; ~95 % in 0.17 s).
const ZOOM_EASE: f32 = 18.0;
/// Wheel zoom per notch.
const WHEEL_STEP: f32 = 1.15;
/// Device pixels per image pixel from which magnification shows whole pixels.
const CRISP_FROM: f32 = 2.0;

/// Windows 11 slider as Photos draws it: a 4-px rounded track (accent before the thumb,
/// grey after) and a round thumb, a dark ring around an accent dot that grows on hover.
/// Linear from the lowest to the highest zoom, as Photos' (100 % sits near the left end).
pub(super) fn win_slider(ui: &mut egui::Ui, v: &mut f32, lo: f32, hi: f32, width: f32) -> egui::Response {
    let (rect, mut resp) = ui.allocate_exact_size(vec2(width, 24.0), Sense::click_and_drag());
    let span = (hi - lo).max(0.0001);
    let track = rect.shrink2(vec2(10.0, 0.0));
    if let Some(p) = resp.interact_pointer_pos() {
        if resp.is_pointer_button_down_on() {
            let t = ((p.x - track.left()) / track.width()).clamp(0.0, 1.0);
            let nv = lo + t * span;
            if (nv - *v).abs() > 0.01 {
                *v = nv;
                resp.mark_changed();
            }
        }
    }
    let t = ((*v - lo) / span).clamp(0.0, 1.0);
    let x = track.left() + t * track.width();
    let y = rect.center().y;
    let vis = ui.visuals();
    let accent = vis.selection.bg_fill;
    let enabled = ui.is_enabled();
    let rest = if vis.dark_mode {
        Color32::from_gray(0x9d)
    } else {
        Color32::from_gray(0x86)
    };
    let p = ui.painter();
    p.rect_filled(
        Rect::from_min_max(pos2(track.left(), y - 2.0), pos2(track.right(), y + 2.0)),
        2.0,
        rest,
    );
    p.rect_filled(
        Rect::from_min_max(pos2(track.left(), y - 2.0), pos2(x, y + 2.0)),
        2.0,
        if enabled { accent } else { rest },
    );
    let ring = if vis.dark_mode {
        Color32::from_gray(0x45)
    } else {
        Color32::WHITE
    };
    p.circle(
        pos2(x, y),
        10.0,
        ring,
        Stroke::new(
            1.0,
            if vis.dark_mode {
                Color32::from_gray(0x3a)
            } else {
                Color32::from_gray(0xd0)
            },
        ),
    );
    let hot = resp.hovered() || resp.dragged();
    let inner = if resp.is_pointer_button_down_on() {
        5.0
    } else if hot {
        7.0
    } else {
        6.0
    };
    let r = ui
        .ctx()
        .animate_value_with_time(resp.id.with("dot"), inner, 0.08);
    p.circle_filled(pos2(x, y), r, if enabled { accent } else { rest });
    resp
}

/// Save the next drawn frame as a PNG; `close` ends IMGV afterwards.
fn save_screenshot(ctx: &egui::Context, path: PathBuf, close: bool) {
    let c = ctx.clone();
    ctx.request_screenshot(move |img| {
        let [w, h] = img.size;
        let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
        if let Some(buf) = RgbaImage::from_raw(w as u32, h as u32, bytes) {
            if let Some(d) = path.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            if let Err(e) = buf.save(&path) {
                eprintln!("IMGV: screenshot failed: {e}");
            }
        }
        if close {
            c.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        c.request_repaint();
    });
}

/// The small down chevron of drop-down buttons (the icon font's ChevronDown when present).
fn chevron(p: &egui::Painter, c: Pos2, ink: Color32) {
    if icons::has_font() {
        icons::glyph_at(p, c, '\u{E70D}', 12.0, ink);
    } else {
        p.add(egui::Shape::line(
            vec![
                c + vec2(-4.0, -2.0),
                c + vec2(0.0, 2.0),
                c + vec2(4.0, -2.0),
            ],
            Stroke::new(1.0, ink),
        ));
    }
}

/// The thin divider between groups of the bottom bar.
fn vsep(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(13.0, 18.0), Sense::hover());
    let col = if ui.visuals().dark_mode {
        Color32::from_gray(0x3a)
    } else {
        Color32::from_gray(0xd6)
    };
    ui.painter()
        .line_segment([r.center_top(), r.center_bottom()], Stroke::new(1.0, col));
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}

pub(super) fn bar_fill(ctx: &egui::Context) -> Color32 {
    if ctx.global_style().visuals.dark_mode {
        Color32::from_rgb(0x27, 0x27, 0x27)
    } else {
        Color32::from_rgb(0xeb, 0xeb, 0xeb)
    }
}

/// Minimise, maximise/restore and close, drawn like a custom title bar:
/// 32-px round buttons 6 px apart with 16-unit line glyphs (1.5 px, round caps); on hover minimise and maximise
/// glow lighter than the bar, close turns red #ff5f57 with a dark glyph.
/// Right-to-left layout: close is allocated first.
pub(super) fn window_buttons(ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let h = ui.max_rect().height();
    let maxed = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let ink = ui.visuals().text_color();
    // the title bar's own fill; a light bar would not show a lighter glow, so there it darkens a little
    let bar = ui.visuals().panel_fill;
    let glow = if ui.visuals().dark_mode {
        lighter(bar, 0.35)
    } else {
        Color32::from_rgb(
            (bar.r() as f32 * 0.9) as u8,
            (bar.g() as f32 * 0.9) as u8,
            (bar.b() as f32 * 0.9) as u8,
        )
    };
    ui.add_space(8.0);
    for kind in 0..3 {
        let (slot, _) = ui.allocate_exact_size(vec2(32.0, h), Sense::hover());
        let rect = Rect::from_center_size(slot.center(), vec2(32.0, 32.0));
        let r = ui.interact(rect, egui::Id::unique(("imgv-window-button", kind)), Sense::click());
        let hot = r.hovered() || r.is_pointer_button_down_on();
        let (fill, col) = match (kind, hot) {
            (0, true) => (Color32::from_rgb(0xff, 0x5f, 0x57), Color32::from_rgb(0x1d, 0x1d, 0x1f)),
            (_, true) => (glow, ink),
            _ => (Color32::TRANSPARENT, ink),
        };
        ui.painter().circle_filled(rect.center(), 16.0, fill);
        let o = rect.center() - vec2(8.0, 8.0); // the glyphs are drawn in a 16 x 16 box, like the SVG paths they come from
        let st = Stroke::new(1.5, col);
        let at = |x: f32, y: f32| o + vec2(x, y);
        // an open stroke gets round caps (stroke-line-cap round); closed shapes are ONE path, so the
        // corners stay clean (separate segments with caps left bumps on every corner, user 2026-11-23)
        let open = |pts: Vec<Pos2>| {
            let (first, last) = (pts[0], pts[pts.len() - 1]);
            ui.painter().add(egui::Shape::line(pts, st));
            ui.painter().circle_filled(first, 0.75, col);
            ui.painter().circle_filled(last, 0.75, col);
        };
        let closed = |pts: Vec<Pos2>| {
            ui.painter().add(egui::Shape::closed_line(pts, st));
        };
        match kind {
            0 => {
                open(vec![at(4.0, 4.0), at(12.0, 12.0)]);
                open(vec![at(12.0, 4.0), at(4.0, 12.0)]);
            }
            1 if maxed => {
                // M3.5 5.5 H10.5 V12.5 H3.5 Z  M5.5 5.5 V3.5 H12.5 V10.5 H10.5
                closed(vec![at(3.5, 5.5), at(10.5, 5.5), at(10.5, 12.5), at(3.5, 12.5)]);
                open(vec![at(5.5, 5.5), at(5.5, 3.5), at(12.5, 3.5), at(12.5, 10.5), at(10.5, 10.5)]);
            }
            1 => closed(vec![at(3.5, 3.5), at(12.5, 3.5), at(12.5, 12.5), at(3.5, 12.5)]),
            _ => open(vec![at(3.0, 8.0), at(13.0, 8.0)]),
        }
        let tip = [
            "Close",
            if maxed { "Restore" } else { "Maximise" },
            "Minimise",
        ][kind];
        if r.on_hover_text(tip).clicked() {
            ctx.send_viewport_cmd(match kind {
                0 => egui::ViewportCommand::Close,
                1 => egui::ViewportCommand::Maximized(!maxed),
                _ => egui::ViewportCommand::Minimized(true),
            });
        }
        if kind < 2 {
            ui.add_space(6.0);
        }
    }
}

/// `c` moved `k` of the way to white: JavaFX's derive(c, k%) for the hover glow.
fn lighter(c: Color32, k: f32) -> Color32 {
    let up = |v: u8| (v as f32 + (255.0 - v as f32) * k).round() as u8;
    Color32::from_rgb(up(c.r()), up(c.g()), up(c.b()))
}

/// Without the system frame the window edges resize it.
fn edge_resize(ctx: &egui::Context, win: Rect) {
    if ctx.input(|i| {
        i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false)
    }) {
        return;
    }
    let Some(p) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let m = 5.0;
    let (l, r, t, b) = (
        p.x - win.left() < m,
        win.right() - p.x < m,
        p.y - win.top() < m,
        win.bottom() - p.y < m,
    );
    use egui::{CursorIcon as C, ResizeDirection as D};
    let dir = match (l, r, t, b) {
        (true, _, true, _) => Some((D::NorthWest, C::ResizeNorthWest)),
        (_, true, true, _) => Some((D::NorthEast, C::ResizeNorthEast)),
        (true, _, _, true) => Some((D::SouthWest, C::ResizeSouthWest)),
        (_, true, _, true) => Some((D::SouthEast, C::ResizeSouthEast)),
        (true, ..) => Some((D::West, C::ResizeWest)),
        (_, true, ..) => Some((D::East, C::ResizeEast)),
        (_, _, true, _) => Some((D::North, C::ResizeNorth)),
        (.., true) => Some((D::South, C::ResizeSouth)),
        _ => None,
    };
    if let Some((d, cursor)) = dir {
        ctx.set_cursor_icon(cursor);
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(d));
        }
    }
}

impl eframe::App for App {
    /// Test-only: feeds the pointer events IMGV_SHOT_SCRIPT queued (see script_action).
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        raw.events.append(&mut self.fake_input);
    }

    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &root.ctx().clone();
        self.ppp = ctx.pixels_per_point();
        self.now = ctx.input(|i| i.time);
        self.poll(ctx);
        self.watch(ctx);
        self.report_live();
        if self.applied_theme != Some(self.s.theme) {
            ctx.set_theme(match self.s.theme {
                Theme::Light => egui::ThemePreference::Light,
                Theme::Dark => egui::ThemePreference::Dark,
                Theme::System => egui::ThemePreference::System,
            });
            self.applied_theme = Some(self.s.theme);
        }
        if ctx.input(|i| i.pointer.delta() != Vec2::ZERO) {
            self.pointer_moved_at = ctx.input(|i| i.time);
        }
        self.drops(ctx);
        let title = match (&self.page, self.current()) {
            (Page::Settings, _) => "IMGV - Settings".to_string(),
            (_, Some(p)) => format!("IMGV - {}", file_name(p)),
            _ => "IMGV".to_string(),
        };
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
        match self.page {
            Page::Viewer => {
                self.keys(ctx);
                self.viewer(root);
            }
            Page::Settings => self.settings_page(root),
            Page::Slideshow => self.slideshow(root),
        }
        if self.page != Page::Slideshow {
            edge_resize(ctx, root.max_rect());
        }
        self.dialogs(ctx);
        self.draw_toast(ctx);
        self.screenshot(ctx);
    }
}

impl App {
    fn drops(&mut self, ctx: &egui::Context) {
        self.dropping = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        if let Some(p) = dropped.first() {
            if dropped.len() > 1 {
                self.toast(ctx, "Only one file or folder can be dropped at a time.");
            }
            if p.is_dir() || imaging::is_supported(p) {
                self.page = Page::Viewer;
                self.open(p);
            } else {
                self.toast(ctx, "No supported photos were found.");
            }
        }
    }

    fn screenshot(&mut self, ctx: &egui::Context) {
        let Some((path, frames, _)) = self.shot.as_mut() else {
            return;
        };
        *frames += 1;
        let (frame, path) = (*frames, path.clone());
        ctx.request_repaint();
        // test-only: IMGV_SHOT_SCRIPT="20:wheelin;50:next;80:info" plays actions at those frames and
        // IMGV_SHOT_EVERY=n also saves <name>-<frame>.png every n frames, to watch animations
        let script = std::env::var("IMGV_SHOT_SCRIPT").unwrap_or_default();
        for step in script.split(';') {
            if let Some((f, act)) = step.split_once(':') {
                if f.trim().parse::<u32>().ok() == Some(frame) {
                    self.script_action(act.trim());
                }
            }
        }
        let every = std::env::var("IMGV_SHOT_EVERY")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        let last = frame
            >= std::env::var("IMGV_SHOT_FRAMES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(120);
        if every > 0 && frame % every == 0 && !last {
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            save_screenshot(
                ctx,
                path.with_file_name(format!("{stem}-{frame:03}.png")),
                false,
            );
        }
        if last && !self.shot.as_ref().map(|s| s.2).unwrap_or(true) {
            if let Some((_, _, asked)) = self.shot.as_mut() {
                *asked = true;
            }
            save_screenshot(ctx, path, true);
        }
    }

    fn script_action(&mut self, act: &str) {
        let c = self.canvas_rect.center();
        match act {
            "zoomin" => self.zoom_step(true),
            "zoomout" => self.zoom_step(false),
            "wheelin" | "wheelout" => {
                let k = if act == "wheelin" {
                    WHEEL_STEP.powi(6)
                } else {
                    WHEEL_STEP.powi(-6)
                };
                self.zoom = Some(self.last_scale * k);
                self.zoom_anchor = Some(
                    c + vec2(
                        self.canvas_rect.width() * 0.2,
                        -self.canvas_rect.height() * 0.15,
                    ),
                );
            }
            "fit" => {
                self.zoom_anchor = None;
                self.zoom = Some(self.fit_scale);
            }
            "actual" => {
                self.zoom_anchor = None;
                self.zoom = Some(1.0 / self.ppp);
            }
            "max" => self.ctx_cmd(egui::ViewportCommand::Maximized(true)),
            "restore" => self.ctx_cmd(egui::ViewportCommand::Maximized(false)),
            a if a.contains('@') => {
                let (kind, xy) = a.split_once('@').unwrap();
                let mut it = xy.split(',').filter_map(|v| v.trim().parse::<f32>().ok());
                if let (Some(x), Some(y)) = (it.next(), it.next()) {
                    let pos = pos2(x, y);
                    self.fake_input.push(egui::Event::PointerMoved(pos));
                    // move@ / down@ / up@ / rdown@ / rup@: one step per script frame, like a real pointer
                    let button = if kind.starts_with('r') { egui::PointerButton::Secondary } else { egui::PointerButton::Primary };
                    if kind == "scroll" {
                        // scroll@x,y with the wheel turned by y points at the pointer position x,0
                        self.fake_input.pop();
                        self.fake_input.push(egui::Event::PointerMoved(pos2(x, 300.0)));
                        self.fake_input.push(egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, y), phase: egui::TouchPhase::Move, modifiers: Modifiers::NONE, source: egui::MouseWheelSource::Wheel });
                    } else if kind != "move" {
                        let pressed = kind.ends_with("down");
                        self.fake_input.push(egui::Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
                    }
                }
            }
            "hovernext" => self.nav_seen[1] = self.now + 2.0, // test only: as if the pointer stayed in the right strip
            "next" => self.step(1),
            "prev" => self.step(-1),
            "info" => self.info_open = !self.info_open,
            "film" => self.s.filmstrip = !self.s.filmstrip,
            _ => {}
        }
    }

    fn viewer(&mut self, root: &mut egui::Ui) {
        let ctx = &root.ctx().clone();
        if !self.fullscreen {
            // measured on the installed Photos: 48-px top bar, 32-px bottom bar
            let before = root.max_rect();
            let top = egui::Panel::top("cmd")
                .exact_size(48.0)
                .show_separator_line(false)
                .frame(egui::Frame::NONE.fill(ctx.global_style().visuals.panel_fill))
                .show(root, |ui| self.command_bar(ui));
            if std::env::var_os("IMGV_DEBUG_RECTS").is_some() {
                let vp = ctx.input(|i| {
                    (
                        i.viewport().inner_rect,
                        i.viewport().outer_rect,
                        i.viewport().maximized,
                    )
                });
                eprintln!(
                    "root {:?} top {:?} viewport {:?} content {:?}",
                    before,
                    top.response.rect,
                    vp,
                    ctx.content_rect()
                );
            }
            egui::Panel::bottom("bar")
                .exact_size(32.0)
                .show_separator_line(false)
                .frame(egui::Frame::NONE.fill(bar_fill(ctx)))
                .show(root, |ui| self.bottom_bar(ui));
            // both slide open and closed
            let mut film = self.s.filmstrip && self.files.len() > 1;
            egui::Panel::bottom("film")
                .exact_size(84.0)
                .resizable(false)
                .show_separator_line(false)
                .show_collapsible(root, &mut film, |ui| self.filmstrip(ui));
            let mut info = self.info_open && !self.files.is_empty();
            egui::Panel::right("info")
                .exact_size(340.0)
                .resizable(false)
                .frame(
                    egui::Frame::side_top_panel(&ctx.global_style())
                        .inner_margin(16.0)
                        .fill(ctx.global_style().visuals.window_fill),
                )
                .show_collapsible(root, &mut info, |ui| self.info_pane(ui));
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(ctx.global_style().visuals.panel_fill))
            .show(root, |ui| self.canvas(ui));
    }

    /// The window's own title bar (the system one is off, like Photos): drag to move,
    /// double-click to maximise, and the three window buttons on the right.
    pub(super) fn title_bar(
        ui: &mut egui::Ui,
        title: &str,
        left: impl FnOnce(&mut egui::Ui),
        right: impl FnOnce(&mut egui::Ui),
    ) {
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let drag = ui.interact(
            full,
            egui::Id::unique("title-drag"),
            Sense::click_and_drag(),
        );
        if drag.double_clicked() {
            let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
        } else if drag.drag_started_by(egui::PointerButton::Primary) {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        let mut lc = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_max(
                    full.min + vec2(4.0, 0.0),
                    pos2(full.center().x - 120.0, full.bottom()),
                ))
                .layout(Layout::left_to_right(Align::Center)),
        );
        left(&mut lc);
        let mut rc = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_max(
                    pos2(full.center().x + 120.0, full.top()),
                    full.max,
                ))
                .layout(Layout::right_to_left(Align::Center)),
        );
        rc.spacing_mut().item_spacing.x = 0.0;
        window_buttons(&mut rc);
        rc.add_space(12.0);
        rc.spacing_mut().item_spacing.x = 6.0;
        right(&mut rc);
        // the name goes in the room the buttons leave (it ran over them in a narrow window)
        let room = Rect::from_min_max(
            pos2(lc.min_rect().right() + 12.0, full.top()),
            pos2(rc.min_rect().left() - 12.0, full.bottom()),
        );
        title_text(ui, room, full.center().x, title);
    }

    fn command_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let has = !self.files.is_empty();
        let name = self
            .current()
            .map(|p| file_name(p))
            .unwrap_or_else(|| "IMGV".into());
        let real = self.real_current();
        let mut open_with: Option<bool> = None;
        Self::title_bar(
            ui,
            &name,
            |ui| {
                ui.add_enabled_ui(has && !self.demo, |ui| {
                    if icons::button_sized(ui, Icon::Rotate, "Rotate (Ctrl+R)", 40.0, false)
                        .clicked()
                    {
                        self.act_rotate(&ctx);
                    }
                    if icons::button_sized(ui, Icon::Delete, "Delete (Del)", 40.0, false).clicked()
                    {
                        self.act_delete(&ctx, true);
                    }
                    if icons::button_sized(ui, Icon::Print, "Print (Ctrl+P)", 40.0, false).clicked()
                    {
                        if let Some(p) = self.real_current() {
                            if let Err(e) = platform::print(&p) {
                                self.toast(&ctx, e);
                            }
                        }
                    }
                });
                ui.add_enabled_ui(has, |ui| {
                    if icons::button_sized(
                        ui,
                        Icon::Copy,
                        "Copy to Clipboard (Ctrl+C)",
                        40.0,
                        false,
                    )
                    .clicked()
                    {
                        self.act_copy(&ctx);
                    }
                });
                let r = icons::button_sized(ui, Icon::More, "See more actions", 40.0, false);
                egui::Popup::menu(&r).show(|ui| self.more_menu(ui));
            },
            |ui| {
                ui.add_enabled_ui(real.is_some(), |ui| {
                    // a narrow window folds "Open with" into "…", as Photos does
                    let r = if ui.ctx().content_rect().width() < 1100.0 {
                        icons::button_sized(ui, Icon::More, "Open with", 40.0, false)
                    } else {
                        let r = ui.add(
                            egui::Button::new(RichText::new("Open with      ").size(13.0))
                                .min_size(vec2(110.0, 34.0)),
                        );
                        let c = pos2(r.rect.right() - 18.0, r.rect.center().y);
                        let ink = if r.enabled() {
                            ui.visuals().text_color()
                        } else {
                            ui.visuals().weak_text_color()
                        };
                        chevron(ui.painter(), c, ink);
                        r
                    };
                    egui::Popup::menu(&r).show(|ui| {
                        ui.set_min_width(200.0);
                        if Self::menu_item(ui, Icon::Open, "Choose another app", "", true) {
                            open_with = Some(true);
                        }
                        let fm = if cfg!(windows) {
                            "File Explorer"
                        } else {
                            "File manager"
                        };
                        if Self::menu_item(ui, Icon::Folder, fm, "", true) {
                            open_with = Some(false);
                        }
                    });
                });
            },
        );
        if let (Some(choose), Some(p)) = (open_with, real) {
            let r = if choose {
                platform::open_with(&p)
            } else {
                platform::show_in_folder(&p)
            };
            if let Err(e) = r {
                self.toast(&ctx, e);
            }
        }
    }
    /// A menu row that runs when clicked (and closes the menu).
    fn menu_item(ui: &mut egui::Ui, icon: Icon, text: &str, shortcut: &str, enabled: bool) -> bool {
        let clicked = ui.add_enabled_ui(enabled, |ui| icons::menu_row(ui, Some(icon), text, shortcut, false)).inner.clicked();
        if clicked {
            ui.close();
        }
        clicked
    }

    fn set_wallpaper_now(&mut self, ctx: &egui::Context) {
        if let Some(p) = self.real_current() {
            match platform::set_wallpaper(&p) {
                Ok(()) => self.toast(ctx, "Set as background."),
                Err(e) => self.toast(ctx, e),
            }
        }
    }

    /// "Set as ›" with its submenu (Photos: lock screen, background, app tile; IMGV can do the background).
    fn set_as_row(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let r = ui.add_enabled_ui(self.real_current().is_some(), |ui| icons::menu_row(ui, Some(Icon::Picture), "Set as", "", true)).inner;
        let mut go = false;
        egui::containers::menu::SubMenu::new().show(ui, &r, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            go = Self::menu_item(ui, Icon::Picture, "Background", "", true);
        });
        if go {
            self.set_wallpaper_now(ctx);
        }
    }

    /// The "…" menu, as in Photos: Save as, Copy | Resize image, Set as › | Settings.
    fn more_menu(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.spacing_mut().item_spacing.y = 0.0;
        let r = self.real_current().is_some();
        if Self::menu_item(ui, Icon::Save, "Save as", "Ctrl+S", r) {
            self.act_save_as(&ctx);
        }
        if Self::menu_item(ui, Icon::Copy, "Copy", "Ctrl+C", !self.files.is_empty()) {
            self.act_copy(&ctx);
        }
        icons::menu_separator(ui);
        if Self::menu_item(ui, Icon::Resize, "Resize image", "", r) {
            self.open_resize();
        }
        self.set_as_row(ui, &ctx);
        icons::menu_separator(ui);
        if Self::menu_item(ui, Icon::Settings, "Settings", "", true) {
            self.page = Page::Settings;
        }
    }

    /// The right-click menu, as Photos' command-bar flyout: a strip of icon buttons (Copy,
    /// Delete, Print), then Save as, Open with ›, Copy as path | Resize image, Set as › |
    /// Show / Hide filmstrip, Slideshow.
    fn context_menu(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let real = self.real_current();
        let r = real.is_some();
        let mut close = false;
        ui.horizontal(|ui| {
            ui.set_width(icons::MENU_WIDTH);
            if icons::button_sized(ui, Icon::Copy, "Copy (Ctrl+C)", 40.0, false).clicked() {
                self.act_copy(&ctx);
                close = true;
            }
            ui.add_enabled_ui(r, |ui| {
                if icons::button_sized(ui, Icon::Delete, "Delete (Del)", 40.0, false).clicked() {
                    self.act_delete(&ctx, true);
                    close = true;
                }
                if icons::button_sized(ui, Icon::Print, "Print (Ctrl+P)", 40.0, false).clicked() {
                    if let Some(p) = &real {
                        if let Err(e) = platform::print(p) {
                            self.toast(&ctx, e);
                        }
                    }
                    close = true;
                }
            });
        });
        if close {
            ui.close();
            return;
        }
        icons::menu_separator(ui);
        if Self::menu_item(ui, Icon::Save, "Save as", "Ctrl+S", r) {
            self.act_save_as(&ctx);
        }
        let ow = ui.add_enabled_ui(r, |ui| icons::menu_row(ui, Some(Icon::Open), "Open with", "", true)).inner;
        let mut open_with = None;
        egui::containers::menu::SubMenu::new().show(ui, &ow, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let fm = if cfg!(windows) { "File Explorer" } else { "File manager" };
            if Self::menu_item(ui, Icon::Folder, fm, "", true) {
                open_with = Some(false);
            }
            if Self::menu_item(ui, Icon::Open, "Choose another app", "", true) {
                open_with = Some(true);
            }
        });
        if let (Some(choose), Some(p)) = (open_with, &real) {
            let res = if choose { platform::open_with(p) } else { platform::show_in_folder(p) };
            if let Err(e) = res {
                self.toast(&ctx, e);
            }
        }
        if Self::menu_item(ui, Icon::Copy, "Copy as path", "Ctrl+Shift+C", r) {
            self.act_copy_path(&ctx);
        }
        icons::menu_separator(ui);
        if Self::menu_item(ui, Icon::Resize, "Resize image", "", r) {
            self.open_resize();
        }
        self.set_as_row(ui, &ctx);
        icons::menu_separator(ui);
        let film = if self.s.filmstrip { "Hide Filmstrip" } else { "Show Filmstrip" };
        if Self::menu_item(ui, Icon::Filmstrip, film, "F", true) {
            self.s.filmstrip = !self.s.filmstrip;
            self.save_settings(&ctx);
        }
        if Self::menu_item(ui, Icon::Slideshow, "Slideshow", "F5", !self.files.is_empty()) {
            self.start_slideshow(&ctx);
        }
    }

    pub(super) fn open_resize(&mut self) {
        let Some(img) = self.current().and_then(|p| self.images.get(p)) else {
            return;
        };
        let fmt = self
            .current()
            .map(|p| ext_or(p, "jpg"))
            .unwrap_or_else(|| "jpg".into());
        self.dialog = Some(Dialog::Resize(ResizeDlg {
            percent: false,
            w: img.width().to_string(),
            h: img.height().to_string(),
            format: imaging::SAVE_FORMATS
                .iter()
                .position(|f| *f == fmt)
                .unwrap_or(0),
            quality: self.s.jpeg_quality,
            error: None,
        }));
    }

    fn bottom_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let weak = ui.visuals().weak_text_color();
        let mut lc = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_max(
                    full.min + vec2(6.0, 0.0),
                    pos2(full.center().x - 40.0, full.bottom()),
                ))
                .layout(Layout::left_to_right(Align::Center)),
        );
        let tip = if self.s.filmstrip {
            "Hide Filmstrip (F)"
        } else {
            "Show Filmstrip (F)"
        };
        if icons::button_sized(&mut lc, Icon::Filmstrip, tip, 30.0, self.s.filmstrip).clicked() {
            self.s.filmstrip = !self.s.filmstrip;
            self.save_settings(&ctx);
        }
        lc.add_enabled_ui(!self.files.is_empty(), |ui| {
            if icons::button_sized(ui, Icon::Slideshow, "Slideshow (F5)", 30.0, false).clicked() {
                self.start_slideshow(&ctx);
            }
        });
        if let Some(p) = self.current().cloned() {
            lc.add_space(12.0); // Photos has no divider before the format
            lc.label(
                RichText::new(
                    p.extension()
                        .map(|e| e.to_string_lossy().to_uppercase())
                        .unwrap_or_default(),
                )
                .size(12.0)
                .color(weak),
            );
            if let Some(img) = self.images.get(&p) {
                vsep(&mut lc);
                let (r, _) = lc.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                icons::paint(lc.painter(), r, Icon::Dimensions, weak);
                lc.label(
                    RichText::new(format!("{} x {}", img.width(), img.height()))
                        .size(12.0)
                        .color(weak),
                );
            }
            if self
                .file_size
                .as_ref()
                .map(|(q, _)| q != &p)
                .unwrap_or(true)
            {
                self.file_size = Some((
                    p.clone(),
                    std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0),
                ));
            }
            let size = self.file_size.as_ref().map(|(_, s)| *s).unwrap_or(0);
            if size > 0 {
                vsep(&mut lc);
                let (r, _) = lc.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                icons::paint(lc.painter(), r, Icon::Save, weak);
                lc.label(
                    RichText::new(imaging::human_size(size))
                        .size(12.0)
                        .color(weak),
                );
            }
        }
        // file info in the middle, like the original
        let mut cc = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_center_size(
                    full.center(),
                    vec2(32.0, full.height()),
                ))
                .layout(Layout::left_to_right(Align::Center)),
        );
        cc.add_enabled_ui(!self.files.is_empty(), |ui| {
            if icons::button_sized(
                ui,
                Icon::Info,
                "File info (Alt+Enter)",
                30.0,
                self.info_open,
            )
            .clicked()
            {
                self.info_open = !self.info_open;
            }
        });
        let mut rc = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_min_max(
                    pos2(full.center().x + 40.0, full.top()),
                    full.max - vec2(6.0, 0.0),
                ))
                .layout(Layout::right_to_left(Align::Center)),
        );
        if icons::button_sized(&mut rc, Icon::Fullscreen, "Fullscreen (F11)", 30.0, false).clicked()
        {
            self.act_fullscreen(&ctx, true);
        }
        vsep(&mut rc);
        let loaded = self
            .current()
            .map(|p| self.images.contains_key(p))
            .unwrap_or(false);
        rc.add_enabled_ui(loaded, |ui| self.zoom_widget(ui));
    }

    /// Right-to-left: zoom in, slider, zoom out, percentage, fit (Photos' order read left to right).
    fn zoom_widget(&mut self, ui: &mut egui::Ui) {
        let ppp = self.ppp;
        let pct = self.percent(ppp);
        let fit = self.fit_scale * ppp * 100.0;
        let max = imaging::ZOOM_MAX_PERCENT.max(fit);
        ui.add_enabled_ui(pct < max - 0.5, |ui| {
            if icons::button_sized(ui, Icon::ZoomIn, "Zoom in (Ctrl+Plus key)", 30.0, false)
                .clicked()
            {
                self.zoom_step(true);
            }
        });
        let mut v = pct.max(imaging::ZOOM_MIN_PERCENT);
        let lo = imaging::ZOOM_MIN_PERCENT.max(fit.min(10.0));
        let r = win_slider(ui, &mut v, lo, max, 130.0).on_hover_text(format!("{:.0}%", v));
        if r.changed() {
            self.set_percent(v);
        }
        ui.add_enabled_ui(pct > imaging::ZOOM_MIN_PERCENT + 0.5, |ui| {
            if icons::button_sized(ui, Icon::ZoomOut, "Zoom out (Ctrl+Minus key)", 30.0, false)
                .clicked()
            {
                self.zoom_step(false);
            }
        });
        ui.add_space(6.0);
        // a filled box with the percentage and a thin chevron, like Photos' zoom box
        let (br, r) = ui.allocate_exact_size(vec2(78.0, 26.0), Sense::click());
        let v = ui.visuals();
        let fill = if r.hovered() {
            v.widgets.hovered.weak_bg_fill
        } else {
            v.widgets.inactive.weak_bg_fill
        };
        ui.painter().rect_filled(br, 4.0, fill);
        ui.painter().text(
            br.left_center() + vec2(12.0, 0.0),
            Align2::LEFT_CENTER,
            format!("{:.0}%", pct),
            FontId::proportional(12.0),
            v.text_color(),
        );
        chevron(
            ui.painter(),
            pos2(br.right() - 16.0, br.center().y),
            v.text_color(),
        );
        let r = r.on_hover_text("Zoom level");
        egui::Popup::menu(&r).show(|ui| {
            for s in imaging::ZOOM_STEPS.iter().rev() {
                if ui
                    .selectable_label((pct - s).abs() < 0.5, format!("{s:.0}%"))
                    .clicked()
                {
                    self.set_percent(*s);
                }
            }
        });
        let fitted = (self.last_scale - self.fit_scale).abs() < 1e-4;
        let (icon, tip) = if fitted {
            (Icon::Actual, "Zoom to actual size (Ctrl+1)")
        } else {
            (Icon::Fit, "Zoom to fit (Ctrl+0)")
        };
        if icons::button_sized(ui, icon, tip, 30.0, false).clicked() {
            if fitted {
                self.zoom = Some(1.0 / ppp);
            } else {
                self.zoom = Some(self.fit_scale);
                self.pan = Vec2::ZERO;
            }
        }
    }

    fn filmstrip(&mut self, ui: &mut egui::Ui) {
        let mut clicked = None;
        let scroll_now = std::mem::take(&mut self.scroll_film);
        egui::ScrollArea::horizontal()
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(
                        (ui.available_width() / 2.0 - self.files.len() as f32 * 43.0).max(8.0),
                    );
                    for i in 0..self.files.len() {
                        let (rect, resp) = ui.allocate_exact_size(vec2(80.0, 64.0), Sense::click());
                        let p = self.files[i].clone();
                        if ui.is_rect_visible(rect) {
                            let cell = rect.shrink(4.0);
                            match self.thumbs.get(&p) {
                                Some(Some(t)) => {
                                    // crop to fill the cell, like the original's items
                                    let [tw, th] = t.size();
                                    let s =
                                        (cell.width() / tw as f32).max(cell.height() / th as f32);
                                    let uv = Rect::from_center_size(
                                        pos2(0.5, 0.5),
                                        vec2(
                                            (cell.width() / s / tw as f32).min(1.0),
                                            (cell.height() / s / th as f32).min(1.0),
                                        ),
                                    );
                                    let shape =
                                        egui::epaint::RectShape::filled(cell, 4.0, Color32::WHITE)
                                            .with_texture(t.id(), uv);
                                    ui.painter().add(shape);
                                }
                                Some(None) => {
                                    ui.painter().rect_filled(
                                        cell,
                                        4.0,
                                        ui.visuals().faint_bg_color,
                                    );
                                }
                                None => {
                                    ui.painter().rect_filled(
                                        cell,
                                        4.0,
                                        ui.visuals().faint_bg_color,
                                    );
                                    if !self.demo {
                                        self.thumbs.insert(p.clone(), None);
                                        let _ = self.loader.thumb.send(p.clone());
                                    }
                                }
                            }
                            if i == self.idx {
                                ui.painter().rect_stroke(
                                    rect.shrink(1.5),
                                    6.0,
                                    Stroke::new(2.5, ui.visuals().selection.bg_fill),
                                    egui::StrokeKind::Middle,
                                );
                            } else if resp.hovered() {
                                ui.painter().rect_stroke(
                                    rect.shrink(3.0),
                                    5.0,
                                    Stroke::new(1.0, ui.visuals().weak_text_color()),
                                    egui::StrokeKind::Middle,
                                );
                            }
                        }
                        if i == self.idx && scroll_now {
                            resp.scroll_to_me(Some(Align::Center));
                        }
                        if resp.on_hover_text(file_name(&p)).clicked() {
                            clicked = Some(i);
                        }
                    }
                    ui.add_space(8.0);
                });
            });
        if let Some(i) = clicked {
            self.show_index(i);
            self.scroll_film = false;
        }
    }

    /// Magnified SVG: the part on screen (and a margin) is drawn again at the zoom on a worker and
    /// laid over the picture, so lines stay sharp at any zoom. Asked again once the zoom settles.
    #[allow(clippy::too_many_arguments)]
    fn sharp_svg(&mut self, painter: &egui::Painter, path: &Path, img_rect: Rect, view: Rect, scale: f32, settled: bool, alpha: f32) {
        let dev = scale * self.ppp; // device pixels per SVG pixel
        if dev <= 1.0 {
            return; // the picture itself is sharp enough
        }
        if let Some((j, tex)) = &self.svg_part {
            if j.path == path {
                let r = Rect::from_min_size(
                    img_rect.min + vec2(j.part[0], j.part[1]) * scale,
                    vec2(j.part[2], j.part[3]) * scale,
                );
                let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                painter.image(tex.id(), r, uv, Color32::WHITE.gamma_multiply(alpha));
            }
        }
        let vis = img_rect.intersect(view);
        if !settled || vis.width() <= 0.0 || vis.height() <= 0.0 {
            return;
        }
        let in_svg = |r: Rect| {
            [
                (r.min.x - img_rect.min.x) / scale,
                (r.min.y - img_rect.min.y) / scale,
                r.width() / scale,
                r.height() / scale,
            ]
        };
        let seen = in_svg(vis);
        let covers = |j: &SvgPart| {
            j.path == path
                && (j.scale / dev - 1.0).abs() < 0.01
                && j.part[0] <= seen[0] + 0.5
                && j.part[1] <= seen[1] + 0.5
                && j.part[0] + j.part[2] >= seen[0] + seen[2] - 0.5
                && j.part[1] + j.part[3] >= seen[1] + seen[3] - 0.5
        };
        if self.svg_part.as_ref().is_some_and(|(j, _)| covers(j)) || self.svg_asked.as_ref().is_some_and(covers) {
            return;
        }
        // a quarter of the view more on each side, so a little panning needs no new drawing
        let want = vis.expand2(vis.size() * 0.25).intersect(img_rect);
        let job = SvgPart {
            path: path.to_path_buf(),
            part: in_svg(want),
            scale: dev,
        };
        self.svg_asked = Some(job.clone());
        let _ = self.loader.svg.send(job);
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let rect = ui.max_rect();
        self.canvas_rect = rect;
        let resp = ui.allocate_rect(rect, Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        let ppp = self.ppp;
        let Some(path) = self.current().cloned() else {
            self.empty_state(ui, rect);
            return;
        };
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        // the outgoing picture fades out while the new one fades in
        let fade_t = self
            .fade_from
            .as_ref()
            .map(|(_, _, at)| ((self.now - at) / FADE_S) as f32)
            .unwrap_or(1.0);
        if let Some((t, r, _)) = &self.fade_from {
            if fade_t < 1.0 {
                painter.image(
                    t.id(),
                    *r,
                    uv,
                    Color32::WHITE.gamma_multiply(1.0 - ease(fade_t)),
                );
                ctx.request_repaint();
            }
        }
        if fade_t >= 1.0 {
            self.fade_from = None;
        }
        let dims = self
            .images
            .get(&path)
            .map(|i| (i.width() as f32, i.height() as f32));
        if let Some((iw, ih)) = dims {
            let fit = (rect.width() / iw).min(rect.height() / ih);
            self.fit_scale = fit;
            let actual = 1.0 / ppp;
            let default = if self.s.small_media == SmallMedia::ActualSize
                && iw * actual <= rect.width()
                && ih * actual <= rect.height()
            {
                actual
            } else {
                fit
            };
            let max = (imaging::ZOOM_MAX_PERCENT / 100.0 / ppp).max(fit);
            let min = imaging::ZOOM_MIN_PERCENT / 100.0 / ppp;
            let mut target = self.zoom.unwrap_or(default);
            if resp.hovered() {
                let (zd, dy, ptr) =
                    ctx.input(|i| (i.zoom_delta(), wheel_dy(i), i.pointer.hover_pos()));
                let mut factor = 1.0;
                if zd != 1.0 {
                    factor = zd; // Ctrl + wheel or pinch always zooms
                } else if dy != 0.0 {
                    match self.s.wheel {
                        Wheel::Zoom => factor = WHEEL_STEP.powf(dy / 50.0),
                        Wheel::Navigate => {
                            self.wheel_acc += dy;
                            if self.wheel_acc.abs() >= 40.0 {
                                let d = if self.wheel_acc > 0.0 { -1 } else { 1 };
                                self.wheel_acc = 0.0;
                                self.step(d);
                            }
                        }
                    }
                }
                if factor != 1.0 {
                    target = (target * factor).clamp(min, max);
                    self.zoom = Some(target);
                    self.zoom_anchor = ptr;
                }
            }
            if resp.dragged() {
                self.pan += resp.drag_delta();
            }
            if resp.double_clicked() {
                let fitted = (self.last_scale - fit).abs() < 1e-3;
                target = if fitted { actual } else { fit };
                self.zoom = Some(target);
                self.zoom_anchor = if fitted {
                    resp.interact_pointer_pos()
                } else {
                    None
                };
            }
            // ease the shown scale towards the target, keeping the anchor point still
            let shown = self.shown.unwrap_or(target);
            let dt = ctx.input(|i| i.stable_dt).min(0.05);
            let k = 1.0 - (-dt * ZOOM_EASE).exp();
            let mut next = (shown.ln() + (target.ln() - shown.ln()) * k).exp();
            if (next / target - 1.0).abs() < 0.002 {
                next = target;
            } else {
                ctx.request_repaint();
            }
            let anchor = self.zoom_anchor.unwrap_or(rect.center());
            self.pan =
                anchor - rect.center() - (anchor - rect.center() - self.pan) * (next / shown);
            if next == target {
                self.zoom_anchor = None;
            }
            self.shown = Some(next);
            let scale = next;
            let size = vec2(iw, ih) * scale;
            let lim = ((size - rect.size()) / 2.0).max(Vec2::ZERO);
            self.pan = self.pan.clamp(-lim, lim);
            self.last_scale = scale;
            let mut img_rect = Rect::from_center_size(rect.center() + self.pan, size);
            if (scale - actual).abs() < 1e-4 {
                // whole device pixels at 1:1 so it stays crisp
                let snap = |v: f32| (v * ppp).round() / ppp;
                img_rect = Rect::from_min_size(
                    pos2(snap(img_rect.min.x), snap(img_rect.min.y)),
                    img_rect.size(),
                );
            }
            // magnified 2x or more: whole image pixels, as Photos shows pixel art
            // (an SVG is vector art: never blocky)
            let svg = imaging::is_svg(&path);
            let crisp = scale * ppp >= CRISP_FROM && !svg;
            if let Some(tex) = self.texture(&ctx, &path, crisp) {
                let alpha = if self.fade_from.is_some() {
                    ease(fade_t)
                } else {
                    1.0
                };
                painter.image(tex.id(), img_rect, uv, Color32::WHITE.gamma_multiply(alpha));
                self.last_img = Some((tex, img_rect));
                if svg {
                    self.sharp_svg(&painter, &path, img_rect, rect, scale, next == target, alpha);
                }
            }
            if (size.x > rect.width() + 0.5 || size.y > rect.height() + 0.5) && resp.hovered() {
                ctx.set_cursor_icon(if resp.dragged() {
                    egui::CursorIcon::Grabbing
                } else {
                    egui::CursorIcon::Grab
                });
            }
        } else if let Some(e) = self.errors.get(&path) {
            painter.text(
                rect.center() - vec2(0.0, 12.0),
                Align2::CENTER_CENTER,
                "Sorry, IMGV can't open this file",
                FontId::proportional(18.0),
                ui.visuals().text_color(),
            );
            painter.text(
                rect.center() + vec2(0.0, 16.0),
                Align2::CENTER_CENTER,
                e.chars().take(140).collect::<String>(),
                FontId::proportional(12.0),
                ui.visuals().weak_text_color(),
            );
        } else {
            let t = ctx.input(|i| i.time) as f32;
            for k in 0..8 {
                let a = t * 4.0 + k as f32 * std::f32::consts::TAU / 8.0;
                painter.circle_filled(
                    rect.center() + vec2(a.cos(), a.sin()) * 14.0,
                    2.5,
                    ui.visuals()
                        .text_color()
                        .gamma_multiply(0.2 + k as f32 / 10.0),
                );
            }
            ctx.request_repaint();
        }
        let hover = ui.rect_contains_pointer(rect);
        if self.files.len() > 1 {
            self.nav_buttons(ui, &painter, rect);
        }
        if self.fullscreen {
            let br = Rect::from_min_size(rect.right_top() + vec2(-52.0, 12.0), vec2(40.0, 40.0));
            let r = ui.interact(br, ui.scope_id().with("exitfs"), Sense::click());
            if hover {
                painter.rect_filled(
                    br,
                    6.0,
                    ui.visuals()
                        .window_fill
                        .gamma_multiply(if r.hovered() { 1.0 } else { 0.8 }),
                );
                icons::paint(
                    &painter,
                    br.shrink(11.0),
                    Icon::ExitFullscreen,
                    ui.visuals().text_color(),
                );
            }
            if r.on_hover_text("Exit full screen (F11)").clicked() {
                self.act_fullscreen(&ctx, false);
            }
        }
        if self.dropping {
            painter.rect_filled(
                rect.shrink(12.0),
                12.0,
                ui.visuals().selection.bg_fill.gamma_multiply(0.15),
            );
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Drop to open",
                FontId::proportional(22.0),
                ui.visuals().text_color(),
            );
        }
        resp.context_menu(|ui| self.context_menu(ui));
    }

    /// Previous / next as Photos does them (Lightbox/NavigationControl.xbf): each is a
    /// repeat button covering a 94-px strip the full height of the picture area; only its
    /// 20×48 tab shows, fading in when the pointer enters the strip and out 0.5 s after it
    /// leaves; pressing shrinks the tab to 0.875 and steps at once, holding keeps stepping.
    fn nav_buttons(&mut self, ui: &mut egui::Ui, painter: &egui::Painter, rect: Rect) {
        let ctx = ui.ctx().clone();
        let now = self.now;
        let ptr = ctx.input(|i| i.pointer.hover_pos());
        let dark = ui.visuals().dark_mode;
        for (k, d) in [(0usize, -1isize), (1, 1)] {
            let i = self.idx as isize + d;
            if i < 0 || i >= self.files.len() as isize {
                continue;
            }
            let zone = if d < 0 {
                Rect::from_min_size(rect.min, vec2(NAV_ZONE, rect.height()))
            } else {
                Rect::from_min_size(pos2(rect.right() - NAV_ZONE, rect.top()), vec2(NAV_ZONE, rect.height()))
            };
            if ptr.map(|p| zone.contains(p)).unwrap_or(false) {
                self.nav_seen[k] = now;
            }
            let shown = now - self.nav_seen[k] < NAV_HIDE_AFTER;
            let alpha = ctx.animate_bool_with_time(ui.scope_id().with(("navfade", d)), shown, NAV_FADE);
            if shown || alpha > 0.0 {
                ctx.request_repaint();
            }
            if alpha <= 0.0 {
                continue;
            }
            let r = ui.interact(zone, ui.scope_id().with(("nav", d)), Sense::click());
            let pressed = r.is_pointer_button_down_on();
            if pressed {
                // a repeat button acts on press, then again while it is held
                match self.nav_hold {
                    Some((hd, at)) if hd == d => {
                        if now >= at {
                            self.nav_hold = Some((d, now + NAV_REPEAT));
                            self.step(d);
                        }
                    }
                    _ => {
                        self.nav_hold = Some((d, now + NAV_REPEAT_DELAY));
                        self.step(d);
                    }
                }
            } else if self.nav_hold.map(|h| h.0) == Some(d) {
                self.nav_hold = None;
            }
            let scale = ctx.animate_value_with_time(ui.scope_id().with(("navscale", d)), if pressed { NAV_PRESSED_SCALE } else { 1.0 }, 0.08);
            let cx = if d < 0 { rect.left() + 4.0 + 10.0 } else { rect.right() - 4.0 - 10.0 };
            let tab = Rect::from_center_size(pos2(cx, rect.center().y), vec2(20.0, 48.0) * scale);
            let hot = r.hovered();
            let fill = match (dark, pressed, hot) {
                (true, true, _) => Color32::from_rgb(0x33, 0x33, 0x33),
                (true, _, true) => Color32::from_rgb(0x3a, 0x3a, 0x3a),
                (true, ..) => Color32::from_rgb(0x2c, 0x2c, 0x2c),
                (false, true, _) => Color32::from_rgb(0xe0, 0xe0, 0xe0),
                (false, _, true) => Color32::from_rgb(0xea, 0xea, 0xea),
                (false, ..) => Color32::from_rgb(0xf3, 0xf3, 0xf3),
            };
            let edge = if dark { Color32::from_white_alpha(18) } else { Color32::from_black_alpha(16) };
            painter.rect(tab, 4.0 * scale, fill.gamma_multiply(alpha), Stroke::new(1.0, edge.gamma_multiply(alpha)), egui::StrokeKind::Inside);
            let ink = match (dark, hot) {
                (true, true) => Color32::WHITE,
                (true, false) => Color32::from_gray(0x9f),
                (false, true) => Color32::from_gray(0x1a),
                (false, false) => Color32::from_gray(0x60),
            };
            let (c, s, k2) = (tab.center(), d as f32, scale);
            let tri = vec![c + vec2(4.0 * s * k2, 0.0), c + vec2(-3.0 * s * k2, -6.0 * k2), c + vec2(-3.0 * s * k2, 6.0 * k2)];
            painter.add(egui::Shape::convex_polygon(tri, ink.gamma_multiply(alpha), Stroke::NONE));
            r.on_hover_text(if d < 0 { "Previous (Left Arrow)" } else { "Next (Right Arrow)" });
        }
    }

    fn empty_state(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(Rect::from_center_size(rect.center(), vec2(360.0, 200.0)))
                .layout(Layout::top_down(Align::Center)),
        );
        let top = child.max_rect().center_top();
        icons::paint(
            child.painter(),
            Rect::from_center_size(top + vec2(0.0, 26.0), vec2(48.0, 48.0)),
            Icon::Open,
            child.visuals().weak_text_color(),
        );
        child.add_space(64.0);
        child.label(RichText::new("Open a photo to get started").size(18.0));
        child.label(RichText::new("or drop a picture or folder here").weak());
        child.add_space(10.0);
        if accent_button(&mut child, "Open…").clicked() {
            self.act_open_dialog();
        }
        if self.dropping {
            ui.painter().rect_filled(
                rect.shrink(12.0),
                12.0,
                ui.visuals().selection.bg_fill.gamma_multiply(0.15),
            );
        }
    }
}

/// The window title in `room`, centred on `centre` when it fits. Too long, it is cut like a browser tab name (person's
/// request 2026-12-14, "có fade thay vì ..."): the head is clipped and fades out over its last 40 px, and the end of the
/// name (last 8 characters of the stem + the extension, e.g. "_page_6.png") always shows after it.
fn title_text(ui: &egui::Ui, room: Rect, centre: f32, title: &str) {
    if room.width() < 24.0 {
        return;
    }
    let font = FontId::proportional(12.0);
    let ink = ui.visuals().weak_text_color();
    let bg = ui.visuals().panel_fill;
    let painter = ui.painter();
    let whole = painter.layout_no_wrap(title.to_string(), font.clone(), ink);
    let y = room.center().y - whole.size().y / 2.0;
    if whole.size().x <= room.width() {
        let half = whole.size().x / 2.0;
        let x = centre.clamp(room.left() + half, room.right() - half) - half;
        painter.galley(pos2(x, y), whole, ink);
        return;
    }
    let chars: Vec<char> = title.chars().collect();
    let dot = title.rfind('.').map(|b| title[..b].chars().count()).unwrap_or(chars.len());
    let keep = dot.saturating_sub(8);
    let tail_text: String = chars[keep..].iter().collect();
    let head_text: String = chars[..keep].iter().collect();
    let tail = painter.layout_no_wrap(tail_text, font.clone(), ink);
    let head_w = room.width() - tail.size().x;
    if head_w < 16.0 || head_text.is_empty() {
        // no room for any head: the end alone, clipped
        painter.with_clip_rect(room).galley(pos2(room.left(), y), tail, ink);
        return;
    }
    let head = painter.layout_no_wrap(head_text, font, ink);
    let head_rect = Rect::from_min_max(room.min, pos2(room.left() + head_w, room.bottom()));
    painter.with_clip_rect(head_rect).galley(pos2(room.left(), y), head, ink);
    // fade the cut head into the bar: a gradient of the bar's own colour over its last 40 px
    let fade = Rect::from_min_max(pos2((head_rect.right() - 40.0).max(head_rect.left()), room.top()), head_rect.max);
    let mut mesh = egui::Mesh::default();
    let clear = Color32::from_rgba_unmultiplied(bg.r(), bg.g(), bg.b(), 0);
    mesh.colored_vertex(fade.left_top(), clear);
    mesh.colored_vertex(fade.right_top(), bg);
    mesh.colored_vertex(fade.right_bottom(), bg);
    mesh.colored_vertex(fade.left_bottom(), clear);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
    painter.galley(pos2(head_rect.right(), y), tail, ink);
}
