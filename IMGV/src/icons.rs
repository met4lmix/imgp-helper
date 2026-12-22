//! Icons. On Windows they come from the system icon font, Segoe Fluent Icons, which Photos
//! uses too, so they match it exactly; elsewhere (or without that font) IMGV draws its own
//! line icons. The filmstrip and picture-size icons are Photos' own artwork, not in that font,
//! so IMGV always draws its look-alikes of them.

use eframe::egui::{
    self, pos2, vec2, Align2, Color32, FontFamily, FontId, Pos2, Rect, Response, Sense, Shape,
    Stroke, Ui,
};
use std::f32::consts::PI;
use std::sync::atomic::{AtomicBool, Ordering};

static ICON_FONT: AtomicBool = AtomicBool::new(false);

/// Text fonts tried in order (path, face index in a .ttc). The first one found becomes the main
/// text font (Segoe UI, as Photos uses, on Windows); every other one found is a fallback, so
/// file names and metadata in any script show instead of empty boxes.
const TEXT_FONTS: &[(&str, u32)] = &[
    // Windows (relative to %WINDIR%\Fonts)
    ("segoeui.ttf", 0),
    ("seguisym.ttf", 0),
    ("msyh.ttc", 0),
    ("YuGothR.ttc", 0),
    ("malgun.ttf", 0),
    ("Nirmala.ttc", 0),
    ("Nirmala.ttf", 0),
    ("LeelawUI.ttf", 0),
    ("ebrima.ttf", 0),
    ("seguiemj.ttf", 0),
    // Linux
    ("/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf", 0),
    ("/usr/share/fonts/noto/NotoSans-Regular.ttf", 0),
    ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 0),
    ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 0),
    ("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 0),
    // macOS
    ("/System/Library/Fonts/Helvetica.ttc", 0),
    ("/System/Library/Fonts/PingFang.ttc", 0),
    ("/System/Library/Fonts/Hiragino Sans GB.ttc", 0),
    ("/System/Library/Fonts/AppleSDGothicNeo.ttc", 0),
    ("/System/Library/Fonts/Apple Symbols.ttf", 0),
];

/// Install the system text fonts (see TEXT_FONTS) and, when present, Segoe Fluent Icons
/// (Windows 11) or Segoe MDL2 Assets (Windows 10) for the icons.
pub fn install_font(ctx: &egui::Context) {
    let dir = std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts");
    let mut fonts = egui::FontDefinitions::default();
    let mut first = true;
    for (i, (file, index)) in TEXT_FONTS.iter().enumerate() {
        let Ok(bytes) = std::fs::read(dir.join(file)) else { continue };
        let name = format!("text{i}");
        let mut data = egui::FontData::from_owned(bytes);
        data.index = *index;
        fonts.font_data.insert(name.clone(), std::sync::Arc::new(data));
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            let list = fonts.families.entry(family.clone()).or_default();
            if first && family == FontFamily::Proportional {
                list.insert(0, name.clone());
            } else {
                list.push(name.clone());
            }
        }
        first = false;
    }
    if let Some(bytes) = ["SegoeIcons.ttf", "segmdl2.ttf"].iter().find_map(|f| std::fs::read(dir.join(f)).ok()) {
        fonts.font_data.insert("icons".into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
        fonts.families.insert(FontFamily::Name("icons".into()), vec!["icons".into()]);
        ICON_FONT.store(true, Ordering::Relaxed);
    }
    ctx.set_fonts(fonts);
}

pub fn has_font() -> bool {
    ICON_FONT.load(Ordering::Relaxed)
}

/// Draw one character of the icon font centred on `c`.
pub fn glyph_at(p: &egui::Painter, c: Pos2, ch: char, px: f32, color: Color32) {
    p.text(
        c,
        Align2::CENTER_CENTER,
        ch,
        FontId::new(px, FontFamily::Name("icons".into())),
        color,
    );
}

/// The Segoe Fluent Icons code point Photos shows for each action.
fn glyph(icon: Icon) -> Option<char> {
    let c = match icon {
        Icon::Edit => 0xE70F,
        Icon::Rotate => 0xE7AD,
        Icon::Delete => 0xE74D,
        Icon::HeartFilled => 0xEB52,
        Icon::Info => 0xE946,
        Icon::More => 0xE712,
        Icon::Print => 0xE749,
        Icon::Slideshow => 0xE786,
        Icon::Play => 0xE768,
        Icon::Pause => 0xE769,
        Icon::ZoomIn => 0xE8A3,
        Icon::ZoomOut => 0xE71F,
        Icon::Fit | Icon::Actual => 0xE9A6,
        Icon::Fullscreen => 0xE740,
        Icon::ExitFullscreen => 0xE73F,
        Icon::Prev => 0xE76B,
        Icon::Next => 0xE76C,
        Icon::Close => 0xE8BB,
        Icon::Back => 0xE72B,
        Icon::Settings => 0xE713,
        Icon::Copy => 0xE8C8,
        Icon::Folder => 0xE8B7,
        Icon::Loop => 0xE8EE,
        Icon::Open => 0xE7AC,
        Icon::Save => 0xE74E,
        Icon::Resize => 0xE744,
        Icon::Palette => 0xE790,
        Icon::Mouse => 0xE962,
        Icon::Picture => 0xEB9F,
        Icon::Filmstrip | Icon::Dimensions | Icon::Transitions => return None,
    };
    char::from_u32(c)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Edit,
    Rotate,
    Delete,
    HeartFilled,
    Info,
    More,
    Print,
    Filmstrip,
    Play,
    Pause,
    ZoomIn,
    ZoomOut,
    Fit,
    Actual,
    Fullscreen,
    ExitFullscreen,
    Prev,
    Next,
    Close,
    Back,
    Settings,
    Copy,
    Folder,
    Loop,
    Transitions,
    Open,
    Save,
    Resize,
    Slideshow,
    Dimensions,
    Palette,
    Mouse,
    Picture,
}

fn arc(c: Pos2, r: f32, a0: f32, a1: f32) -> Vec<Pos2> {
    (0..=24)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / 24.0;
            pos2(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect()
}

fn arrow_head(p: &egui::Painter, tip: Pos2, dir: egui::Vec2, s: f32, st: Stroke) {
    let d = dir.normalized() * s;
    let n = vec2(-d.y, d.x);
    p.line_segment([tip, tip - d + n * 0.8], st);
    p.line_segment([tip, tip - d - n * 0.8], st);
}

/// Draw `icon` filling `r` (square), in `color`.
pub fn paint(p: &egui::Painter, r: Rect, icon: Icon, color: Color32) {
    let c = r.center();
    if let (true, Some(ch)) = (has_font(), glyph(icon)) {
        let color = if icon == Icon::HeartFilled {
            Color32::from_rgb(0xe3, 0x18, 0x2d)
        } else {
            color
        };
        glyph_at(p, c, ch, r.height().min(16.0), color);
        return;
    }
    let s = r.width().min(r.height()) / 2.0; // half size
    let w = (s / 7.0).max(1.2);
    let st = Stroke::new(w, color);
    let at = |x: f32, y: f32| pos2(c.x + x * s, c.y + y * s);
    let line = |pts: Vec<Pos2>| p.add(Shape::line(pts, st));
    match icon {
        Icon::Edit => {
            let a = at(-0.65, 0.65);
            let b = at(0.45, -0.45);
            p.line_segment([a, b], Stroke::new(w * 2.6, color));
            p.line_segment(
                [at(0.55, -0.55), at(0.7, -0.7)],
                Stroke::new(w * 2.6, color),
            );
            p.circle_filled(at(-0.75, 0.75), w, color);
        }
        Icon::Rotate => {
            let (a0, a1) = (1.15 * PI, -0.25 * PI);
            let pts = arc(c, s * 0.62, a0, a1);
            let tip = *pts.last().unwrap();
            let prev = pts[pts.len() - 3];
            line(pts);
            arrow_head(p, tip, tip - prev, s * 0.32, st);
        }
        Icon::Delete => {
            line(vec![at(-0.7, -0.55), at(0.7, -0.55)]);
            line(vec![
                at(-0.25, -0.55),
                at(-0.2, -0.8),
                at(0.2, -0.8),
                at(0.25, -0.55),
            ]);
            line(vec![
                at(-0.5, -0.55),
                at(-0.4, 0.8),
                at(0.4, 0.8),
                at(0.5, -0.55),
            ]);
            line(vec![at(-0.12, -0.25), at(-0.12, 0.5)]);
            line(vec![at(0.12, -0.25), at(0.12, 0.5)]);
        }
        Icon::HeartFilled => {
            let mut pts = arc(at(-0.33, -0.25), s * 0.36, 0.85 * PI, 2.0 * PI);
            pts.extend(arc(at(0.33, -0.25), s * 0.36, PI, 2.15 * PI));
            pts.push(at(0.0, 0.75));
            if icon == Icon::HeartFilled {
                let col = Color32::from_rgb(0xe3, 0x18, 0x2d);
                p.add(Shape::convex_polygon(pts.clone(), col, Stroke::NONE));
                p.circle_filled(at(-0.33, -0.25), s * 0.36, col);
                p.circle_filled(at(0.33, -0.25), s * 0.36, col);
            } else {
                p.add(Shape::closed_line(pts, st));
            }
        }
        Icon::Info => {
            p.circle_stroke(c, s * 0.8, st);
            p.line_segment([at(0.0, -0.1), at(0.0, 0.45)], st);
            p.circle_filled(at(0.0, -0.38), w * 0.9, color);
        }
        Icon::More => {
            for x in [-0.55, 0.0, 0.55] {
                p.circle_filled(at(x, 0.0), w * 1.1, color);
            }
        }
        Icon::Print => {
            p.rect_stroke(
                Rect::from_min_max(at(-0.8, -0.25), at(0.8, 0.45)),
                2.0,
                st,
                egui::StrokeKind::Middle,
            );
            line(vec![
                at(-0.45, -0.25),
                at(-0.45, -0.8),
                at(0.45, -0.8),
                at(0.45, -0.25),
            ]);
            p.rect_stroke(
                Rect::from_min_max(at(-0.45, 0.15), at(0.45, 0.8)),
                0.0,
                st,
                egui::StrokeKind::Middle,
            );
        }
        Icon::Filmstrip => {
            // Photos': a wide rounded frame whose bottom band is split into small cells
            let st = Stroke::new(1.0, color);
            // 16 × 11.5 px at 16 px, the cell band the bottom ~third (measured on Photos' bar)
            p.rect_stroke(Rect::from_min_max(at(-0.97, -0.72), at(0.97, 0.72)), 2.5, st, egui::StrokeKind::Middle);
            p.line_segment([at(-0.97, 0.3), at(0.97, 0.3)], st);
            for x in [-0.485, 0.0, 0.485] {
                p.line_segment([at(x, 0.3), at(x, 0.72)], st);
            }
        }
        Icon::Dimensions => {
            // Photos' picture-size mark: a frame with a small square over its lower-right corner
            let st = Stroke::new(1.0, color);
            p.add(Shape::line(
                vec![
                    at(0.1, 0.65),
                    at(-0.8, 0.65),
                    at(-0.8, -0.65),
                    at(0.55, -0.65),
                    at(0.55, -0.05),
                ],
                st,
            ));
            p.rect_stroke(
                Rect::from_min_max(at(-0.15, -0.05), at(0.85, 0.75)),
                1.5,
                st,
                egui::StrokeKind::Middle,
            );
        }
        Icon::Palette | Icon::Mouse | Icon::Picture => {
            // fallbacks without the icon font: a plain frame is enough for settings rows
            let r = if icon == Icon::Mouse { Rect::from_center_size(c, vec2(s * 1.1, s * 1.6)) } else { Rect::from_center_size(c, vec2(s * 1.6, s * 1.3)) };
            p.rect_stroke(r, if icon == Icon::Mouse { s * 0.5 } else { 2.0 }, st, egui::StrokeKind::Middle);
        }
        Icon::Slideshow => {
            let st = Stroke::new(1.0, color);
            p.rect_stroke(
                Rect::from_min_max(at(-0.8, -0.8), at(0.8, 0.8)),
                3.0,
                st,
                egui::StrokeKind::Middle,
            );
            p.add(Shape::convex_polygon(
                vec![at(-0.25, -0.4), at(0.4, 0.0), at(-0.25, 0.4)],
                Color32::TRANSPARENT,
                st,
            ));
        }
        Icon::Play | Icon::Next | Icon::Prev => {
            if icon == Icon::Play {
                p.add(Shape::convex_polygon(
                    vec![at(-0.45, -0.7), at(0.7, 0.0), at(-0.45, 0.7)],
                    Color32::TRANSPARENT,
                    st,
                ));
            } else {
                let d = if icon == Icon::Next { 1.0 } else { -1.0 };
                line(vec![
                    at(-0.25 * d, -0.6),
                    at(0.3 * d, 0.0),
                    at(-0.25 * d, 0.6),
                ]);
            }
        }
        Icon::Pause => {
            line(vec![at(-0.3, -0.6), at(-0.3, 0.6)]);
            line(vec![at(0.3, -0.6), at(0.3, 0.6)]);
        }
        Icon::ZoomIn | Icon::ZoomOut => {
            p.circle_stroke(at(-0.15, -0.15), s * 0.55, st);
            line(vec![at(0.25, 0.25), at(0.8, 0.8)]);
            line(vec![at(-0.4, -0.15), at(0.1, -0.15)]);
            if icon == Icon::ZoomIn {
                line(vec![at(-0.15, -0.4), at(-0.15, 0.1)]);
            }
        }
        Icon::Fullscreen => {
            // a diagonal double arrow, as in Photos' bottom bar
            line(vec![at(-0.6, 0.6), at(0.6, -0.6)]);
            line(vec![at(0.05, -0.6), at(0.6, -0.6), at(0.6, -0.05)]);
            line(vec![at(-0.6, 0.05), at(-0.6, 0.6), at(-0.05, 0.6)]);
        }
        Icon::Fit | Icon::ExitFullscreen | Icon::Resize => {
            let inward = icon == Icon::ExitFullscreen;
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let k = if inward { 0.3 } else { 0.75 };
                let corner = at(sx * k, sy * k);
                let len = 0.35 * if inward { -1.0 } else { 1.0 };
                line(vec![
                    at(sx * k - sx * len, sy * k),
                    corner,
                    at(sx * k, sy * k - sy * len),
                ]);
            }
            if icon == Icon::Fit {
                p.rect_stroke(
                    Rect::from_center_size(c, vec2(s * 0.7, s * 0.5)),
                    1.0,
                    st,
                    egui::StrokeKind::Middle,
                );
            }
            if icon == Icon::Resize {
                line(vec![at(-0.4, 0.4), at(0.4, -0.4)]);
            }
        }
        Icon::Actual => {
            p.rect_stroke(
                Rect::from_min_max(at(-0.8, -0.6), at(0.8, 0.6)),
                2.0,
                st,
                egui::StrokeKind::Middle,
            );
            p.text(
                c,
                egui::Align2::CENTER_CENTER,
                "1:1",
                egui::FontId::proportional(s * 0.75),
                color,
            );
        }
        Icon::Close => {
            line(vec![at(-0.55, -0.55), at(0.55, 0.55)]);
            line(vec![at(0.55, -0.55), at(-0.55, 0.55)]);
        }
        Icon::Back => {
            line(vec![at(0.7, 0.0), at(-0.7, 0.0)]);
            line(vec![at(-0.2, -0.5), at(-0.7, 0.0), at(-0.2, 0.5)]);
        }
        Icon::Settings => {
            p.circle_stroke(c, s * 0.3, st);
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                p.line_segment(
                    [
                        pos2(c.x + a.cos() * s * 0.5, c.y + a.sin() * s * 0.5),
                        pos2(c.x + a.cos() * s * 0.8, c.y + a.sin() * s * 0.8),
                    ],
                    Stroke::new(w * 1.8, color),
                );
            }
            p.circle_stroke(c, s * 0.55, st);
        }
        Icon::Copy => {
            p.rect_stroke(
                Rect::from_min_max(at(-0.3, -0.3), at(0.75, 0.8)),
                2.0,
                st,
                egui::StrokeKind::Middle,
            );
            line(vec![at(-0.75, 0.4), at(-0.75, -0.75), at(0.35, -0.75)]);
        }
        Icon::Folder | Icon::Open => {
            line(vec![
                at(-0.85, 0.65),
                at(-0.85, -0.6),
                at(-0.3, -0.6),
                at(-0.15, -0.4),
                at(0.85, -0.4),
                at(0.85, 0.65),
                at(-0.85, 0.65),
            ]);
            if icon == Icon::Open {
                line(vec![
                    at(-0.85, 0.65),
                    at(-0.55, -0.05),
                    at(0.95, -0.05),
                    at(0.85, 0.65),
                ]);
            }
        }
        Icon::Loop => {
            let pts = arc(c, s * 0.6, 0.2 * PI, 1.85 * PI);
            let tip = *pts.last().unwrap();
            let prev = pts[pts.len() - 3];
            line(pts);
            arrow_head(p, tip, tip - prev, s * 0.3, st);
        }
        Icon::Transitions => {
            p.rect_stroke(
                Rect::from_min_max(at(-0.85, -0.5), at(0.15, 0.5)),
                1.0,
                st,
                egui::StrokeKind::Middle,
            );
            p.rect_filled(
                Rect::from_min_max(at(-0.15, -0.5), at(0.85, 0.5)),
                1.0,
                color.gamma_multiply(0.5),
            );
        }
        Icon::Save => {
            p.rect_stroke(
                Rect::from_min_max(at(-0.75, -0.75), at(0.75, 0.75)),
                2.0,
                st,
                egui::StrokeKind::Middle,
            );
            p.rect_stroke(
                Rect::from_min_max(at(-0.4, -0.75), at(0.35, -0.25)),
                0.0,
                st,
                egui::StrokeKind::Middle,
            );
            p.rect_stroke(
                Rect::from_min_max(at(-0.45, 0.15), at(0.45, 0.75)),
                0.0,
                st,
                egui::StrokeKind::Middle,
            );
        }
    }
}

/// A flat square button with an icon and a tooltip, Fluent-style hover wash.
pub fn button(ui: &mut Ui, icon: Icon, tip: &str) -> Response {
    button_sized(ui, icon, tip, 36.0, false)
}

pub fn button_sized(ui: &mut Ui, icon: Icon, tip: &str, size: f32, selected: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let enabled = ui.is_enabled();
    if ui.is_rect_visible(rect) {
        let v = ui.visuals();
        let fill = if selected {
            v.selection.bg_fill.gamma_multiply(0.35)
        } else if resp.is_pointer_button_down_on() && enabled {
            v.widgets.active.weak_bg_fill
        } else if resp.hovered() && enabled {
            v.widgets.hovered.weak_bg_fill
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, 4.0, fill);
        let col = if enabled {
            v.text_color()
        } else {
            v.weak_text_color()
        };
        // Photos draws its toolbar glyphs at 16 px
        let isz = if size >= 30.0 { 16.0 } else { size * 0.5 };
        paint(
            ui.painter(),
            Rect::from_center_size(rect.center(), vec2(isz, isz)),
            icon,
            col,
        );
    }
    if tip.is_empty() {
        resp
    } else {
        resp.on_hover_text(tip)
    }
}

// Windows 11 menus as Photos draws them (measured on its "…" menu): rows 32 px tall and 204 px
// wide inside a 4-px margin, hover #383838 with 4-px corners, a 16-px icon 8 px in, the text at
// 35 px, the shortcut right-aligned, #3d3d3d separators across the whole menu.
pub const MENU_WIDTH: f32 = 204.0;

fn menu_hover(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode { Color32::from_rgb(0x38, 0x38, 0x38) } else { Color32::from_rgb(0xea, 0xea, 0xea) }
}

/// One menu row. `submenu` draws the › chevron instead of a shortcut.
pub fn menu_row(ui: &mut Ui, icon: Option<Icon>, text: &str, shortcut: &str, submenu: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(MENU_WIDTH, 32.0), Sense::click());
    let enabled = ui.is_enabled();
    let v = ui.visuals();
    let (ink, weak) = if enabled { (v.text_color(), v.weak_text_color()) } else { (v.weak_text_color(), v.weak_text_color().gamma_multiply(0.6)) };
    let p = ui.painter();
    if enabled && (resp.hovered() || resp.is_pointer_button_down_on()) {
        p.rect_filled(rect, 4.0, menu_hover(ui));
    }
    let cy = rect.center().y;
    if let Some(i) = icon {
        paint(p, Rect::from_center_size(pos2(rect.left() + 16.0, cy), vec2(16.0, 16.0)), i, ink);
    }
    p.text(pos2(rect.left() + 35.0, cy), Align2::LEFT_CENTER, text, FontId::proportional(14.0), ink);
    if submenu {
        let c = pos2(rect.right() - 16.0, cy);
        if has_font() {
            glyph_at(p, c, '\u{E76C}', 12.0, weak);
        } else {
            p.add(Shape::line(vec![c + vec2(-2.0, -4.0), c + vec2(2.0, 0.0), c + vec2(-2.0, 4.0)], Stroke::new(1.0, weak)));
        }
    } else if !shortcut.is_empty() {
        p.text(pos2(rect.right() - 12.0, cy), Align2::RIGHT_CENTER, shortcut, FontId::proportional(12.0), weak);
    }
    resp
}

/// A choice in a drop-down list: the current one carries a small dot, the text sits 39 px in.
pub fn menu_choice(ui: &mut Ui, text: &str, selected: bool, width: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width.max(120.0), 32.0), Sense::click());
    let v = ui.visuals();
    if resp.hovered() {
        ui.painter().rect_filled(rect, 4.0, menu_hover(ui));
    }
    if selected {
        ui.painter().circle_filled(pos2(rect.left() + 16.0, rect.center().y), 2.5, v.text_color());
    }
    ui.painter().text(pos2(rect.left() + 39.0, rect.center().y), Align2::LEFT_CENTER, text, FontId::proportional(14.0), v.text_color());
    resp
}

pub fn menu_separator(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(MENU_WIDTH, 9.0), Sense::hover());
    let col = if ui.visuals().dark_mode { Color32::from_rgb(0x3d, 0x3d, 0x3d) } else { Color32::from_rgb(0xe0, 0xe0, 0xe0) };
    ui.painter().line_segment([pos2(r.left() - 4.0, r.center().y), pos2(r.right() + 4.0, r.center().y)], Stroke::new(1.0, col));
}

