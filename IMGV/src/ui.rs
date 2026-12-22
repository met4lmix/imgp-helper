//! The viewer window: picture with zoom and pan, top command bar, bottom zoom bar, filmstrip,
//! file information pane, slideshow, settings page and the dialogs.

use crate::config::{self, Settings, SmallMedia, Theme, Wheel};
use crate::icons::{self, Icon};
use crate::imaging::{self, Info};
use crate::platform;
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, ColorImage, CornerRadius, FontId, Key, Layout,
    Modifiers, Pos2, Rect, RichText, Sense, Stroke, TextureHandle, TextureOptions, Vec2,
};
use image::RgbaImage;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

mod pages;
mod view;

use view::{color_image, demo_picture, ext_or, file_name, pick_motion, stem, strip_unc, visuals};

pub const ACCENT_DARK: Color32 = Color32::from_rgb(0x4c, 0xc2, 0xff);
pub const ACCENT_LIGHT: Color32 = Color32::from_rgb(0x00, 0x5f, 0xb8);

pub fn run(target: Option<PathBuf>, screenshot: Option<PathBuf>, live: bool) -> Result<(), String> {
    let (size, pos) = start_geometry();
    let mut vp = egui::ViewportBuilder::default()
        .with_title("IMGV")
        .with_app_id("imgv")
        .with_inner_size(size)
        .with_min_inner_size([480.0, 360.0])
        .with_icon(app_icon())
        .with_drag_and_drop(true)
        // IMGV draws its own title bar, like Photos (see view.rs title_bar / window_buttons)
        .with_decorations(false);
    if let Some(p) = pos {
        vp = vp.with_position(p);
    }
    if live && screenshot.is_none() {
        // live preview: stays above the sending app while its settings are changed (person's request 2026-12-14)
        vp = vp.with_window_level(egui::WindowLevel::AlwaysOnTop);
    }
    if screenshot.is_some() {
        // IMGV_SHOT_SIZE=w,h: photograph a window of that size (e.g. a narrow one for the title cut)
        if let Some((w, h)) = std::env::var("IMGV_SHOT_SIZE").ok().and_then(|v| {
            let (w, h) = v.split_once(',')?;
            Some((w.trim().parse::<f32>().ok()?, h.trim().parse::<f32>().ok()?))
        }) {
            vp = vp.with_inner_size([w, h]).with_min_inner_size([w.min(480.0), h.min(360.0)]);
        }
        vp = vp.with_active(false);
        #[cfg(windows)]
        {
            vp = vp.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    #[allow(unused_mut)]
    let mut opts = eframe::NativeOptions {
        viewport: vp,
        ..Default::default()
    };
    #[cfg(target_os = "macos")]
    if screenshot.is_some() {
        opts.event_loop_builder = Some(Box::new(|b| {
            use eframe::winit::platform::macos::EventLoopBuilderExtMacOS;
            b.with_activate_ignoring_other_apps(false);
        }));
    }
    eframe::run_native(
        "IMGV",
        opts,
        Box::new(move |cc| Ok(Box::new(App::new(cc, target, screenshot, live)))),
    )
    .map_err(|e| e.to_string())
}

/// Without the system frame a Windows 11 window loses its rounded corners, border and shadow;
/// ask DWM for them back so the windowed mode looks like Photos'.
#[cfg(windows)]
fn window_chrome(cc: &eframe::CreationContext) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Graphics::Dwm::{
        DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMWA_BORDER_COLOR,
        DWMWA_WINDOW_CORNER_PREFERENCE,
    };
    use windows_sys::Win32::UI::Controls::MARGINS;
    let Ok(h) = cc.window_handle() else { return };
    let RawWindowHandle::Win32(w) = h.as_raw() else {
        return;
    };
    let hwnd = w.hwnd.get() as windows_sys::Win32::Foundation::HWND;
    let round: u32 = 2; // DWMWCP_ROUND
    let border: u32 = 0x003d_3d3d; // COLORREF 0x00BBGGRR
    let margins = MARGINS {
        cxLeftWidth: 1,
        cxRightWidth: 1,
        cyTopHeight: 1,
        cyBottomHeight: 1,
    };
    // older Windows refuse some attributes; the window still works without them
    unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &round as *const u32 as _,
            4,
        );
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as u32,
            &border as *const u32 as _,
            4,
        );
        DwmExtendFrameIntoClientArea(hwnd, &margins);
    }
}

/// The window must fit the screen's work area: a window taller than it (1180×760 on a
/// 1366×768 screen with a taskbar) comes back from "restore" with a drawing surface shorter
/// than the window, which cut the title bar off. Photos opens at most of the work area, centred.
fn start_geometry() -> ([f32; 2], Option<[f32; 2]>) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::UI::WindowsAndMessaging::{SystemParametersInfoW, SPI_GETWORKAREA};
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let ok =
            unsafe { SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut RECT as _, 0) } != 0;
        let (w, h) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
        if ok && w > 0.0 && h > 0.0 {
            // work area is in physical pixels; egui sizes are in points
            let scale = dpi_scale();
            let (ww, wh) = (
                (w * 0.85).min(1600.0 * scale),
                (h * 0.85).min(1000.0 * scale),
            );
            let pos = [
                (r.left as f32 + (w - ww) / 2.0) / scale,
                (r.top as f32 + (h - wh) / 2.0) / scale,
            ];
            return ([ww / scale, wh / scale], Some(pos));
        }
    }
    ([1180.0, 700.0], None)
}

#[cfg(windows)]
fn dpi_scale() -> f32 {
    use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
    (unsafe { GetDpiForSystem() } as f32 / 96.0).max(1.0)
}

/// IMGV's own icon (assets/app.png, person's request 2026-12-07); the old Photos
/// icon stays in assets/app-icon.png for preservation, no longer shown.
fn app_icon() -> egui::IconData {
    let img = image::load_from_memory(include_bytes!("../assets/app.png")).expect("bundled icon").to_rgba8();
    egui::IconData { width: img.width(), height: img.height(), rgba: img.into_raw() }
}

// ------------------------------------------------------------------ loading

enum Done {
    Full(PathBuf, Result<Arc<RgbaImage>, String>),
    /// a picture sent on stdin (`--live`): newer than its file, which is not read over it
    Live(PathBuf, Arc<RgbaImage>),
    Thumb(PathBuf, Option<RgbaImage>),
    Svg(SvgPart, Option<RgbaImage>),
}

/// A part of an SVG drawn again at the zoom: `part` = [x, y, w, h] in the SVG's own pixels,
/// `scale` = device pixels per SVG pixel.
#[derive(Clone, PartialEq)]
struct SvgPart {
    path: PathBuf,
    part: [f32; 4],
    scale: f32,
}

struct Loader {
    tx: Sender<Done>,
    full: Sender<PathBuf>,
    thumb: Sender<PathBuf>,
    svg: Sender<SvgPart>,
    rx: Receiver<Done>,
    wanted: Arc<Mutex<HashSet<PathBuf>>>,
}

impl Loader {
    fn new(ctx: &egui::Context) -> Loader {
        let (done_tx, rx) = channel();
        let wanted = Arc::new(Mutex::new(HashSet::new()));
        let (full, full_rx) = channel::<PathBuf>();
        {
            let (tx, ctx, wanted) = (done_tx.clone(), ctx.clone(), wanted.clone());
            std::thread::spawn(move || {
                for p in full_rx {
                    if !wanted.lock().unwrap().contains(&p) {
                        continue; // the person moved on before we got to it
                    }
                    let r = imaging::load(&p).map(|i| Arc::new(i.to_rgba8()));
                    let _ = tx.send(Done::Full(p, r));
                    ctx.request_repaint();
                }
            });
        }
        let (thumb, thumb_rx) = channel::<PathBuf>();
        let thumb_rx = Arc::new(Mutex::new(thumb_rx));
        for _ in 0..2 {
            let (tx, ctx, rx) = (done_tx.clone(), ctx.clone(), thumb_rx.clone());
            std::thread::spawn(move || loop {
                let p = match rx.lock().unwrap().recv() {
                    Ok(p) => p,
                    Err(_) => return,
                };
                let t = imaging::thumbnail(&p, 192).ok();
                let _ = tx.send(Done::Thumb(p, t));
                ctx.request_repaint();
            });
        }
        let (svg, svg_rx) = channel::<SvgPart>();
        {
            let (tx, ctx) = (done_tx.clone(), ctx.clone());
            std::thread::spawn(move || {
                while let Ok(mut job) = svg_rx.recv() {
                    while let Ok(newer) = svg_rx.try_recv() {
                        job = newer; // only the latest view matters
                    }
                    let r = imaging::render_svg(&job.path, job.part, job.scale).ok();
                    let _ = tx.send(Done::Svg(job, r));
                    ctx.request_repaint();
                }
            });
        }
        Loader {
            tx: done_tx,
            full,
            thumb,
            svg,
            rx,
            wanted,
        }
    }
}

// ------------------------------------------------------------------ state

#[derive(PartialEq)]
enum Page {
    Viewer,
    Settings,
    Slideshow,
}

struct ResizeDlg {
    percent: bool,
    w: String,
    h: String,
    format: usize,
    quality: u8,
    error: Option<String>,
}

enum Dialog {
    Delete { dont_ask: bool },
    Resize(ResizeDlg),
    Rename { name: String, error: Option<String> },
}

struct Slide {
    order: Vec<usize>,
    pos: usize,
    started: f64,
    paused_at: Option<f64>,
    motion: u8,
    prev: Option<(PathBuf, u8, f64)>,
    rng: u64,
    was_fullscreen: bool,
}

pub struct App {
    s: Settings,
    files: Vec<PathBuf>,
    idx: usize,
    loader: Loader,
    images: HashMap<PathBuf, Arc<RgbaImage>>,
    /// (path, crisp): crisp = nearest-neighbour when magnified, like Photos; both mipmapped
    textures: HashMap<(PathBuf, bool), TextureHandle>,
    errors: HashMap<PathBuf, String>,
    thumbs: HashMap<PathBuf, Option<TextureHandle>>,
    /// target scale (None = the default fit / actual size); shown eases towards it
    zoom: Option<f32>,
    shown: Option<f32>,
    zoom_anchor: Option<Pos2>,
    /// outgoing picture of a crossfade: texture, where it was drawn, when it started
    fade_from: Option<(TextureHandle, Rect, f64)>,
    last_img: Option<(TextureHandle, Rect)>,
    now: f64,
    canvas_rect: Rect,
    /// last time the pointer was in the previous / next strip, and a held button (side, next repeat)
    nav_seen: [f64; 2],
    nav_hold: Option<(isize, f64)>,
    icon_tex: Option<TextureHandle>,
    /// test-only pointer events queued by IMGV_SHOT_SCRIPT (move@x,y / down@ / up@ / rdown@ / rup@)
    fake_input: Vec<egui::Event>,
    ctx: Option<egui::Context>,
    pan: Vec2,
    last_scale: f32,
    fit_scale: f32,
    wheel_acc: f32,
    info_open: bool,
    info: Option<(PathBuf, Info)>,
    hist: Option<(PathBuf, [[u32; 256]; 4])>,
    hist_channel: usize,
    meta_search: String,
    page: Page,
    dialog: Option<Dialog>,
    toast: Option<(String, f64)>,
    fullscreen: bool,
    slide: Option<Slide>,
    shot: Option<(PathBuf, u32, bool)>,
    title: String,
    demo: bool,
    pointer_moved_at: f64,
    scroll_film: bool,
    applied_theme: Option<Theme>,
    dropping: bool,
    ppp: f32,
    file_size: Option<(PathBuf, u64)>,
    /// the open folder, watched once a second (`watch`): files added / removed / rewritten
    watch_dir: Option<PathBuf>,
    stamps: HashMap<PathBuf, std::time::SystemTime>,
    /// rewritten pictures being decoded again: their old texture stays until the new one arrives
    stale: HashSet<PathBuf>,
    last_watch: f64,
    /// the shown SVG's on-screen part drawn at the zoom, and the part last asked for
    svg_part: Option<(SvgPart, TextureHandle)>,
    svg_asked: Option<SvgPart>,
    /// `--live`: shown pictures that came from stdin (the watcher leaves them alone), and the last "show" reported
    live: bool,
    live_held: HashSet<PathBuf>,
    reported: Option<(PathBuf, bool)>,
}

impl App {
    fn new(cc: &eframe::CreationContext, target: Option<PathBuf>, shot: Option<PathBuf>, live: bool) -> App {
        let ctx = &cc.egui_ctx;
        icons::install_font(ctx);
        #[cfg(windows)]
        if std::env::var_os("IMGV_NO_CHROME").is_none() {
            window_chrome(cc);
        }
        ctx.set_visuals_of(egui::Theme::Dark, visuals(true));
        ctx.set_visuals_of(egui::Theme::Light, visuals(false));
        for th in [egui::Theme::Dark, egui::Theme::Light] {
            ctx.style_mut_of(th, |s| {
                s.spacing.item_spacing = vec2(6.0, 6.0);
                s.spacing.menu_margin = egui::Margin::same(4); // Photos' menus: rows inset 4 px
                s.spacing.button_padding = vec2(10.0, 5.0);
                s.spacing.interact_size.y = 30.0;
            });
        }
        let mut app = App {
            s: Settings::load(),
            files: vec![],
            idx: 0,
            loader: Loader::new(ctx),
            images: HashMap::new(),
            textures: HashMap::new(),
            errors: HashMap::new(),
            thumbs: HashMap::new(),
            zoom: None,
            shown: None,
            zoom_anchor: None,
            fade_from: None,
            last_img: None,
            now: 0.0,
            canvas_rect: Rect::NOTHING,
            nav_seen: [-10.0; 2],
            nav_hold: None,
            icon_tex: None,
            fake_input: Vec::new(),
            ctx: Some(cc.egui_ctx.clone()),
            pan: Vec2::ZERO,
            last_scale: 1.0,
            fit_scale: 1.0,
            wheel_acc: 0.0,
            info_open: false,
            info: None,
            hist: None,
            hist_channel: 0,
            meta_search: String::new(),
            page: Page::Viewer,
            dialog: None,
            toast: None,
            fullscreen: false,
            slide: None,
            shot: shot.map(|p| (p, 0, false)),
            title: String::new(),
            demo: false,
            pointer_moved_at: 0.0,
            scroll_film: true,
            applied_theme: None,
            dropping: false,
            ppp: 1.0,
            file_size: None,
            watch_dir: None,
            stamps: HashMap::new(),
            stale: HashSet::new(),
            svg_part: None,
            svg_asked: None,
            last_watch: 0.0,
            live,
            live_held: HashSet::new(),
            reported: None,
        };
        if live {
            read_live(app.loader.tx.clone(), ctx.clone());
        }
        match target {
            Some(t) => app.open(&t),
            None if app.shot.is_some() => app.load_demo(ctx),
            None => {}
        }
        if app.shot.is_some() {
            // IMGV_SHOT_PAGE=info|settings|slideshow[,light|dark]: photograph another page
            for part in std::env::var("IMGV_SHOT_PAGE")
                .unwrap_or_default()
                .split(',')
            {
                match part {
                    "info" => app.info_open = true,
                    "settings" => app.page = Page::Settings,
                    "slideshow" => app.start_slideshow(ctx),
                    "light" => app.s.theme = Theme::Light,
                    "dark" => app.s.theme = Theme::Dark,
                    _ => {}
                }
            }
        }
        app
    }

    /// Open a file (its folder becomes the filmstrip) or a folder (its first picture).
    pub fn open(&mut self, target: &Path) {
        let target = std::fs::canonicalize(target)
            .map(strip_unc)
            .unwrap_or_else(|_| target.to_path_buf());
        let (dir, file) = if target.is_dir() {
            (target.clone(), None)
        } else {
            (
                target.parent().map(|p| p.to_path_buf()).unwrap_or_default(),
                Some(target.clone()),
            )
        };
        let mut files = imaging::list_folder(&dir);
        if let Some(f) = &file {
            if !files.contains(f) {
                files.push(f.clone()); // an unusual extension still opens on its own
            }
        }
        self.files = files;
        self.idx = file
            .and_then(|f| self.files.iter().position(|p| *p == f))
            .unwrap_or(0);
        self.demo = false;
        self.watch_dir = Some(dir);
        self.stamps.clear();
        self.show_index(self.idx);
    }

    fn load_demo(&mut self, ctx: &egui::Context) {
        self.demo = true;
        self.watch_dir = None;
        self.files = (1..=8)
            .map(|i| PathBuf::from(format!("Sample {i}.png")))
            .collect();
        for (i, p) in self.files.clone().iter().enumerate() {
            let img = demo_picture(i as u32, 1600, 1067);
            let t = image::imageops::thumbnail(&img, 192, 128);
            self.thumbs.insert(
                p.clone(),
                Some(ctx.load_texture(
                    p.display().to_string(),
                    color_image(&t),
                    TextureOptions::LINEAR,
                )),
            );
            self.images.insert(p.clone(), Arc::new(img));
        }
        self.show_index(2);
    }

    fn current(&self) -> Option<&PathBuf> {
        self.files.get(self.idx)
    }

    fn show_index(&mut self, i: usize) {
        if self.files.is_empty() {
            return;
        }
        let new = i.min(self.files.len() - 1);
        if new != self.idx || self.fade_from.is_none() {
            self.fade_from = self.last_img.take().map(|(t, r)| (t, r, self.now));
        }
        self.idx = new;
        self.zoom = None;
        self.shown = None;
        self.zoom_anchor = None;
        self.pan = Vec2::ZERO;
        self.scroll_film = true;
        let near: Vec<PathBuf> = [
            self.idx as isize - 1,
            self.idx as isize + 1,
            self.idx as isize,
        ]
        .iter()
        .filter(|&&k| k >= 0 && (k as usize) < self.files.len())
        .map(|&k| self.files[k as usize].clone())
        .collect();
        // keep a small window of decoded pictures around the current one
        if !self.demo {
            self.images.retain(|p, _| near.contains(p));
            self.live_held.retain(|p| near.contains(p));
            self.textures.retain(|(p, _), _| near.contains(p));
            let mut w = self.loader.wanted.lock().unwrap();
            w.clear();
            w.extend(near.iter().cloned());
            drop(w);
            for p in near.iter().rev() {
                if !self.images.contains_key(p) && !self.errors.contains_key(p) {
                    let _ = self.loader.full.send(p.clone());
                }
            }
        }
    }

    fn step(&mut self, d: isize) {
        if self.files.is_empty() {
            return;
        }
        let n = self.files.len() as isize;
        let i = self.idx as isize + d;
        if (0..n).contains(&i) {
            self.show_index(i as usize);
        }
    }

    fn reload_current(&mut self) {
        if let Some(p) = self.current().cloned() {
            self.images.remove(&p);
            self.textures.retain(|(q, _), _| q != &p);
            self.last_img = None;
            self.errors.remove(&p);
            self.thumbs.remove(&p);
            self.info = None;
            self.hist = None;
            self.show_index(self.idx);
        }
    }

    /// Once a second: the open folder's pictures again (files added or removed keep the shown one where it is) and
    /// each picture's modified time; a rewritten one is decoded again, the shown one without resetting zoom or pan.
    /// A live preview relies on this: it rewrites its processed pictures while IMGV shows them.
    fn watch(&mut self, ctx: &egui::Context) {
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
        if self.demo || self.now - self.last_watch < 1.0 {
            return;
        }
        self.last_watch = self.now;
        let Some(dir) = self.watch_dir.clone() else {
            return;
        };
        let cur = self.current().cloned();
        let mut list = imaging::list_folder(&dir);
        if let Some(c) = &cur {
            if !list.contains(c) && c.is_file() {
                list.push(c.clone()); // opened with an unusual extension
            }
        }
        let stamps: HashMap<PathBuf, std::time::SystemTime> = list
            .iter()
            .filter_map(|p| {
                std::fs::metadata(p)
                    .and_then(|m| m.modified())
                    .ok()
                    .map(|t| (p.clone(), t))
            })
            .collect();
        for (p, t) in &stamps {
            if self.live_held.contains(p) {
                continue; // the sender sent a newer picture than this file (see read_live)
            }
            if self.stamps.get(p).is_some_and(|old| old != t) {
                self.thumbs.remove(p);
                self.errors.remove(p);
                if self.images.remove(p).is_some() || cur.as_ref() == Some(p) {
                    // decoded again; its texture stays on screen until then (see poll)
                    self.stale.insert(p.clone());
                    let _ = self.loader.full.send(p.clone());
                }
            }
        }
        self.stamps = stamps;
        if list != self.files {
            let at = self.idx;
            self.files = list;
            match cur.and_then(|c| self.files.iter().position(|p| *p == c)) {
                Some(i) => self.idx = i,
                None if !self.files.is_empty() => self.show_index(at.min(self.files.len() - 1)),
                None => self.idx = 0,
            }
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(d) = self.loader.rx.try_recv() {
            match d {
                Done::Live(p, img) => {
                    // the sender names the picture its own way: the open folder's entry of that name is the one
                    let p = self.files.iter().find(|f| f.file_name() == p.file_name()).cloned().unwrap_or(p);
                    self.keep_view(&p, &img);
                    self.stale.remove(&p);
                    self.textures.retain(|(q, _), _| q != &p);
                    self.errors.remove(&p);
                    let t = image::imageops::thumbnail(&*img, 192, 192);
                    let tex = ctx.load_texture(format!("thumb:{}", p.display()), color_image(&t), TextureOptions::LINEAR);
                    self.thumbs.insert(p.clone(), Some(tex));
                    self.live_held.insert(p.clone());
                    self.images.insert(p, img);
                }
                Done::Full(p, Ok(_)) if self.live_held.contains(&p) => {
                    self.stale.remove(&p); // an older file decode: the live picture stays
                }
                Done::Full(p, Ok(img)) => {
                    self.keep_view(&p, &img);
                    if self.stale.remove(&p) {
                        self.textures.retain(|(q, _), _| q != &p);
                        if self.current() == Some(&p) {
                            self.info = None;
                            self.hist = None;
                            self.file_size = None;
                        }
                    }
                    if self.svg_part.as_ref().is_some_and(|(j, _)| j.path == p) {
                        self.svg_part = None; // rewritten: draw it again
                        self.svg_asked = None;
                    }
                    self.images.insert(p, img);
                }
                Done::Svg(job, Some(img)) => {
                    if self.current() == Some(&job.path) {
                        let tex = ctx.load_texture("svg-part", color_image(&img), TextureOptions::LINEAR);
                        self.svg_part = Some((job, tex));
                    }
                }
                Done::Svg(..) => {}
                Done::Full(p, Err(e)) => {
                    self.errors.insert(p, e);
                }
                Done::Thumb(p, t) => {
                    let tex = t.map(|t| {
                        ctx.load_texture(
                            format!("thumb:{}", p.display()),
                            color_image(&t),
                            TextureOptions::LINEAR,
                        )
                    });
                    self.thumbs.insert(p, tex);
                }
            }
        }
    }

    /// The shown picture replaced by one of another size (a quick draft, then the full one): the zoom is
    /// rescaled so it stays the same size on screen (pan is in screen points, so it stays).
    fn keep_view(&mut self, p: &Path, img: &RgbaImage) {
        if self.current().map(|c| c.as_path()) != Some(p) {
            return;
        }
        let Some(old) = self.images.get(p) else { return };
        if old.width() == img.width() || img.width() == 0 {
            return;
        }
        let k = old.width() as f32 / img.width() as f32;
        self.zoom = self.zoom.map(|z| z * k);
        self.shown = self.shown.map(|z| z * k);
        self.last_scale *= k;
    }

    /// `--live`: tell the sender which picture is shown and whether IMGV holds its live copy of it, one line per change:
    /// `show<TAB>1|0<TAB><path>`.
    fn report_live(&mut self) {
        if !self.live {
            return;
        }
        let Some(p) = self.current().cloned() else { return };
        let now = (p.clone(), self.live_held.contains(&p));
        if self.reported.as_ref() == Some(&now) {
            return;
        }
        use std::io::Write;
        let mut out = std::io::stdout().lock();
        let _ = writeln!(out, "show\t{}\t{}", now.1 as u8, p.display());
        let _ = out.flush();
        self.reported = Some(now);
    }

    /// `crisp`: whole image pixels when magnified (pixel art stays sharp, as in Photos);
    /// shrinking always uses mipmaps so large photos do not shimmer.
    fn texture(&mut self, ctx: &egui::Context, p: &Path, crisp: bool) -> Option<TextureHandle> {
        let key = (p.to_path_buf(), crisp);
        if let Some(t) = self.textures.get(&key) {
            return Some(t.clone());
        }
        let img = self.images.get(p)?.clone();
        let max = ctx.input(|i| i.max_texture_side) as f32;
        let k = (max / img.width().max(img.height()) as f32).min(1.0);
        let shown = if k < 1.0 {
            image::imageops::resize(
                &*img,
                ((img.width() as f32 * k) as u32).max(1),
                ((img.height() as f32 * k) as u32).max(1),
                image::imageops::FilterType::Triangle,
            )
        } else {
            (*img).clone()
        };
        let opts = TextureOptions {
            magnification: if crisp {
                egui::TextureFilter::Nearest
            } else {
                egui::TextureFilter::Linear
            },
            minification: egui::TextureFilter::Linear,
            wrap_mode: egui::TextureWrapMode::ClampToEdge,
            mipmap_mode: Some(egui::TextureFilter::Linear),
        };
        let tex = ctx.load_texture(p.display().to_string(), color_image(&shown), opts);
        self.textures.insert(key, tex.clone());
        Some(tex)
    }

    fn app_icon_texture(&mut self, ctx: &egui::Context) -> TextureHandle {
        self.icon_tex
            .get_or_insert_with(|| {
                let i = app_icon();
                ctx.load_texture("app-icon", ColorImage::from_rgba_unmultiplied([i.width as usize, i.height as usize], &i.rgba), TextureOptions::LINEAR)
            })
            .clone()
    }

    fn ctx_cmd(&self, c: egui::ViewportCommand) {
        if let Some(ctx) = &self.ctx {
            ctx.send_viewport_cmd(c);
        }
    }

    fn toast(&mut self, ctx: &egui::Context, msg: impl Into<String>) {
        self.toast = Some((msg.into(), ctx.input(|i| i.time)));
    }

    fn save_settings(&mut self, ctx: &egui::Context) {
        if let Err(e) = self.s.save() {
            self.toast(ctx, format!("Settings couldn't be saved: {e}"));
        }
    }

    fn real_current(&self) -> Option<PathBuf> {
        if self.demo {
            None
        } else {
            self.current().cloned()
        }
    }

    // -------------------------------------------------------------- actions

    fn act_rotate(&mut self, ctx: &egui::Context) {
        let Some(p) = self.real_current() else { return };
        match imaging::rotate_file(&p, 1) {
            Ok(()) => {
                self.reload_current();
                self.toast(ctx, "Rotated 90 degrees clockwise");
            }
            Err(e) => self.toast(
                ctx,
                format!("\"{}\" rotation could not be saved. {e}", file_name(&p)),
            ),
        }
    }

    fn act_delete(&mut self, ctx: &egui::Context, ask: bool) {
        let Some(p) = self.real_current() else { return };
        if ask && self.s.confirm_delete {
            self.dialog = Some(Dialog::Delete { dont_ask: false });
            return;
        }
        match trash::delete(&p) {
            Ok(()) => {
                self.files.remove(self.idx);
                self.images.remove(&p);
                self.textures.retain(|(q, _), _| q != &p);
                self.thumbs.remove(&p);
                if self.files.is_empty() {
                    self.idx = 0;
                } else {
                    self.show_index(self.idx.min(self.files.len() - 1));
                }
                self.toast(ctx, "This item was moved to your Recycle bin.");
            }
            Err(e) => self.toast(ctx, format!("Sorry, we couldn't delete this item ({e})")),
        }
    }

    fn act_copy(&mut self, ctx: &egui::Context) {
        let Some(img) = self.current().and_then(|p| self.images.get(p)).cloned() else {
            return;
        };
        let r = arboard::Clipboard::new().and_then(|mut c| {
            c.set_image(arboard::ImageData {
                width: img.width() as usize,
                height: img.height() as usize,
                bytes: std::borrow::Cow::Borrowed(img.as_raw()),
            })
        });
        match r {
            Ok(()) => self.toast(ctx, "Copied to clipboard."),
            Err(e) => self.toast(ctx, format!("Couldn't copy: {e}")),
        }
    }

    fn act_copy_path(&mut self, ctx: &egui::Context) {
        if let Some(p) = self.real_current() {
            ctx.copy_text(p.display().to_string());
            self.toast(ctx, "Copied file path to clipboard");
        }
    }

    fn act_save_as(&mut self, ctx: &egui::Context) {
        let Some(p) = self.real_current() else { return };
        let Some(img) = self.images.get(&p).cloned() else {
            return;
        };
        let mut dlg = rfd::FileDialog::new()
            .set_title("Save as")
            .set_file_name(format!("{} copy.{}", stem(&p), ext_or(&p, "png")));
        if let Some(d) = p.parent() {
            dlg = dlg.set_directory(d);
        }
        for f in imaging::SAVE_FORMATS {
            dlg = dlg.add_filter(f.to_uppercase(), &[*f]);
        }
        if let Some(out) = dlg.save_file() {
            match imaging::save(
                &image::DynamicImage::ImageRgba8((*img).clone()),
                &out,
                self.s.jpeg_quality,
            ) {
                Ok(()) => self.toast(
                    ctx,
                    format!(
                        "\"{}\" is saved in the folder {}.",
                        file_name(&out),
                        out.parent()
                            .map(|d| d.display().to_string())
                            .unwrap_or_default()
                    ),
                ),
                Err(e) => self.toast(
                    ctx,
                    format!("\"{}\" could not be saved. {e}", file_name(&out)),
                ),
            }
        }
    }

    fn act_open_dialog(&mut self) {
        let mut dlg = rfd::FileDialog::new()
            .set_title("Open")
            .add_filter("Pictures", imaging::EXTENSIONS);
        if let Some(d) = self
            .real_current()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        {
            dlg = dlg.set_directory(d);
        }
        if let Some(f) = dlg.pick_file() {
            self.open(&f);
        }
    }

    fn act_fullscreen(&mut self, ctx: &egui::Context, on: bool) {
        self.fullscreen = on;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(on));
    }

    fn start_slideshow(&mut self, ctx: &egui::Context) {
        if self.files.is_empty() {
            return;
        }
        let order: Vec<usize> = (0..self.files.len()).collect();
        let pos = self.idx;
        let now = ctx.input(|i| i.time);
        let mut sl = Slide {
            order,
            pos,
            started: now,
            paused_at: None,
            motion: 0,
            prev: None,
            rng: 0x9e3779b97f4a7c15 ^ (now * 1000.0) as u64,
            was_fullscreen: self.fullscreen,
        };
        sl.motion = pick_motion(&mut sl.rng);
        self.slide = Some(sl);
        self.page = Page::Slideshow;
        self.act_fullscreen(ctx, true);
    }

    fn stop_slideshow(&mut self, ctx: &egui::Context) {
        if let Some(sl) = self.slide.take() {
            self.act_fullscreen(ctx, sl.was_fullscreen);
        }
        self.page = Page::Viewer;
    }

    // -------------------------------------------------------------- frame

    fn keys(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() || ctx.egui_wants_keyboard_input() {
            return;
        }
        let pressed = |k: Key, m: Modifiers| ctx.input_mut(|i| i.consume_key(m, k));
        if pressed(Key::ArrowRight, Modifiers::NONE) {
            self.step(1);
        }
        if pressed(Key::ArrowLeft, Modifiers::NONE) {
            self.step(-1);
        }
        if pressed(Key::Home, Modifiers::NONE) {
            self.show_index(0);
        }
        if pressed(Key::End, Modifiers::NONE) {
            self.show_index(usize::MAX);
        }
        if pressed(Key::Plus, Modifiers::COMMAND) || pressed(Key::Equals, Modifiers::COMMAND) {
            self.zoom_step(true);
        }
        if pressed(Key::Minus, Modifiers::COMMAND) {
            self.zoom_step(false);
        }
        if pressed(Key::Num0, Modifiers::COMMAND) {
            self.zoom_anchor = None;
            self.zoom = Some(self.fit_scale);
        }
        if pressed(Key::Num1, Modifiers::COMMAND) {
            self.zoom_anchor = None;
            self.zoom = Some(1.0 / ctx.pixels_per_point());
        }
        if pressed(Key::F11, Modifiers::NONE) {
            self.act_fullscreen(ctx, !self.fullscreen);
        }
        if pressed(Key::Escape, Modifiers::NONE) && self.fullscreen {
            self.act_fullscreen(ctx, false);
        }
        if pressed(Key::F, Modifiers::NONE) {
            self.s.filmstrip = !self.s.filmstrip;
            self.save_settings(ctx);
        }
        if pressed(Key::Enter, Modifiers::ALT) {
            self.info_open = !self.info_open;
        }
        if pressed(Key::R, Modifiers::COMMAND) {
            self.act_rotate(ctx);
        }
        if pressed(Key::Delete, Modifiers::NONE) {
            self.act_delete(ctx, true);
        }
        if pressed(Key::P, Modifiers::COMMAND) {
            if let Some(p) = self.real_current() {
                if let Err(e) = platform::print(&p) {
                    self.toast(ctx, e);
                }
            }
        }
        if pressed(Key::C, Modifiers::COMMAND | Modifiers::SHIFT) {
            self.act_copy_path(ctx);
        } else if pressed(Key::C, Modifiers::COMMAND) {
            self.act_copy(ctx);
        }
        // Photos: Save as is Ctrl+S (Ctrl+Shift+S kept as well)
        if pressed(Key::S, Modifiers::COMMAND | Modifiers::SHIFT) || pressed(Key::S, Modifiers::COMMAND) {
            self.act_save_as(ctx);
        }
        if pressed(Key::O, Modifiers::COMMAND) {
            self.act_open_dialog();
        }
        if pressed(Key::L, Modifiers::NONE) {
            if let Some(p) = self.real_current() {
                self.s.toggle_favourite(&p);
                self.save_settings(ctx);
            }
        }
        if pressed(Key::F5, Modifiers::NONE) {
            self.start_slideshow(ctx);
        }
        if pressed(Key::F2, Modifiers::NONE) {
            if let Some(p) = self.real_current() {
                self.dialog = Some(Dialog::Rename {
                    name: file_name(&p),
                    error: None,
                });
            }
        }
    }

    fn percent(&self, ppp: f32) -> f32 {
        self.last_scale * ppp * 100.0
    }

    fn zoom_step(&mut self, inward: bool) {
        let ppp = self.ppp;
        let cur = self.percent(ppp);
        let fit = self.fit_scale * ppp * 100.0;
        let max = imaging::ZOOM_MAX_PERCENT.max(fit);
        let mut cands: Vec<f32> = imaging::ZOOM_STEPS.to_vec();
        cands.push(fit);
        cands.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let next = if inward {
            cands
                .iter()
                .copied()
                .find(|&c| c > cur + 0.5)
                .unwrap_or(max)
                .min(max)
        } else {
            cands
                .iter()
                .rev()
                .copied()
                .find(|&c| c < cur - 0.5)
                .unwrap_or(imaging::ZOOM_MIN_PERCENT)
                .max(imaging::ZOOM_MIN_PERCENT)
        };
        self.set_percent(next);
    }

    fn set_percent(&mut self, p: f32) {
        self.zoom_anchor = None; // buttons and slider zoom about the middle of the view
        self.zoom = Some(p / 100.0 / self.ppp);
    }
}

/// `--live` (live preview): pictures arrive on stdin as frames
/// `b"IMGF"`, u32 LE path length, the UTF-8 path of the picture they replace, u32 width, u32 height, then
/// width × height RGBA bytes. Each frame replaces that picture at once (no file is read); the stream ends with the sender.
fn read_live(tx: Sender<Done>, ctx: egui::Context) {
    use std::io::Read;
    std::thread::spawn(move || {
        let mut input = std::io::BufReader::with_capacity(1 << 20, std::io::stdin().lock());
        let u32_at = |r: &mut dyn Read| -> Option<u32> {
            let mut b = [0u8; 4];
            r.read_exact(&mut b).ok()?;
            Some(u32::from_le_bytes(b))
        };
        loop {
            let mut magic = [0u8; 4];
            if input.read_exact(&mut magic).is_err() || &magic != b"IMGF" {
                return;
            }
            let Some(n) = u32_at(&mut input) else { return };
            let mut path = vec![0u8; n.min(1 << 16) as usize];
            if input.read_exact(&mut path).is_err() {
                return;
            }
            let (Some(w), Some(h)) = (u32_at(&mut input), u32_at(&mut input)) else { return };
            let len = w as usize * h as usize * 4;
            if w == 0 || h == 0 || len > 1 << 31 {
                return;
            }
            let mut px = vec![0u8; len];
            if input.read_exact(&mut px).is_err() {
                return;
            }
            let Some(img) = RgbaImage::from_raw(w, h, px) else { return };
            let p = PathBuf::from(String::from_utf8_lossy(&path).into_owned());
            if tx.send(Done::Live(p, Arc::new(img))).is_err() {
                return;
            }
            ctx.request_repaint();
        }
    });
}
