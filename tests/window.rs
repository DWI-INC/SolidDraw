//! The whole window without a screen: every page and dialog draws, and files, unsaved changes
//! and settings behave.

use eframe::egui::{self, pos2, Event, Key, Modifiers, Rect};
use soliddraw::app::{draft2d::catalog::PAGES, themes, ui::Background, App, MsgKind};
use soliddraw::draft;
use std::path::PathBuf;

fn frame(app: &mut App, ctx: &egui::Context, events: Vec<Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_max(pos2(0.0, 0.0), pos2(1440.0, 900.0))), events, ..Default::default() };
    ctx.run(input, |ctx| app.frame(ctx))
}

fn key(key: Key, modifiers: Modifiers) -> Vec<Event> {
    vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }]
}

fn command() -> Modifiers {
    Modifiers { command: true, mac_cmd: cfg!(target_os = "macos"), ctrl: !cfg!(target_os = "macos"), ..Default::default() }
}

fn command_key(app: &mut App, ctx: &egui::Context, k: Key) {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_max(pos2(0.0, 0.0), pos2(1440.0, 900.0))), modifiers: command(), events: key(k, command()), ..Default::default() };
    let _ = ctx.run(input, |ctx| app.frame(ctx));
}

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("soliddraw-window-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn draw_line(app: &mut App) {
    for t in ["LINIE", "0;0", "50;20", ""] {
        app.d2.type_line(t);
    }
}

#[test]
fn every_page_and_dialog_draws() {
    let (mut app, ctx) = (App::new(), egui::Context::default());
    for &(page, label) in PAGES {
        app.d2.page = page;
        for _ in 0..3 {
            let out = frame(&mut app, &ctx, vec![]);
            assert!(!out.shapes.is_empty(), "{label} draws nothing");
        }
    }
    for scene in ["layers", "plot", "circle", "param", "symbols", "sheet", "browser", "browser=kreis", "cmd=units", "cmd=dimstyle", "file", "question", "dark"] {
        let mut app = App::new();
        app.demo_setup(scene);
        for _ in 0..3 {
            frame(&mut app, &ctx, vec![]);
        }
    }
}

#[test]
fn typing_draws_without_clicking_first() {
    let (mut app, ctx) = (App::new(), egui::Context::default());
    for _ in 0..3 {
        frame(&mut app, &ctx, vec![]);
    }
    for line in ["LINIE", "0;0", "50;20", ""] {
        frame(&mut app, &ctx, if line.is_empty() { vec![] } else { vec![Event::Text(line.into())] });
        frame(&mut app, &ctx, key(Key::Enter, Modifiers::NONE));
        frame(&mut app, &ctx, vec![]);
    }
    assert_eq!(app.d2.s.doc().unwrap().model.len(), 1, "{:?}", app.d2.s.log);
}

#[test]
fn unsaved_changes_are_asked_about() {
    let (mut app, ctx) = (App::new(), egui::Context::default());
    frame(&mut app, &ctx, vec![]);
    // nothing drawn: a new drawing comes at once
    command_key(&mut app, &ctx, Key::N);
    assert!(app.questions.is_empty());
    assert_eq!(draft::title(&app.d2.s), "KONSTR0002");
    draw_line(&mut app);
    assert!(draft::dirty(&app.d2.s));
    command_key(&mut app, &ctx, Key::N);
    assert_eq!(app.question_buttons(), ["Speichern", "Nicht speichern", "Abbrechen"]);
    // Esc keeps the drawing
    frame(&mut app, &ctx, key(Key::Escape, Modifiers::NONE));
    assert!(app.questions.is_empty());
    assert_eq!(app.d2.s.doc().unwrap().model.len(), 1);
    // "Nicht speichern" lets it go
    command_key(&mut app, &ctx, Key::N);
    app.answer(1);
    assert_eq!(draft::title(&app.d2.s), "KONSTR0003");
    assert_eq!(app.d2.s.doc().unwrap().model.len(), 0);
}

#[test]
fn closing_asks_once_and_then_closes() {
    let (mut app, ctx) = (App::new(), egui::Context::default());
    frame(&mut app, &ctx, vec![]);
    draw_line(&mut app);
    command_key(&mut app, &ctx, Key::W);
    assert_eq!(app.questions.len(), 1);
    command_key(&mut app, &ctx, Key::W);
    assert_eq!(app.questions.len(), 1, "asked twice");
    app.answer(2);
    assert!(!app.close_confirmed);
    command_key(&mut app, &ctx, Key::W);
    app.answer(1);
    assert!(app.close_confirmed);
    let out = frame(&mut app, &ctx, vec![]);
    let sent = out.viewport_output.values().flat_map(|v| &v.commands).any(|c| matches!(c, egui::ViewportCommand::Close));
    assert!(sent, "the window is not told to close");
}

#[test]
fn drawings_are_saved_and_opened_again() {
    let d = dir("files");
    let mut app = App::new();
    draw_line(&mut app);
    let p = d.join("platte.dxf");
    app.d2_save_to(&p);
    assert!(!draft::dirty(&app.d2.s), "{}", app.messages.last().unwrap().text);
    assert_eq!((app.recent.first(), &app.work_dir), (Some(&p), &d));
    app.d2_new("LEER");
    assert_eq!(app.d2.path, None);
    app.open_file(&p);
    assert_eq!(app.d2.path.as_deref(), Some(p.as_path()));
    assert_eq!(app.d2.s.doc().unwrap().model.len(), 1);
    // a file that is gone, and one that is no drawing: the drawing on screen stays
    let gone = d.join("weg.dxf");
    app.recent.push(gone.clone());
    app.open_file(&gone);
    assert_eq!(app.messages.last().unwrap().kind, MsgKind::Error);
    assert!(!app.recent.contains(&gone));
    let text = d.join("notiz.txt");
    std::fs::write(&text, "x").unwrap();
    app.open_file(&text);
    assert_eq!(app.messages.last().unwrap().kind, MsgKind::Error);
    assert_eq!(app.d2.path.as_deref(), Some(p.as_path()));
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn shortcuts_are_named_as_on_this_system() {
    let k = soliddraw::app::ui::keys("⇧⌘S");
    assert_eq!(k, if cfg!(target_os = "macos") { "⇧⌘S" } else { "Strg+Umschalt+S" });
}

#[test]
fn settings_survive_a_restart() {
    let mut app = App::new();
    app.bg = Background::Dark;
    app.d2.paper = false;
    app.show_nav = false;
    app.d2.dyn_input = false;
    app.recent = vec!["/a/b.dxf".into()];
    themes::show(themes::Theme::Red);
    let kept = app.prefs();
    themes::show(themes::Theme::Original);
    let mut next = App::new();
    next.load_prefs(|k| kept.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone()));
    assert_eq!(next.prefs(), kept);
    assert_eq!(themes::shown(), themes::Theme::Red);
    // a first start without settings keeps the defaults
    let mut first = App::new();
    let defaults = first.prefs();
    first.load_prefs(|_| None);
    assert_eq!(first.prefs(), defaults);
}

/// The ribbon is one row of groups; a narrow window scrolls it sideways and leaves the rest of the
/// window to the drawing.
#[test]
fn the_ribbon_keeps_its_height_in_a_narrow_window() {
    for (w, h) in [(1440.0, 900.0), (1024.0, 768.0), (960.0, 620.0)] {
        let (mut app, ctx) = (App::new(), egui::Context::default());
        for &(page, label) in PAGES {
            app.d2.page = page;
            for n in 0..12 {
                let input = egui::RawInput { screen_rect: Some(Rect::from_min_max(pos2(0.0, 0.0), pos2(w, h))), ..Default::default() };
                let _ = ctx.run(input, |ctx| app.frame(ctx));
                let height = egui::containers::panel::PanelState::load(&ctx, egui::Id::new("ribbon")).unwrap().rect.height();
                assert!(height < 130.0, "{label}: {height} high in frame {n} at {w}×{h}");
            }
        }
    }
}
