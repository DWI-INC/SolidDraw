//! The window around the drawing: title bar with the quick access buttons, tab strip, Datei menu,
//! ribbon, status bar, and what happens when the window closes.

use super::draft2d::{catalog::PAGES, D2Page, PlotDlg};
use super::icons::{self, Icon};
use super::ribbon::{drop_menu, icon_button, menu_row, menu_sep, tab_button, theme::*, tri};
use super::themes::Theme;
use super::ui::Background;
use super::*;
use crate::draft;
use eframe::egui::{pos2, vec2, Align2, Color32, FontId, Rect, Response, RichText, Sense, Stroke, StrokeKind};

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.frame(ctx);
    }

    fn save(&mut self, st: &mut dyn eframe::Storage) {
        // demo scenes and screenshots never overwrite the user's settings
        if !demo::running() {
            for (k, v) in self.prefs() {
                st.set_string(k, v);
            }
        }
    }

    fn persist_egui_memory(&self) -> bool {
        !demo::running()
    }
}

impl App {
    /// One frame of the whole window.
    pub fn frame(&mut self, ctx: &egui::Context) {
        let asking = !self.questions.is_empty();
        self.question_keys(ctx);
        dlgkit::begin_frame(ctx);
        self.close_tick(ctx);
        // files opened from Finder (double-click, "Öffnen mit", Dock), the command line, or dropped
        let dropped = ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone()));
        for p in crate::macos_open::take().into_iter().chain(dropped) {
            self.open_file(&p);
        }
        if !asking {
            if self.file_menu && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
                self.file_menu = false;
            }
            self.d2_shortcuts(ctx);
        }
        self.set_title(ctx, format!("{} (Aktiv) - SolidDraw", self.d2.title()));
        self.title_bar(ctx);
        self.tab_strip(ctx);
        if !self.ribbon_min {
            egui::TopBottomPanel::top("ribbon").frame(egui::Frame::NONE.fill(RIB_TOP).inner_margin(egui::Margin::symmetric(4, 3))).show(ctx, |ui| {
                self.d2_ribbon(ui);
                let r = ui.max_rect();
                ui.painter().line_segment([pos2(r.left() - 4.0, r.bottom() + 2.5), pos2(r.right() + 4.0, r.bottom() + 2.5)], Stroke::new(1.0_f32, BORDER));
            });
        }
        self.status_bar(ctx);
        if self.show_nav {
            egui::SidePanel::left("navigator")
                .resizable(true)
                .default_width(300.0)
                .width_range(220.0..=620.0)
                .frame(egui::Frame::NONE.fill(PANEL_BG).inner_margin(egui::Margin { left: 4, right: 4, top: 0, bottom: 4 }))
                .show(ctx, |ui| self.d2_panel(ui));
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| self.d2_viewport(ui));
        self.file_menu_ui(ctx);
        self.messages_ui(ctx);
        self.question_ui(ctx);
        ui::hand_cursor(ctx);
        self.demo_tick(ctx);
    }

    // ------------------------------------------------------------------ closing

    /// ⌘W, ⌘Q, the red button and Datei ▸ Beenden: asks about unsaved changes, then closes.
    fn close_tick(&mut self, ctx: &egui::Context) {
        let quit = crate::macos_open::take_quit();
        let close = ctx.input(|i| i.viewport().close_requested());
        let key = self.questions.is_empty() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::W));
        if !(quit || close || key) || self.close_confirmed || demo::running() {
            return;
        }
        if close && !draft::dirty(&self.d2.s) {
            self.close_confirmed = true;
            return;
        }
        if close {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        // asked from the Dock, the window may be minimised or behind others
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        if self.questions.is_empty() {
            let ctx = ctx.clone();
            self.d2_discard_then(move |app| {
                app.close_confirmed = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            });
        }
    }

    // ------------------------------------------------------------------ title bar

    fn title_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("titlebar").exact_height(34.0).frame(egui::Frame::NONE.fill(TITLE_BG)).show(ctx, |ui| {
            let rect = ui.max_rect();
            let drag = ui.interact(rect, egui::Id::new("titlebar_drag"), Sense::click_and_drag());
            ui::no_hand(ui.ctx(), drag.id);
            if drag.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if drag.double_clicked() {
                let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
            }
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, format!("{} (Aktiv) - SolidDraw", self.d2.title()), FontId::proportional(14.0), TEXT);
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                // the window's own three buttons (they are gone in full screen)
                let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                ui.add_space(if cfg!(target_os = "macos") && !full { 78.0 } else { 10.0 });
                let (brand, _) = ui.allocate_exact_size(vec2(106.0, 24.0), Sense::hover());
                self.paint_brand(ui, brand);
                ui.add_space(6.0);
                if icon_button(ui, Icon::New, &format!("Neu ({})", ui::keys("⌘N")), true, false, 18.0).clicked() {
                    let n = self.d2_next_name();
                    self.d2_new(&n);
                }
                if icon_button(ui, Icon::Open, &format!("Öffnen ({})", ui::keys("⌘O")), true, false, 18.0).clicked() {
                    self.d2_open_dialog();
                }
                if icon_button(ui, Icon::Save, &format!("Speichern ({})", ui::keys("⌘S")), true, false, 18.0).clicked() {
                    self.d2_save(false);
                }
                if icon_button(ui, Icon::Pdf, &format!("Plotten: PDF, PNG, SVG ({})", ui::keys("⌘P")), true, false, 18.0).clicked() {
                    self.d2.plot = Some(PlotDlg::default());
                }
                if icon_button(ui, Icon::Undo, &format!("Rückgängig ({})", ui::keys("⌘Z")), true, false, 18.0).clicked() {
                    self.d2_undo(false);
                }
                if icon_button(ui, Icon::Redo, &format!("Wiederholen ({})", ui::keys("⇧⌘Z")), true, false, 18.0).clicked() {
                    self.d2_undo(true);
                }
            });
        });
    }

    fn paint_brand(&mut self, ui: &egui::Ui, r: Rect) {
        let texture = self.brand_icon.get_or_insert_with(|| {
            let pixels = crate::icon::render_icon(64);
            ui.ctx().load_texture("SolidDraw", egui::ColorImage::from_rgba_unmultiplied([64, 64], &pixels), egui::TextureOptions::LINEAR)
        });
        let mark = Rect::from_center_size(r.left_center() + vec2(11.0, 0.0), vec2(22.0, 22.0));
        egui::Image::new(&*texture).paint_at(ui, mark);
        ui.painter().text(mark.right_center() + vec2(5.0, 0.0), Align2::LEFT_CENTER, "SolidDraw", FontId::proportional(17.0), TEXT);
    }

    // ------------------------------------------------------------------ tab strip

    fn tab_strip(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("tabs").exact_height(32.0).frame(egui::Frame::NONE.fill(TAB_BG)).show(ctx, |ui| {
            let full = ui.max_rect();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let (r, resp) = ui.allocate_exact_size(vec2(78.0, 32.0), Sense::click());
                let lit = if self.file_menu { 1.0 } else { anim::hover(&resp, true) };
                ui.painter().rect_filled(r, 0.0, anim::mix(themes::file_tab(), themes::tint(Color32::from_rgb(110, 202, 78)), lit));
                ui.painter().text(r.center(), Align2::CENTER_CENTER, "Datei", FontId::proportional(14.0), Color32::WHITE);
                if resp.clicked() {
                    self.file_menu = !self.file_menu;
                }
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("file_anchor"), pos2(r.left(), full.bottom())));
                // tabs get narrower with the window
                let font = FontId::proportional(14.0);
                let text: f32 = PAGES.iter().map(|(_, l)| ui.fonts(|f| f.layout_no_wrap(l.to_string(), font.clone(), TEXT).size().x)).sum();
                let pad = ((full.width() - 78.0 - 130.0 - text) / PAGES.len() as f32).clamp(6.0, 44.0);
                for &(page, label) in PAGES {
                    if tab_button(ui, label, self.d2.page == page && !self.ribbon_min, pad).clicked() {
                        self.d2.page = page;
                        self.ribbon_min = false;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| self.tab_strip_buttons(ui));
            });
        });
    }

    fn tab_strip_buttons(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.add_space(8.0);
        let white = Color32::from_rgb(236, 238, 238);
        let chrome = |ui: &mut egui::Ui, tip: &str, draw: &dyn Fn(&egui::Painter, egui::Pos2)| -> Response {
            let (r, resp) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
            anim::hover_fill(ui.painter(), r.shrink(2.0), 2.0, &resp, true, TAB_HOVER);
            draw(ui.painter(), r.center());
            resp.on_hover_text(tip)
        };
        let look = chrome(ui, "Darstellung", &|p, c| tri(p, c, white));
        drop_menu(ui, "look", &look, |ui| {
            ui.set_min_width(210.0);
            for t in Theme::ALL {
                if menu_row(ui, None, &format!("Farben: {}", t.name()), "", true, themes::shown() == t).clicked() {
                    themes::show(t);
                }
            }
            menu_sep(ui);
            if menu_row(ui, Some(Icon::BgWhite), "Weißes Papier", "", true, self.d2.paper).clicked() {
                self.d2.paper = true;
            }
            for (icon, label, bg) in [(Icon::BgStd, "Hintergrund Standard", Background::Standard), (Icon::BgDark, "Hintergrund Dunkel", Background::Dark)] {
                if menu_row(ui, Some(icon), label, "", true, !self.d2.paper && self.bg == bg).clicked() {
                    self.bg = bg;
                    self.d2.paper = false;
                }
            }
        });
        let search = chrome(ui, "Befehl suchen (alle Befehle)", &|p, c| {
            p.circle_stroke(c + vec2(-2.0, -2.0), 5.0, Stroke::new(2.0_f32, white));
            p.line_segment([c + vec2(1.8, 1.8), c + vec2(6.5, 6.5)], Stroke::new(2.4_f32, white));
        });
        if search.clicked() {
            self.d2.browser = if self.d2.browser.is_some() { None } else { Some(String::new()) };
        }
        let min = self.ribbon_min;
        let fold = chrome(ui, if min { "Menüband maximieren" } else { "Menüband minimieren" }, &|p, c| {
            let y = if min { 3.0 } else { -3.0 };
            p.add(egui::Shape::line(vec![c + vec2(-6.0, -y), c + vec2(0.0, y), c + vec2(6.0, -y)], Stroke::new(2.4_f32, white)));
        });
        if fold.clicked() {
            self.ribbon_min = !min;
        }
    }

    // ------------------------------------------------------------------ Datei menu

    fn file_menu_ui(&mut self, ctx: &egui::Context) {
        if !self.file_menu {
            return;
        }
        let anchor: egui::Pos2 = ctx.data(|d| d.get_temp(egui::Id::new("file_anchor"))).unwrap_or(pos2(6.0, 66.0));
        let mut then: Option<Box<dyn FnOnce(&mut App, &egui::Context)>> = None;
        let area = egui::Area::new(egui::Id::new("file_menu")).fixed_pos(anchor).order(egui::Order::Foreground).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).fill(Color32::WHITE).inner_margin(0.0).corner_radius(3.0).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    egui::Frame::NONE.fill(PANEL_BG).inner_margin(6.0).show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(256.0);
                            ui.spacing_mut().item_spacing.y = 1.0;
                            if file_item(ui, Icon::New, "Neu", "⌘N") {
                                then = Some(Box::new(|app, _| {
                                    let n = app.d2_next_name();
                                    app.d2_new(&n)
                                }));
                            }
                            if file_item(ui, Icon::Open, "Öffnen …", "⌘O") {
                                then = Some(Box::new(|app, _| app.d2_open_dialog()));
                            }
                            if file_item(ui, Icon::Fab2d, "Beispielzeichnung", "") {
                                then = Some(Box::new(|app, _| app.open_sample()));
                            }
                            ui.separator();
                            if file_item(ui, Icon::Save, "Speichern", "⌘S") {
                                then = Some(Box::new(|app, _| app.d2_save(false)));
                            }
                            if file_item(ui, Icon::SaveAs, "Speichern unter …", "⇧⌘S") {
                                then = Some(Box::new(|app, _| app.d2_save(true)));
                            }
                            if file_item(ui, Icon::Pdf, "Plotten (PDF, PNG, SVG) …", "⌘P") {
                                then = Some(Box::new(|app, _| app.d2.plot = Some(PlotDlg::default())));
                            }
                            if files::SOLIDWORK_LINK && file_item(ui, Icon::Export, "In SolidWork öffnen", "") {
                                then = Some(Box::new(|app, _| app.d2_to_solidwork()));
                            }
                            ui.separator();
                            if file_item(ui, Icon::Close, "Zeichnung schließen", "") {
                                then = Some(Box::new(|app, _| app.d2_close()));
                            }
                            if file_item(ui, Icon::Exit, "Beenden", "⌘Q") {
                                then = Some(Box::new(|_, ctx| ctx.send_viewport_cmd(egui::ViewportCommand::Close)));
                            }
                        });
                    });
                    egui::Frame::NONE.inner_margin(12.0).show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(300.0);
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.label(RichText::new("Zuletzt geöffnete Dateien").strong().size(13.0));
                            ui.separator();
                            if self.recent.is_empty() {
                                ui.label(RichText::new("Keine zuletzt geöffneten Dateien").color(LABEL));
                            }
                            for (i, p) in self.recent.iter().enumerate() {
                                let text = RichText::new(format!("{}  {}", i + 1, recent_label(&self.recent, p))).size(12.5);
                                if ui.add(egui::Button::new(text).frame(false).truncate()).on_hover_text(p.display().to_string()).clicked() {
                                    let p = p.clone();
                                    then = Some(Box::new(move |app, _| app.open_file(&p)));
                                }
                            }
                        });
                    });
                });
            });
        });
        // a click anywhere else closes the menu (the Datei tab does that itself)
        let outside = ctx.input(|i| i.pointer.any_pressed().then(|| i.pointer.interact_pos()).flatten()).is_some_and(|p| {
            let tab = Rect::from_min_max(pos2(anchor.x, anchor.y - 32.0), pos2(anchor.x + 78.0, anchor.y));
            !area.response.rect.contains(p) && !tab.contains(p)
        });
        if outside || then.is_some() {
            self.file_menu = false;
        }
        if let Some(f) = then {
            f(self, ctx);
        }
    }

    /// The sample drawing, as a new one without a file.
    pub fn open_sample(&mut self) {
        self.d2_discard_then(|app| {
            app.d2.set_session(draft::demo_session());
            app.d2.path = None;
            app.d2.page = D2Page::Start;
            app.say("Beispielzeichnung geöffnet.", MsgKind::Info);
        });
    }

    // ------------------------------------------------------------------ status bar

    fn status_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status").exact_height(32.0).frame(egui::Frame::NONE.fill(STATUS_BG).inner_margin(egui::Margin::symmetric(4, 2))).show(ctx, |ui| {
            let r = ui.max_rect();
            ui.painter().line_segment([r.left_top() - vec2(4.0, 2.0), r.right_top() + vec2(4.0, -2.0)], Stroke::new(1.0_f32, BORDER));
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                if icon_button(ui, Icon::TreeTab, "Navigator ein-/ausblenden", true, self.show_nav, 18.0).clicked() {
                    self.show_nav = !self.show_nav;
                }
                let full = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                if icon_button(ui, Icon::FullScreen, "Vollbild", true, full, 18.0).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!full));
                }
                let (sep, _) = ui.allocate_exact_size(vec2(9.0, 24.0), Sense::hover());
                ui.painter().line_segment([sep.center_top(), sep.center_bottom()], Stroke::new(1.0_f32, SEP));
                let Some(m) = self.messages.last() else { return };
                // a new message lights up for a moment, so it is noticed without looking for it
                let key = {
                    use std::hash::{Hash, Hasher};
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    (self.messages.len(), &m.text).hash(&mut h);
                    h.finish()
                };
                let shown = anim::since_change(ui.ctx(), egui::Id::new("status_msg"), key, 0.7);
                let glow = ui.painter().add(egui::Shape::Noop);
                let row = ui.add(egui::Label::new(message_text(m)).truncate().sense(Sense::click()));
                if shown < 1.0 {
                    ui.painter().set(glow, egui::Shape::rect_filled(row.rect.expand2(vec2(4.0, 2.0)), 3.0, message_color(m.kind).gamma_multiply(0.22 * (1.0 - shown))));
                }
                if row.on_hover_text("Klicken für das Meldungsprotokoll").clicked() {
                    self.show_messages = !self.show_messages;
                }
            });
        });
    }

    fn messages_ui(&mut self, ctx: &egui::Context) {
        if !self.show_messages {
            return;
        }
        self.show_messages = dlgkit::Dlg::new("messages", "Meldungsprotokoll").resizable(vec2(620.0, 320.0)).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
                for m in &self.messages {
                    ui.add(egui::Label::new(message_text(m)).wrap());
                }
            });
        });
    }
}

fn message_color(k: MsgKind) -> Color32 {
    match k {
        MsgKind::Info | MsgKind::Success => Color32::from_rgb(75, 75, 75),
        MsgKind::Warning => Color32::from_rgb(150, 90, 0),
        MsgKind::Error => Color32::from_rgb(190, 30, 24),
    }
}

fn message_text(m: &Message) -> RichText {
    let mark = if matches!(m.kind, MsgKind::Warning | MsgKind::Error) { "⚠" } else { "•" };
    RichText::new(format!("{mark}  {}", m.text)).color(message_color(m.kind)).size(12.5)
}

/// The file name, with its folder when another recent file has the same name.
fn recent_label(all: &[PathBuf], p: &Path) -> String {
    let name = p.file_name().unwrap_or_default();
    let twice = all.iter().filter(|q| q.file_name() == Some(name)).count() > 1;
    match p.parent().and_then(|d| d.file_name()).filter(|_| twice) {
        Some(d) => format!("{}  ({})", name.to_string_lossy(), d.to_string_lossy()),
        None => name.to_string_lossy().to_string(),
    }
}

/// An entry of the Datei menu; true when it was clicked.
fn file_item(ui: &mut egui::Ui, icon: Icon, label: &str, key: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(256.0, 34.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect.shrink(1.0), 2.0, HOVER_BG);
        ui.painter().rect_stroke(rect.shrink(1.0), 2.0, Stroke::new(1.0_f32, HOVER_BORDER), StrokeKind::Inside);
    }
    icons::paint(ui.painter(), Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), vec2(22.0, 22.0)), icon, true);
    ui.painter().text(pos2(rect.left() + 40.0, rect.center().y), Align2::LEFT_CENTER, label, FontId::proportional(13.5), TEXT);
    ui.painter().text(pos2(rect.right() - 8.0, rect.center().y), Align2::RIGHT_CENTER, ui::keys(key), FontId::proportional(12.0), LABEL);
    resp.clicked()
}
