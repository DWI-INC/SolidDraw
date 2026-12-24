//! Scenes for screenshots: `SOLIDDRAW_DEMO=<what>` sets one up, `SOLIDDRAW_SHOT=<file.png>` takes
//! the picture and `SOLIDDRAW_EXIT=1` closes the window after it. Demo runs change no settings.
//!
//! What to show, joined with commas: plan, dark, red, blue, select, layers, plot, circle, line, trim, param,
//! symbols, sheet, file, question; the pages insert, annotate, view, manage,
//! output; browser[=query]; cmd=<id> runs a ribbon command.

use super::draft2d::D2Page;
use super::*;

pub fn running() -> bool {
    std::env::var_os("SOLIDDRAW_DEMO").is_some()
}

impl App {
    pub fn demo_setup(&mut self, which: &str) {
        self.d2.set_session(crate::draft::demo_session());
        if which.contains("red") {
            themes::show(themes::Theme::Red);
        }
        if which.contains("blue") {
            themes::show(themes::Theme::Blue);
        }
        self.file_menu = which.contains("file");
        if which.contains("question") {
            self.ask_save("ANSCHLUSSPLATTE", |_, _| {});
        }
        self.d2.paper = !which.contains("dark");
        if which.contains("select") {
            // the bore Ø40
            let hs: Vec<crate::draft::doc::Handle> = self.d2.s.doc().map(|d| d.model.iter().filter(|e| matches!(&e.kind, crate::draft::doc::EntityKind::Circle(c) if (c.radius - 20.0).abs() < 1e-9)).map(|e| e.handle).collect()).unwrap_or_default();
            self.d2.s.set_selection(hs);
        }
        if which.contains("layers") {
            self.d2.layers_open = true;
        }
        if which.contains("plot") {
            self.d2.plot = Some(draft2d::PlotDlg { paper: 0, ..Default::default() });
        }
        if which.contains("circle") {
            self.d2.type_line("KREIS");
            self.d2.type_line("140;110");
        }
        if which.contains("line") {
            self.d2.s.settings.orthomode = true;
            self.d2.type_line("LINIE");
            self.d2.type_line("130;100");
        }
        if which.contains("trim") {
            self.d2.type_line("STUTZEN");
        }
        if which.contains("param") {
            self.d2.page = draft2d::D2Page::Param;
            self.d2.params_open = true;
            // the outline of the plate, constrained automatically
            let hs: Vec<String> = self.d2.s.doc().map(|d| d.model.iter().filter(|e| e.common.layer == "KONTUR").map(|e| e.handle.hex()).collect()).unwrap_or_default();
            let _ = self.d2.s.execute("autoconstrain", &serde_json::json!({ "handles": hs }));
        }
        if which.contains("symbols") {
            self.d2.symbols_open = true;
        }
        // the other ribbon pages, the command browser and a command's settings dialog
        for (k, page) in [("insert", D2Page::Insert), ("annotate", D2Page::Annotate), ("view", D2Page::View), ("manage", D2Page::Manage), ("output", D2Page::Output)] {
            if which.contains(k) {
                self.d2.page = page;
            }
        }
        if let Some(q) = which.split(',').find_map(|p| p.strip_prefix("browser=")) {
            self.d2.browser = Some(q.to_string());
        } else if which.contains("browser") {
            self.d2.browser = Some(String::new());
        }
        if let Some(id) = which.split(',').find_map(|p| p.strip_prefix("cmd=")) {
            self.d2_invoke(id);
        }
        if which.contains("sheet") {
            self.d2.page = draft2d::D2Page::Blatt;
            let spec = crate::draft::sheet::SheetSpec::new("Blatt 1");
            if crate::draft::sheet::new_sheet(&mut self.d2.s, &spec).is_ok() {
                self.d2.show_space("Blatt 1");
            }
        }
    }

    pub(super) fn demo_tick(&mut self, ctx: &egui::Context) {
        let n = self.demo_frame;
        self.demo_frame += 1;
        if n == 1 {
            if let Ok(scene) = std::env::var("SOLIDDRAW_DEMO") {
                self.demo_setup(&scene);
            }
        }
        let Ok(shot) = std::env::var("SOLIDDRAW_SHOT") else { return };
        if n == 30 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        if n < 200 {
            ctx.request_repaint();
        }
        let img = ctx.input(|i| i.raw.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None }));
        if let Some(img) = img {
            let [w, h] = img.size;
            let rgb: Vec<u8> = img.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect();
            if let Err(e) = image::save_buffer(&shot, &rgb, w as u32, h as u32, image::ExtendedColorType::Rgb8) {
                eprintln!("{shot}: {e}");
            }
            if std::env::var_os("SOLIDDRAW_EXIT").is_some() {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}
