//! The user interface: the window around the drawing (`shell`), the drawing itself (`draft2d`) and
//! the widgets both are made of.

pub mod anim;
mod demo;
pub mod dlgkit;
pub mod draft2d;
pub mod files;
pub mod icons;
pub mod question;
pub mod ribbon;
mod shell;
pub mod themes;
pub mod ui;

use eframe::egui;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MsgKind {
    Info,
    Success,
    Warning,
    Error,
}

pub struct Message {
    pub text: String,
    pub kind: MsgKind,
}

pub struct App {
    /// The drawing and everything shown for it.
    pub d2: draft2d::D2Ui,
    /// Background of the drawing area when it is not white paper.
    pub bg: ui::Background,
    /// Questions waiting for an answer, the first one is on screen.
    pub questions: Vec<question::Question>,
    pub messages: Vec<Message>,
    /// The folder the file dialogs start in: the one last used.
    pub work_dir: PathBuf,
    pub recent: Vec<PathBuf>,
    pub show_nav: bool,
    pub show_messages: bool,
    pub ribbon_min: bool,
    pub file_menu: bool,
    /// The window may close: nothing is unsaved, or that was settled.
    pub close_confirmed: bool,
    window_title: String,
    brand_icon: Option<egui::TextureHandle>,
    demo_frame: u32,
}

impl Default for App {
    fn default() -> Self {
        App::new()
    }
}

impl App {
    pub fn new() -> App {
        let mut app = App {
            d2: Default::default(),
            bg: Default::default(),
            questions: vec![],
            messages: vec![],
            work_dir: files::default_dir(),
            recent: vec![],
            show_nav: true,
            show_messages: false,
            ribbon_min: false,
            file_menu: false,
            close_confirmed: false,
            window_title: String::new(),
            brand_icon: None,
            demo_frame: 0,
        };
        app.d2_start("KONSTR0001");
        app
    }

    pub fn say(&mut self, text: impl Into<String>, kind: MsgKind) {
        self.messages.push(Message { text: text.into(), kind });
        if self.messages.len() > 300 {
            self.messages.drain(0..100);
        }
    }

    /// Sets the window title. Only a change is sent: every viewport command makes egui paint
    /// another frame, so sending it each frame would keep the window repainting while idle.
    fn set_title(&mut self, ctx: &egui::Context, title: String) {
        if self.window_title != title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }
    }

    pub fn add_recent(&mut self, p: &Path) {
        self.recent.retain(|r| r != p);
        self.recent.insert(0, p.to_path_buf());
        self.recent.truncate(10);
        if let Some(d) = p.parent().filter(|d| d.is_dir()) {
            self.work_dir = d.to_path_buf();
        }
    }

    // ------------------------------------------------------------------ settings

    /// The settings kept between two starts, as (name, value).
    pub fn prefs(&self) -> Vec<(&'static str, String)> {
        let yes = |b: bool| if b { "1" } else { "0" }.to_string();
        vec![
            ("recent", serde_json::to_string(&self.recent).unwrap_or_default()),
            ("work_dir", self.work_dir.to_string_lossy().to_string()),
            ("background", self.bg.key()),
            ("theme", themes::shown().key().to_string()),
            ("paper", yes(self.d2.paper)),
            ("navigator", yes(self.show_nav)),
            ("ribbon_min", yes(self.ribbon_min)),
            ("dyn_input", yes(self.d2.dyn_input)),
        ]
    }

    pub fn load_prefs(&mut self, get: impl Fn(&str) -> Option<String>) {
        let flag = |k: &str, v: &mut bool| {
            if let Some(s) = get(k) {
                *v = s == "1";
            }
        };
        flag("paper", &mut self.d2.paper);
        flag("navigator", &mut self.show_nav);
        flag("ribbon_min", &mut self.ribbon_min);
        flag("dyn_input", &mut self.d2.dyn_input);
        if let Some(r) = get("recent").and_then(|s| serde_json::from_str(&s).ok()) {
            self.recent = r;
        }
        if let Some(d) = get("work_dir").map(PathBuf::from).filter(|d| d.is_dir()) {
            self.work_dir = d;
        }
        if let Some(b) = get("background").and_then(|k| ui::Background::from_key(&k)) {
            self.bg = b;
        }
        if let Some(t) = get("theme").and_then(|k| themes::Theme::from_key(&k)) {
            themes::show(t);
        }
    }
}
