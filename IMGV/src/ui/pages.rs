//! File information pane, slideshow, settings page, dialogs and the toast.

use super::view::{accent_button, file_name, fit_rect, heading, pick_motion, stem};
use super::*;

enum After {
    Delete { dont_ask: bool },
    Renamed(PathBuf, PathBuf),
    Toast(String),
}

fn row(ui: &mut egui::Ui, label: &str, value: impl Into<String>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(label).weak());
        ui.label(value.into());
    });
}

fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style())
        .fill(ui.visuals().panel_fill)
        .corner_radius(6.0)
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        });
    ui.add_space(8.0);
}

fn motion_rect(base: Rect, motion: u8, t: f32) -> Rect {
    let t = t.clamp(0.0, 1.0);
    let (s, dx) = match motion {
        0 => (1.0 + 0.12 * t, 0.0),
        1 => (1.12 - 0.12 * t, 0.0),
        2 => (1.12, 0.04 - 0.08 * t),
        _ => (1.12, -0.04 + 0.08 * t),
    };
    Rect::from_center_size(
        base.center() + vec2(dx * base.width(), 0.0),
        base.size() * s,
    )
}

const RED: Color32 = Color32::from_rgb(0xe8, 0x4a, 0x4a);

impl App {
    pub(super) fn info_pane(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let Some(p) = self.current().cloned() else {
            return;
        };
        if self.info.as_ref().map(|(q, _)| q != &p).unwrap_or(true) {
            let img = self
                .images
                .get(&p)
                .map(|i| image::DynamicImage::ImageRgba8((**i).clone()));
            let mut info = imaging::info(&p, img.as_ref());
            if self.demo {
                info.folder = "Sample pictures".into();
            }
            self.info = Some((p.clone(), info));
        }
        if self.hist.as_ref().map(|(q, _)| q != &p).unwrap_or(true) {
            if let Some(img) = self.images.get(&p) {
                self.hist = Some((p.clone(), imaging::histogram(img)));
            }
        }
        let info = self.info.as_ref().unwrap().1.clone();
        let demo = self.demo;
        ui.horizontal(|ui| {
            ui.label(RichText::new("File information").size(18.0).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icons::button_sized(ui, Icon::Close, "Close file info", 30.0, false).clicked() {
                    self.info_open = false;
                }
            });
        });
        ui.add_space(6.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Label::new(RichText::new(&info.name).size(15.0).strong()).wrap());
                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                        ui.add_enabled_ui(!demo, |ui| {
                            if icons::button_sized(ui, Icon::Edit, "Edit file name", 26.0, false).clicked() {
                                self.dialog = Some(Dialog::Rename { name: info.name.clone(), error: None });
                            }
                        });
                    });
                });
                if let Some(d) = &info.date_taken {
                    row(ui, "Date taken", d.clone());
                }
                if let Some(m) = &info.modified {
                    row(ui, "Date modified", m.clone());
                }
            });
            card(ui, |ui| {
                heading(ui, "Size info");
                row(ui, "Dimensions", format!("{} x {} pixels ({:.1} MP)", info.width, info.height, info.megapixels));
                if info.file_size > 0 {
                    row(ui, "File size", imaging::human_size(info.file_size));
                }
                if info.bit_depth > 0 {
                    row(ui, "Bit depth", info.bit_depth.to_string());
                }
                if let Some(d) = &info.pixel_density {
                    row(ui, "Pixel density", d.clone());
                }
                row(ui, "Type", info.format.clone());
                ui.add_space(4.0);
                ui.add_enabled_ui(!demo, |ui| {
                    if ui.button("Resize image").clicked() {
                        self.open_resize();
                    }
                });
            });
            if info.device.is_some() || info.exposure_time.is_some() || info.manufacturer.is_some() {
                card(ui, |ui| {
                    heading(ui, "Device info");
                    for (k, v) in [
                        ("Manufacturer", &info.manufacturer),
                        ("Device", &info.device),
                        ("Exposure time", &info.exposure_time),
                        ("Aperture", &info.aperture),
                        ("ISO", &info.iso),
                        ("Focal length", &info.focal_length),
                        ("Exposure bias", &info.exposure_bias),
                    ] {
                        if let Some(v) = v {
                            row(ui, k, v.clone());
                        }
                    }
                });
            }
            if let Some((lat, lon)) = info.gps {
                card(ui, |ui| {
                    heading(ui, "Location");
                    row(ui, "Coordinates", format!("{lat:.5}, {lon:.5}"));
                    ui.hyperlink_to("Open in map", format!("https://www.openstreetmap.org/?mlat={lat}&mlon={lon}#map=15/{lat}/{lon}"));
                });
            }
            card(ui, |ui| {
                heading(ui, "Source and folder location");
                ui.add(egui::Label::new(RichText::new(&info.folder).weak()).wrap());
                ui.horizontal(|ui| {
                    ui.add_enabled_ui(!demo, |ui| {
                        if ui.button("Open Location").clicked() {
                            let _ = platform::show_in_folder(&p);
                        }
                        if ui.button("Copy Path").clicked() {
                            self.act_copy_path(&ctx);
                        }
                    });
                });
            });
            if let Some((_, h)) = self.hist.clone() {
                card(ui, |ui| {
                    const NAMES: [&str; 5] = ["All", "Red", "Green", "Blue", "Luminance"];
                    ui.horizontal(|ui| {
                        heading(ui, "Colour histogram");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            egui::ComboBox::from_id_salt("histch").width(96.0).selected_text(NAMES[self.hist_channel]).show_ui(ui, |ui| {
                                for (i, n) in NAMES.iter().enumerate() {
                                    ui.selectable_value(&mut self.hist_channel, i, *n);
                                }
                            });
                        });
                    });
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 110.0), Sense::hover());
                    draw_histogram(ui.painter(), r, &h, self.hist_channel, ui.visuals().dark_mode);
                });
            }
            if !info.extra.is_empty() {
                egui::CollapsingHeader::new("Additional information").default_open(false).show(ui, |ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.meta_search).hint_text("Search additional information").desired_width(f32::INFINITY));
                    let q = self.meta_search.to_lowercase();
                    let mut any = false;
                    for (k, v) in &info.extra {
                        if q.is_empty() || k.to_lowercase().contains(&q) || v.to_lowercase().contains(&q) {
                            row(ui, k, v.clone());
                            any = true;
                        }
                    }
                    if !any {
                        ui.label(RichText::new("No metadata matches your search").weak());
                    }
                });
            }
        });
    }

    // ------------------------------------------------------------ slideshow

    fn slide_next(&mut self, ctx: &egui::Context, d: isize) {
        let now = ctx.input(|i| i.time);
        let (pos, motion, n) = {
            let sl = self.slide.as_ref().unwrap();
            (sl.pos as isize, sl.motion, sl.order.len() as isize)
        };
        let next = pos + d;
        if next >= n && !self.s.slideshow_loop {
            self.stop_slideshow(ctx);
            return;
        }
        let next = next.rem_euclid(n) as usize;
        let cur_path = self.files[self.slide.as_ref().unwrap().order[pos as usize]].clone();
        let sl = self.slide.as_mut().unwrap();
        sl.prev = Some((cur_path.clone(), motion, now));
        sl.pos = next;
        sl.started = now;
        if sl.paused_at.is_some() {
            sl.paused_at = Some(now);
        }
        sl.motion = pick_motion(&mut sl.rng);
        let idx = sl.order[next];
        self.show_index(idx);
        if !self.demo {
            // keep the outgoing picture for the crossfade
            self.loader.wanted.lock().unwrap().insert(cur_path);
        }
    }

    pub(super) fn slideshow(&mut self, root: &mut egui::Ui) {
        let ctx = &root.ctx().clone();
        let now = ctx.input(|i| i.time);
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) || self.files.is_empty() {
            self.stop_slideshow(ctx);
            return;
        }
        let slide_s = imaging::SLIDE_MS as f64 / 1000.0;
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space)) {
            self.toggle_pause(now);
        }
        let mut advance: isize = 0;
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowRight)) {
            advance = 1;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowLeft)) {
            advance = -1;
        }
        {
            let sl = self.slide.as_ref().unwrap();
            if advance == 0 && sl.paused_at.is_none() && now - sl.started >= slide_s {
                advance = 1;
            }
        }
        if advance != 0 {
            self.slide_next(ctx, advance);
            if self.slide.is_none() {
                return;
            }
        }
        let show_controls =
            now - self.pointer_moved_at < 2.5 || self.slide.as_ref().unwrap().paused_at.is_some();
        let mut action = 0; // 1 prev, 2 pause, 3 next, 4 exit
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::BLACK))
            .show(root, |ui| {
                let rect = ui.max_rect();
                let painter = ui.painter_at(rect);
                let (elapsed, motion, prev, cur, paused) = {
                    let sl = self.slide.as_ref().unwrap();
                    (
                        (sl.paused_at.unwrap_or(now) - sl.started) as f32,
                        sl.motion,
                        sl.prev.clone(),
                        self.files[sl.order[sl.pos]].clone(),
                        sl.paused_at.is_some(),
                    )
                };
                let fade = if self.s.slideshow_transitions {
                    0.6
                } else {
                    0.0001
                };
                let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                let mut since = 1.0;
                if let Some((pp, pm, at)) = prev {
                    since = ((now - at) as f32 / fade).clamp(0.0, 1.0);
                    if since < 1.0 {
                        let dims = self
                            .images
                            .get(&pp)
                            .map(|i| (i.width() as f32, i.height() as f32));
                        if let (Some((w, h)), Some(tex)) = (dims, self.texture(ctx, &pp, false)) {
                            painter.image(
                                tex.id(),
                                motion_rect(fit_rect(rect, w, h), pm, 1.0),
                                uv,
                                Color32::WHITE.gamma_multiply(1.0 - since),
                            );
                        }
                    }
                }
                let dims = self
                    .images
                    .get(&cur)
                    .map(|i| (i.width() as f32, i.height() as f32));
                if let (Some((w, h)), Some(tex)) = (dims, self.texture(ctx, &cur, false)) {
                    painter.image(
                        tex.id(),
                        motion_rect(fit_rect(rect, w, h), motion, elapsed / slide_s as f32),
                        uv,
                        Color32::WHITE.gamma_multiply(since),
                    );
                } else if let Some(e) = self.errors.get(&cur) {
                    painter.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        e,
                        FontId::proportional(16.0),
                        Color32::GRAY,
                    );
                } else {
                    painter.text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        format!("{} is loading", file_name(&cur)),
                        FontId::proportional(16.0),
                        Color32::GRAY,
                    );
                }
                if show_controls {
                    painter.text(
                        rect.left_top() + vec2(24.0, 24.0),
                        Align2::LEFT_TOP,
                        file_name(&cur),
                        FontId::proportional(16.0),
                        Color32::WHITE,
                    );
                    let bar = Rect::from_center_size(
                        pos2(rect.center().x, rect.bottom() - 48.0),
                        vec2(300.0, 52.0),
                    );
                    painter.rect_filled(bar, 12.0, Color32::from_black_alpha(170));
                    let mut child = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(bar.shrink(8.0))
                            .layout(Layout::left_to_right(Align::Center)),
                    );
                    child.visuals_mut().override_text_color = Some(Color32::WHITE);
                    if icons::button(&mut child, Icon::Prev, "Previous Slide (Left Arrow)")
                        .clicked()
                    {
                        action = 1;
                    }
                    if icons::button(
                        &mut child,
                        if paused { Icon::Play } else { Icon::Pause },
                        if paused {
                            "Play (Space)"
                        } else {
                            "Pause (Space)"
                        },
                    )
                    .clicked()
                    {
                        action = 2;
                    }
                    if icons::button(&mut child, Icon::Next, "Next Slide (Right Arrow)").clicked() {
                        action = 3;
                    }
                    child.separator();
                    let tr = self.s.slideshow_transitions;
                    if icons::button_sized(&mut child, Icon::Transitions, "Transitions", 36.0, tr)
                        .clicked()
                    {
                        self.s.slideshow_transitions = !tr;
                        self.save_settings(ctx);
                    }
                    let lp = self.s.slideshow_loop;
                    if icons::button_sized(
                        &mut child,
                        Icon::Loop,
                        if lp {
                            "Disable Looping"
                        } else {
                            "Enable Looping"
                        },
                        36.0,
                        lp,
                    )
                    .clicked()
                    {
                        self.s.slideshow_loop = !lp;
                        self.save_settings(ctx);
                    }
                    child.separator();
                    if icons::button(&mut child, Icon::Close, "Exit Slideshow (Esc)").clicked() {
                        action = 4;
                    }
                } else {
                    ctx.set_cursor_icon(egui::CursorIcon::None);
                }
            });
        match action {
            1 => self.slide_next(ctx, -1),
            2 => self.toggle_pause(now),
            3 => self.slide_next(ctx, 1),
            4 => self.stop_slideshow(ctx),
            _ => {}
        }
        ctx.request_repaint();
    }

    fn toggle_pause(&mut self, now: f64) {
        if let Some(sl) = self.slide.as_mut() {
            match sl.paused_at.take() {
                Some(p) => sl.started += now - p,
                None => sl.paused_at = Some(now),
            }
        }
    }

    // ------------------------------------------------------------ settings

    /// Laid out like Photos' Settings page (captured 2026-11-23, checks/settings): a 48-px
    /// title bar, "Settings" with its gear, section headings and full-width cards 2 px apart
    /// (#323232 on #272727 with a #232323 outline): icon at 19 px, text at 59 px, the control
    /// 17 px from the right; switches read On / Off to their left; choices are filled
    /// drop-down buttons.
    pub(super) fn settings_page(&mut self, root: &mut egui::Ui) {
        let ctx = &root.ctx().clone();
        let mut changed = false;
        let mut msg: Option<Result<String, String>> = None;
        let mut back = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        let icon = self.app_icon_texture(ctx);
        egui::Panel::top("settings-title")
            .exact_size(48.0)
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(ctx.global_style().visuals.panel_fill))
            .show(root, |ui| {
                App::title_bar(
                    ui,
                    "",
                    |ui| {
                        back |= icons::button_sized(ui, Icon::Back, "Back", 40.0, false).clicked();
                        ui.add_space(4.0);
                        ui.add(egui::Image::new(&icon).fit_to_exact_size(vec2(20.0, 20.0)));
                        ui.add_space(6.0);
                        ui.label(RichText::new("IMGV").size(12.0));
                    },
                    |_| {},
                );
            });
        if back {
            self.page = Page::Viewer;
        }
        let page = settings_colors(ctx.global_style().visuals.dark_mode).0;
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(page).inner_margin(egui::Margin { left: 48, right: 36, top: 30, bottom: 0 })).show(root, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(24.0, 32.0), Sense::hover());
                if icons::has_font() {
                    icons::glyph_at(ui.painter(), r.center(), '\u{E713}', 22.0, ui.visuals().text_color());
                } else {
                    icons::paint(ui.painter(), r.shrink(4.0), Icon::Settings, ui.visuals().text_color());
                }
                ui.add_space(4.0);
                ui.label(RichText::new("Settings").size(28.0).strong());
            });
            ui.add_space(20.0);
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                ui.set_max_width(1000.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                let s = &mut self.s;
                section(ui, "Personalization");
                setting(ui, Icon::Palette, "App theme", "Select which app theme to display", |ui| {
                    let cur = match s.theme {
                        Theme::Light => 0,
                        Theme::Dark => 1,
                        Theme::System => 2,
                    };
                    if let Some(i) = dropdown(ui, "theme", &["Light", "Dark", "Windows default"], cur) {
                        s.theme = [Theme::Light, Theme::Dark, Theme::System][i];
                        changed = true;
                    }
                });
                setting(ui, Icon::Delete, "Ask for permission to delete photos", "Show a confirmation dialog when deleting items", |ui| {
                    changed |= toggle(ui, &mut s.confirm_delete);
                });
                setting(ui, Icon::Mouse, "Mouse Wheel", "Choose mouse wheel behavior when viewing a single file (Note: Ctrl + mouse wheel always zooms in or out)", |ui| {
                    if let Some(i) = dropdown(ui, "wheel", &["Zoom in or out", "View next or previous items"], (s.wheel == Wheel::Navigate) as usize) {
                        s.wheel = [Wheel::Zoom, Wheel::Navigate][i];
                        changed = true;
                    }
                });
                setting(ui, Icon::Picture, "Zoom preference", "Choose how to open and view photos that are smaller than your window", |ui| {
                    if let Some(i) = dropdown(ui, "small", &["View at actual size", "Zoom to fit in window"], (s.small_media == SmallMedia::Fit) as usize) {
                        s.small_media = [SmallMedia::ActualSize, SmallMedia::Fit][i];
                        changed = true;
                    }
                });
                setting(ui, Icon::Filmstrip, "Show filmstrip", "Show the other pictures of the folder under the picture", |ui| {
                    changed |= toggle(ui, &mut s.filmstrip);
                });
                section(ui, "Saving");
                setting(ui, Icon::Save, "JPEG quality", "Used when saving copies and resized pictures as JPEG", |ui| {
                    // the same Windows 11 slider as the zoom bar, value on its left
                    let mut q = s.jpeg_quality as f32;
                    if super::view::win_slider(ui, &mut q, 10.0, 100.0, 160.0).changed() {
                        s.jpeg_quality = q.round().clamp(10.0, 100.0) as u8;
                        changed = true;
                    }
                    ui.add_space(8.0);
                    ui.label(RichText::new(format!("{}%", s.jpeg_quality)).size(14.0));
                });
                section(ui, "System");
                setting(ui, Icon::Open, "Default image viewer", "Open pictures with IMGV when you double-click them", |ui| {
                    if filled_button(ui, "Remove").clicked() {
                        msg = Some(platform::unregister_default());
                    }
                    if accent_button(ui, "Set as default").clicked() {
                        msg = Some(platform::register_default());
                    }
                });
                let data = config::data_dir();
                let mode = if config::is_portable() { "Portable: settings are kept beside the program" } else { "Settings are kept in your user profile" };
                setting(ui, Icon::Folder, mode, &data.display().to_string(), |ui| {
                    if filled_button(ui, "Open folder").clicked() {
                        let _ = std::fs::create_dir_all(&data);
                        let _ = platform::show_in_folder(&data);
                    }
                });
                section(ui, "About");
                setting_with(ui, |ui| { ui.add(egui::Image::new(&icon).fit_to_exact_size(vec2(20.0, 20.0))); }, "IMGV", "Image viewer. MCP server: imgv mcp. Java apps: the imgv-java library.", |ui| {
                    ui.label(RichText::new(env!("CARGO_PKG_VERSION")).color(ui.visuals().weak_text_color()));
                });
                ui.add_space(24.0);
            });
        });
        if changed {
            self.save_settings(ctx);
        }
        if let Some(m) = msg {
            self.toast(ctx, m.unwrap_or_else(|e| e));
        }
    }

    // ------------------------------------------------------------ dialogs

    pub(super) fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(mut dlg) = self.dialog.take() else {
            return;
        };
        let mut keep = true;
        let mut after = None;
        let cur = self.real_current();
        let img = self.current().and_then(|p| self.images.get(p)).cloned();
        let enter = ctx.input(|i| i.key_pressed(Key::Enter));
        let esc = ctx.input(|i| i.key_pressed(Key::Escape));
        egui::Modal::new(egui::Id::unique("dialog")).show(ctx, |ui| {
            ui.set_width(420.0);
            match &mut dlg {
                Dialog::Delete { dont_ask } => {
                    ui.label(RichText::new("Delete this file?").size(20.0).strong());
                    ui.add_space(6.0);
                    ui.label("Are you sure you want to delete this file?");
                    ui.label(RichText::new("This item will be moved to your Recycle bin.").weak());
                    ui.add_space(6.0);
                    ui.checkbox(dont_ask, "Don't show this warning again");
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if accent_button(ui, "Delete").clicked() || enter {
                            after = Some(After::Delete {
                                dont_ask: *dont_ask,
                            });
                            keep = false;
                        }
                        if ui
                            .add_sized([120.0, 32.0], egui::Button::new("Cancel"))
                            .clicked()
                            || esc
                        {
                            keep = false;
                        }
                    });
                }
                Dialog::Rename { name, error } => {
                    ui.label(RichText::new("Rename").size(20.0).strong());
                    ui.add_space(6.0);
                    ui.add(egui::TextEdit::singleline(name).desired_width(f32::INFINITY))
                        .request_focus();
                    if let Some(e) = error {
                        ui.colored_label(RED, e.as_str());
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if accent_button(ui, "Rename").clicked() || enter {
                            if let Some(p) = &cur {
                                match imaging::rename(p, name) {
                                    Ok(np) => {
                                        after = Some(After::Renamed(p.clone(), np));
                                        keep = false;
                                    }
                                    Err(e) => *error = Some(e),
                                }
                            }
                        }
                        if ui
                            .add_sized([120.0, 32.0], egui::Button::new("Cancel"))
                            .clicked()
                            || esc
                        {
                            keep = false;
                        }
                    });
                }
                Dialog::Resize(rd) => {
                    let (Some(p), Some(img)) = (cur.clone(), img.clone()) else {
                        keep = false;
                        return;
                    };
                    resize_dialog(ui, rd, &p, &img, &mut keep, &mut after, esc);
                }
            }
        });
        if keep {
            self.dialog = Some(dlg);
        }
        match after {
            Some(After::Delete { dont_ask }) => {
                if dont_ask {
                    self.s.confirm_delete = false;
                    self.save_settings(ctx);
                }
                self.act_delete(ctx, false);
            }
            Some(After::Renamed(old, new)) => {
                if let Some(i) = self.files.iter().position(|f| *f == old) {
                    self.files[i] = new.clone();
                }
                if let Some(img) = self.images.remove(&old) {
                    self.images.insert(new.clone(), img);
                }
                self.textures.retain(|(q, _), _| q != &old);
                self.thumbs.remove(&old);
                self.info = None;
                self.hist = None;
                if self.s.is_favourite(&old) {
                    self.s.toggle_favourite(&old);
                    self.s.toggle_favourite(&new);
                    self.save_settings(ctx);
                }
                self.toast(ctx, format!("Renamed to \"{}\"", file_name(&new)));
            }
            Some(After::Toast(m)) => self.toast(ctx, m),
            None => {}
        }
    }

    pub(super) fn draw_toast(&mut self, ctx: &egui::Context) {
        let Some((msg, at)) = self.toast.clone() else {
            return;
        };
        if ctx.input(|i| i.time) - at > 3.5 {
            self.toast = None;
            return;
        }
        ctx.request_repaint();
        egui::Area::new(egui::Id::unique("toast"))
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -150.0))
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(16, 10))
                    .show(ui, |ui| {
                        ui.set_max_width(520.0);
                        ui.label(msg);
                    });
            });
    }
}

fn resize_dialog(
    ui: &mut egui::Ui,
    rd: &mut ResizeDlg,
    p: &Path,
    img: &RgbaImage,
    keep: &mut bool,
    after: &mut Option<After>,
    esc: bool,
) {
    let (w0, h0) = (img.width() as f64, img.height() as f64);
    ui.label(RichText::new("Resize image").size(20.0).strong());
    ui.label(
        RichText::new(format!(
            "Current: {} x {} pixels",
            img.width(),
            img.height()
        ))
        .weak(),
    );
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if ui
            .radio(!rd.percent, "Pixels")
            .on_hover_text("Width and height are in pixel units")
            .clicked()
            && rd.percent
        {
            rd.percent = false;
            rd.w = img.width().to_string();
            rd.h = img.height().to_string();
        }
        if ui
            .radio(rd.percent, "Percentage")
            .on_hover_text("Width and height are in percentage units")
            .clicked()
            && !rd.percent
        {
            rd.percent = true;
            rd.w = "100".into();
            rd.h = "100".into();
        }
    });
    ui.horizontal(|ui| {
        ui.label("Width");
        let rw = ui.add(egui::TextEdit::singleline(&mut rd.w).desired_width(90.0));
        ui.label("Height");
        let rh = ui.add(egui::TextEdit::singleline(&mut rd.h).desired_width(90.0));
        // the aspect ratio is always kept
        if rw.changed() {
            if let Ok(v) = rd.w.trim().parse::<f64>() {
                rd.h = if rd.percent {
                    format!("{v}")
                } else {
                    format!("{}", (v * h0 / w0).round())
                };
            }
        }
        if rh.changed() {
            if let Ok(v) = rd.h.trim().parse::<f64>() {
                rd.w = if rd.percent {
                    format!("{v}")
                } else {
                    format!("{}", (v * w0 / h0).round())
                };
            }
        }
    });
    ui.label(
        RichText::new("Aspect ratio is maintained")
            .weak()
            .size(12.0),
    );
    let target = rd.w.trim().parse::<f64>().ok().map(|v| {
        if rd.percent {
            ((w0 * v / 100.0).round(), (h0 * v / 100.0).round())
        } else {
            (v.round(), (v * h0 / w0).round())
        }
    });
    ui.horizontal(|ui| {
        ui.label("File type");
        egui::ComboBox::from_id_salt("rsfmt")
            .selected_text(imaging::SAVE_FORMATS[rd.format].to_uppercase())
            .show_ui(ui, |ui| {
                for (i, f) in imaging::SAVE_FORMATS.iter().enumerate() {
                    ui.selectable_value(&mut rd.format, i, f.to_uppercase());
                }
            });
    });
    if imaging::SAVE_FORMATS[rd.format] == "jpg" {
        ui.add(
            egui::Slider::new(&mut rd.quality, 10..=100)
                .text("Quality")
                .suffix("%"),
        );
    }
    let mut ok = None;
    match target {
        Some((w, h))
            if w >= 1.0
                && h >= 1.0
                && w <= imaging::MAX_SIDE as f64
                && h <= imaging::MAX_SIDE as f64 =>
        {
            ui.label(format!("New: {w} x {h} pixels"));
            if w > w0 {
                ui.colored_label(
                    Color32::from_rgb(0xd8, 0x9b, 0x2b),
                    "Scaling up may result in quality loss.",
                );
            }
            ok = Some((w as u32, h as u32));
        }
        Some(_) => {
            ui.colored_label(
                RED,
                format!("Maximum resolution is {0} x {0} pixels.", imaging::MAX_SIDE),
            );
        }
        None => {
            ui.colored_label(RED, "Invalid number.");
        }
    }
    if let Some(e) = &rd.error {
        ui.colored_label(RED, e.as_str());
    }
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        let save = ui
            .add_enabled_ui(ok.is_some(), |ui| accent_button(ui, "Save"))
            .inner;
        if save.clicked() {
            let (w, h) = ok.unwrap();
            let fmt = imaging::SAVE_FORMATS[rd.format];
            let mut fd = rfd::FileDialog::new()
                .set_title("Save resized image")
                .set_file_name(format!("{}_{}x{}.{}", stem(p), w, h, fmt))
                .add_filter(fmt.to_uppercase(), &[fmt]);
            if let Some(d) = p.parent() {
                fd = fd.set_directory(d);
            }
            if let Some(out) = fd.save_file() {
                let res = imaging::resize(&image::DynamicImage::ImageRgba8(img.clone()), w, h);
                match imaging::save(&res, &out, rd.quality) {
                    Ok(()) => {
                        *keep = false;
                        *after = Some(After::Toast(format!(
                            "\"{}\" is saved in the folder {}.",
                            file_name(&out),
                            out.parent()
                                .map(|d| d.display().to_string())
                                .unwrap_or_default()
                        )));
                    }
                    Err(e) => rd.error = Some(e),
                }
            }
        }
        if ui
            .add_sized([120.0, 32.0], egui::Button::new("Cancel"))
            .clicked()
            || esc
        {
            *keep = false;
        }
    });
}

/// (page, card, card outline) as measured on Photos' Settings page; light values estimated.
fn settings_colors(dark: bool) -> (Color32, Color32, Color32) {
    if dark {
        (Color32::from_rgb(0x27, 0x27, 0x27), Color32::from_rgb(0x32, 0x32, 0x32), Color32::from_rgb(0x23, 0x23, 0x23))
    } else {
        (Color32::from_rgb(0xf9, 0xf9, 0xf9), Color32::from_rgb(0xff, 0xff, 0xff), Color32::from_rgb(0xe5, 0xe5, 0xe5))
    }
}

fn section(ui: &mut egui::Ui, text: &str) {
    ui.add_space(14.0);
    ui.label(RichText::new(text).size(14.0).strong());
    ui.add_space(6.0);
}

fn setting(ui: &mut egui::Ui, icon: Icon, title: &str, desc: &str, control: impl FnOnce(&mut egui::Ui)) {
    let ink = ui.visuals().text_color();
    setting_with(
        ui,
        |ui| {
            let (r, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
            icons::paint(ui.painter(), r, icon, ink);
        },
        title,
        desc,
        control,
    );
}

fn setting_with(ui: &mut egui::Ui, icon: impl FnOnce(&mut egui::Ui), title: &str, desc: &str, control: impl FnOnce(&mut egui::Ui)) {
    let (_, card, edge) = settings_colors(ui.visuals().dark_mode);
    egui::Frame::NONE
        .fill(card)
        .stroke(Stroke::new(1.0, edge))
        .corner_radius(4.0)
        .inner_margin(egui::Margin { left: 19, right: 17, top: 14, bottom: 14 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.set_min_height(40.0);
                icon(ui);
                ui.add_space(20.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.set_max_width((ui.available_width() - 300.0).max(200.0));
                    ui.label(RichText::new(title).size(14.0));
                    if !desc.is_empty() {
                        ui.add(egui::Label::new(RichText::new(desc).size(12.0).color(ui.visuals().weak_text_color())).wrap());
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), control);
            });
        });
}

/// Photos' control face: #3e3e3e with a lighter 1-px edge (#444444) in dark, measured on its
/// drop-down buttons; used for every plain settings button so they all match.
fn control_face(dark: bool, hovered: bool) -> (Color32, Color32) {
    match (dark, hovered) {
        (true, false) => (Color32::from_rgb(0x3e, 0x3e, 0x3e), Color32::from_rgb(0x44, 0x44, 0x44)),
        (true, true) => (Color32::from_rgb(0x45, 0x45, 0x45), Color32::from_rgb(0x4b, 0x4b, 0x4b)),
        (false, false) => (Color32::from_rgb(0xfb, 0xfb, 0xfb), Color32::from_rgb(0xe5, 0xe5, 0xe5)),
        (false, true) => (Color32::from_rgb(0xf6, 0xf6, 0xf6), Color32::from_rgb(0xe5, 0xe5, 0xe5)),
    }
}

/// A plain settings button in the drop-downs' style.
fn filled_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let v = ui.visuals();
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(14.0), v.text_color());
    let (rect, r) = ui.allocate_exact_size(vec2(galley.size().x + 24.0, 32.0), Sense::click());
    let (face, top) = control_face(ui.visuals().dark_mode, r.hovered());
    ui.painter().rect(rect, 4.0, face, Stroke::new(1.0, top), egui::StrokeKind::Inside);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, ui.visuals().text_color());
    r
}

/// A filled button showing the current choice and a chevron, opening the list (WinUI DropDownButton).
fn dropdown(ui: &mut egui::Ui, id: &str, items: &[&str], current: usize) -> Option<usize> {
    let text = items[current];
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(14.0), ui.visuals().text_color());
    let (rect, r) = ui.allocate_exact_size(vec2(galley.size().x + 50.0, 32.0), Sense::click());
    let v = ui.visuals();
    let (face, top) = control_face(v.dark_mode, r.hovered());
    ui.painter().rect(rect, 4.0, face, Stroke::new(1.0, top), egui::StrokeKind::Inside);
    ui.painter().galley(pos2(rect.left() + 12.0, rect.center().y - galley.size().y / 2.0), galley, v.text_color());
    let c = pos2(rect.right() - 18.0, rect.center().y);
    if icons::has_font() {
        icons::glyph_at(ui.painter(), c, '\u{E70D}', 12.0, v.text_color());
    } else {
        ui.painter().add(egui::Shape::line(vec![c + vec2(-4.0, -2.0), c + vec2(0.0, 2.0), c + vec2(4.0, -2.0)], Stroke::new(1.0, v.text_color())));
    }
    let mut picked = None;
    egui::Popup::menu(&r).id(egui::Id::unique(("dropdown", id))).show(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let w = items.iter().map(|s| ui.painter().layout_no_wrap(s.to_string(), FontId::proportional(14.0), Color32::WHITE).size().x).fold(0.0, f32::max) + 60.0;
        for (i, item) in items.iter().enumerate() {
            if icons::menu_choice(ui, item, i == current, w).clicked() {
                picked = Some(i);
                ui.close();
            }
        }
    });
    picked.filter(|&i| i != current)
}

/// Windows 11 toggle switch with its On / Off text on the left (as in Photos).
fn toggle(ui: &mut egui::Ui, on: &mut bool) -> bool {
    // right-to-left layout: the switch first, then the text that sits left of it
    let (rect, mut resp) = ui.allocate_exact_size(vec2(40.0, 20.0), Sense::click());
    ui.add_space(6.0);
    ui.label(RichText::new(if *on { "On" } else { "Off" }).size(14.0));
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let v = ui.visuals();
    let accent = v.selection.bg_fill;
    let off_ink = if v.dark_mode { Color32::from_gray(0xcf) } else { Color32::from_gray(0x5c) };
    if *on {
        ui.painter().rect(rect, 10.0, accent, Stroke::new(1.0, accent), egui::StrokeKind::Inside);
    } else {
        ui.painter().rect(rect, 10.0, Color32::TRANSPARENT, Stroke::new(1.0, off_ink), egui::StrokeKind::Inside);
    }
    let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, t);
    let knob = if *on { if v.dark_mode { Color32::BLACK } else { Color32::WHITE } } else { off_ink };
    let rad = if resp.hovered() { 7.0 } else { 6.0 };
    ui.painter().circle_filled(pos2(x, rect.center().y), rad, knob);
    resp.changed()
}

fn draw_histogram(p: &egui::Painter, r: Rect, h: &[[u32; 256]; 4], ch: usize, dark: bool) {
    p.rect_filled(
        r,
        4.0,
        if dark {
            Color32::from_gray(24)
        } else {
            Color32::from_gray(236)
        },
    );
    let chans: Vec<(usize, Color32)> = match ch {
        1 => vec![(0, Color32::from_rgb(230, 60, 60))],
        2 => vec![(1, Color32::from_rgb(60, 200, 90))],
        3 => vec![(2, Color32::from_rgb(70, 130, 240))],
        4 => vec![(
            3,
            if dark {
                Color32::from_gray(220)
            } else {
                Color32::from_gray(60)
            },
        )],
        _ => vec![
            (0, Color32::from_rgb(230, 60, 60)),
            (1, Color32::from_rgb(60, 200, 90)),
            (2, Color32::from_rgb(70, 130, 240)),
        ],
    };
    let max = chans
        .iter()
        .flat_map(|(c, _)| h[*c][1..255].iter())
        .copied()
        .max()
        .unwrap_or(1)
        .max(1) as f32;
    for (c, col) in chans {
        let pts: Vec<Pos2> = (0..256)
            .map(|i| {
                pos2(
                    r.left() + r.width() * i as f32 / 255.0,
                    r.bottom() - r.height() * (h[c][i] as f32 / max).min(1.0).sqrt(),
                )
            })
            .collect();
        for w in pts.windows(2) {
            p.add(egui::Shape::convex_polygon(
                vec![
                    w[0],
                    w[1],
                    pos2(w[1].x, r.bottom()),
                    pos2(w[0].x, r.bottom()),
                ],
                col.gamma_multiply(0.25),
                Stroke::NONE,
            ));
        }
        p.add(egui::Shape::line(pts, Stroke::new(1.2, col)));
    }
}
