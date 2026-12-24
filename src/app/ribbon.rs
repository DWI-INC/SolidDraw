//! Ribbon widgets: large and small buttons, groups with an overflow menu, drop-down menus and
//! the tabs of the tab strip. The window around them is in `shell.rs`.

use super::anim;
use super::icons::{self, Icon};
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Response, RichText, Sense, Stroke, StrokeKind};

pub mod theme {
    //! Colours measured from Creo Parametric 10's default (light) theme.
    use eframe::egui::Color32;
    pub const TITLE_BG: Color32 = Color32::from_rgb(218, 224, 224);
    pub const TAB_BG: Color32 = Color32::from_rgb(61, 70, 71);
    pub const TAB_TEXT: Color32 = Color32::from_rgb(232, 234, 234);
    pub const TAB_HOVER: Color32 = Color32::from_rgb(84, 94, 95);
    pub const RIB_TOP: Color32 = Color32::from_rgb(247, 249, 250);
    pub const RIB_BOT: Color32 = Color32::from_rgb(247, 249, 250);
    pub const BORDER: Color32 = Color32::from_rgb(178, 190, 191);
    pub const SEP: Color32 = Color32::from_rgb(196, 202, 203);
    pub const LABEL: Color32 = Color32::from_rgb(64, 64, 66);
    pub const TEXT: Color32 = Color32::from_rgb(52, 52, 54);
    pub const DIM_TEXT: Color32 = Color32::from_rgb(168, 172, 174);
    pub const HOVER_BG: Color32 = Color32::from_rgb(222, 236, 249);
    pub const HOVER_BORDER: Color32 = Color32::from_rgb(160, 198, 232);
    pub const SEL_BG: Color32 = Color32::from_rgb(204, 226, 246);
    pub const SEL_BORDER: Color32 = Color32::from_rgb(110, 162, 214);
    pub const FILE_GREEN: Color32 = Color32::from_rgb(93, 190, 60);
    pub const ACCENT: Color32 = Color32::from_rgb(70, 150, 40);
    pub const PANEL_BG: Color32 = Color32::from_rgb(247, 249, 250);
    pub const STATUS_BG: Color32 = Color32::from_rgb(247, 250, 250);
    pub const DATUM: Color32 = Color32::from_rgb(170, 129, 55);
}
use theme::*;

/// Height of a ribbon group's button area (Creo: three rows of small buttons).
pub const RIB_H: f32 = 88.0;
const FONT: f32 = 12.5;

pub fn button_bg(ui: &egui::Ui, rect: Rect, resp: &Response, enabled: bool, selected: bool) {
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 2.0, SEL_BG);
        p.rect_stroke(rect, 2.0, Stroke::new(1.0_f32, SEL_BORDER), StrokeKind::Inside);
    } else {
        flat_bg(p, rect, anim::hover(resp, enabled), anim::press(resp, enabled));
    }
}

/// Hover look of a flat button, faded in to `hover` and darkened by `press` (both 0 … 1).
fn flat_bg(p: &egui::Painter, rect: Rect, hover: f32, press: f32) {
    let a = hover.max(press);
    if a > 0.0 {
        p.rect_filled(rect, 2.0, anim::mix(HOVER_BG, SEL_BG, press).gamma_multiply(a));
        p.rect_stroke(rect, 2.0, Stroke::new(1.0_f32, anim::mix(HOVER_BORDER, SEL_BORDER, press).gamma_multiply(a)), StrokeKind::Inside);
    }
}

fn text_w(ui: &egui::Ui, t: &str, f: &FontId) -> f32 {
    ui.fonts(|fo| fo.layout_no_wrap(t.to_string(), f.clone(), Color32::BLACK).size().x)
}

/// Small downward triangle used for Creo's menu arrows.
pub fn tri(p: &egui::Painter, c: egui::Pos2, col: Color32) {
    p.add(egui::Shape::convex_polygon(vec![c + vec2(-3.5, -1.8), c + vec2(3.5, -1.8), c + vec2(0.0, 2.2)], col, Stroke::NONE));
}

/// Large ribbon button: 32 px icon with a one- or two-line label below.
pub fn large(ui: &mut egui::Ui, icon: Icon, label: &str, enabled: bool, selected: bool) -> Response {
    let font = FontId::proportional(FONT);
    let lines: Vec<&str> = label.lines().collect();
    let tw = lines.iter().map(|l| text_w(ui, l, &font)).fold(0.0f32, f32::max);
    let (rect, resp) = ui.allocate_exact_size(vec2((tw + 14.0).max(50.0), RIB_H), if enabled { Sense::click() } else { Sense::hover() });
    button_bg(ui, rect, &resp, enabled, selected);
    let ir = Rect::from_center_size(pos2(rect.center().x, rect.top() + 24.0), vec2(32.0, 32.0));
    icons::paint(ui.painter(), anim::sink(ir, anim::press(&resp, enabled)), icon, enabled);
    let tc = if enabled { TEXT } else { DIM_TEXT };
    for (i, l) in lines.iter().enumerate() {
        ui.painter().text(pos2(rect.center().x, rect.top() + 58.0 + i as f32 * 15.0), Align2::CENTER_CENTER, *l, font.clone(), tc);
    }
    resp
}

/// Large split button: the icon part activates, the label part (with ▾) opens a menu.
pub fn split(ui: &mut egui::Ui, icon: Icon, label: &str, enabled: bool, selected: bool) -> (Response, Response) {
    let font = FontId::proportional(FONT);
    let lines: Vec<&str> = label.lines().collect();
    let tw = lines.iter().map(|l| text_w(ui, l, &font)).fold(0.0f32, f32::max);
    let (rect, _) = ui.allocate_exact_size(vec2((tw + 14.0).max(50.0), RIB_H), Sense::hover());
    let top_r = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.top() + 46.0));
    let bot_r = Rect::from_min_max(pos2(rect.min.x, rect.top() + 46.0), rect.max);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let top = ui.interact(top_r, ui.id().with(("split_top", label)), sense);
    let bot = ui.interact(bot_r, ui.id().with(("split_bot", label)), sense);
    let hover = if selected { 1.0 } else { anim::hover(&top, enabled).max(anim::hover(&bot, enabled)) };
    let (top_press, bot_press) = (anim::press(&top, enabled), anim::press(&bot, enabled));
    flat_bg(ui.painter(), rect, hover, if selected { 1.0 } else { top_press.max(bot_press) });
    if enabled && hover > 0.0 {
        let line = Stroke::new(1.0_f32, HOVER_BORDER.gamma_multiply(hover));
        ui.painter().line_segment([pos2(rect.left() + 3.0, bot_r.top()), pos2(rect.right() - 3.0, bot_r.top())], line);
    }
    let ir = Rect::from_center_size(pos2(rect.center().x, rect.top() + 24.0), vec2(32.0, 32.0));
    icons::paint(ui.painter(), anim::sink(ir, top_press), icon, enabled);
    let tc = if enabled { TEXT } else { DIM_TEXT };
    for (i, l) in lines.iter().enumerate() {
        ui.painter().text(pos2(rect.center().x, rect.top() + 58.0 + i as f32 * 15.0), Align2::CENTER_CENTER, *l, font.clone(), tc);
    }
    tri(ui.painter(), pos2(rect.center().x, rect.top() + 58.0 + lines.len() as f32 * 15.0 - 2.0), tc);
    (top, bot)
}

/// Small ribbon button: 16 px icon followed by a label.
pub fn small(ui: &mut egui::Ui, icon: Icon, label: &str, enabled: bool, selected: bool) -> Response {
    let font = FontId::proportional(FONT);
    let w = text_w(ui, label, &font) + 32.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 27.0), if enabled { Sense::click() } else { Sense::hover() });
    button_bg(ui, rect, &resp, enabled, selected);
    let ir = Rect::from_center_size(pos2(rect.left() + 13.0, rect.center().y), vec2(18.0, 18.0));
    icons::paint(ui.painter(), anim::sink(ir, anim::press(&resp, enabled)), icon, enabled);
    ui.painter().text(pos2(rect.left() + 27.0, rect.center().y), Align2::LEFT_CENTER, label, font, if enabled { TEXT } else { DIM_TEXT });
    resp
}

/// Small button with a ▾ that opens a menu (e.g. Rundung ▾, Fase ▾); returns (button, arrow).
pub fn small_drop(ui: &mut egui::Ui, icon: Icon, label: &str, enabled: bool, selected: bool) -> (Response, Response) {
    let font = FontId::proportional(FONT);
    let w = text_w(ui, label, &font) + 32.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w + 16.0, 27.0), Sense::hover());
    let main_r = Rect::from_min_max(rect.min, pos2(rect.max.x - 16.0, rect.max.y));
    let arrow_r = Rect::from_min_max(pos2(rect.max.x - 16.0, rect.min.y), rect.max);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let main = ui.interact(main_r, ui.id().with(("sdrop", label)), sense);
    let arrow = ui.interact(arrow_r, ui.id().with(("sdrop_arrow", label)), sense);
    let main_press = anim::press(&main, enabled);
    if enabled && selected {
        flat_bg(ui.painter(), rect, 1.0, 1.0);
    } else {
        flat_bg(ui.painter(), rect, anim::hover(&main, enabled).max(anim::hover(&arrow, enabled)), main_press.max(anim::press(&arrow, enabled)));
    }
    let ir = Rect::from_center_size(pos2(rect.left() + 13.0, rect.center().y), vec2(18.0, 18.0));
    icons::paint(ui.painter(), anim::sink(ir, main_press), icon, enabled);
    let tc = if enabled { TEXT } else { DIM_TEXT };
    ui.painter().text(pos2(rect.left() + 27.0, rect.center().y), Align2::LEFT_CENTER, label, font, tc);
    tri(ui.painter(), pos2(arrow_r.center().x, rect.center().y), tc);
    (main, arrow)
}

/// Icon-only button (Quick Access Toolbar, in-graphics toolbar, mini toolbar).
pub fn icon_button(ui: &mut egui::Ui, icon: Icon, tip: &str, enabled: bool, selected: bool, size: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size + 6.0, size + 6.0), if enabled { Sense::click() } else { Sense::hover() });
    button_bg(ui, rect, &resp, enabled, selected);
    let ir = Rect::from_center_size(rect.center(), vec2(size, size));
    icons::paint(ui.painter(), anim::sink(ir, anim::press(&resp, enabled)), icon, enabled);
    resp.on_hover_text(tip)
}

/// Icon-only ribbon button sized to one row of small buttons, optionally with a ▾.
pub fn tiny(ui: &mut egui::Ui, icon: Icon, tip: &str, enabled: bool, selected: bool, drop: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(if drop { 38.0 } else { 28.0 }, 27.0), if enabled { Sense::click() } else { Sense::hover() });
    button_bg(ui, rect, &resp, enabled, selected);
    let ir = Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), vec2(18.0, 18.0));
    icons::paint(ui.painter(), anim::sink(ir, anim::press(&resp, enabled)), icon, enabled);
    if drop {
        tri(ui.painter(), pos2(rect.right() - 7.0, rect.center().y + 1.0), if enabled { TEXT } else { DIM_TEXT });
    }
    if tip.is_empty() {
        resp
    } else {
        resp.on_hover_text(tip)
    }
}

/// A ribbon group with its title along the bottom and a separator on the right.
pub fn group<R>(ui: &mut egui::Ui, title: &str, f: impl FnOnce(&mut egui::Ui) -> R) -> R {
    group_impl(ui, title, false, f).0
}

/// A group whose title carries Creo's ▾ overflow menu; returns the title response.
pub fn group_drop<R>(ui: &mut egui::Ui, title: &str, f: impl FnOnce(&mut egui::Ui) -> R) -> (R, Response) {
    let (r, resp) = group_impl(ui, title, true, f);
    (r, resp.expect("group title"))
}

fn group_impl<R>(ui: &mut egui::Ui, title: &str, drop: bool, f: impl FnOnce(&mut egui::Ui) -> R) -> (R, Option<Response>) {
    let mut title_resp = None;
    let out = ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
        let inner = ui.horizontal(|ui| {
            ui.set_min_height(RIB_H);
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.add_space(3.0);
            let r = f(ui);
            ui.add_space(3.0);
            r
        });
        let font = FontId::proportional(FONT);
        let tw = text_w(ui, title, &font) + if drop { 16.0 } else { 0.0 };
        let w = inner.response.rect.width().max(tw + 12.0);
        let (r, resp) = ui.allocate_exact_size(vec2(w, 20.0), if drop { Sense::click() } else { Sense::hover() });
        if drop && ui.memory(|m| m.is_popup_open(group_menu_id(&resp))) {
            ui.painter().rect_filled(r, 0.0, Color32::from_rgb(216, 222, 226));
        } else {
            anim::hover_fill(ui.painter(), r.shrink2(vec2(2.0, 1.0)), 2.0, &resp, drop, HOVER_BG);
        }
        let c = pos2(r.center().x - if drop { 7.0 } else { 0.0 }, r.center().y);
        ui.painter().text(c, Align2::CENTER_CENTER, title, font, LABEL);
        if drop {
            tri(ui.painter(), pos2(c.x + tw / 2.0 - 2.0, c.y + 1.0), LABEL);
            title_resp = Some(resp);
        }
        inner.inner
    });
    let (sep, _) = ui.allocate_exact_size(vec2(5.0, RIB_H + 20.0), Sense::hover());
    ui.painter().line_segment([pos2(sep.center().x, sep.top() + 6.0), pos2(sep.center().x, sep.bottom() - 4.0)], Stroke::new(1.0_f32, SEP));
    (out.inner, title_resp)
}

/// Vertical stack of small buttons inside a group.
pub fn stack<R>(ui: &mut egui::Ui, f: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.add_space(2.0);
        f(ui)
    })
    .inner
}

/// Menu row as in Creo's drop-down menus: icon, label and a right-aligned shortcut.
pub fn menu_row(ui: &mut egui::Ui, icon: Option<Icon>, label: &str, shortcut: &str, enabled: bool, selected: bool) -> Response {
    let font = FontId::proportional(14.0);
    let w = (text_w(ui, label, &font) + 52.0 + if shortcut.is_empty() { 0.0 } else { text_w(ui, shortcut, &font) + 40.0 }).max(ui.available_width());
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 32.0), if enabled { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 0.0, SEL_BG);
    } else {
        anim::hover_fill(p, rect, 0.0, &resp, enabled, HOVER_BG);
    }
    p.line_segment([pos2(rect.left() + 36.0, rect.top()), pos2(rect.left() + 36.0, rect.bottom())], Stroke::new(1.0_f32, Color32::from_rgb(226, 228, 230)));
    if let Some(ic) = icon {
        icons::paint(p, Rect::from_center_size(pos2(rect.left() + 18.0, rect.center().y), vec2(20.0, 20.0)), ic, enabled);
    }
    let tc = if enabled { TEXT } else { DIM_TEXT };
    p.text(pos2(rect.left() + 46.0, rect.center().y), Align2::LEFT_CENTER, label, font.clone(), tc);
    if !shortcut.is_empty() {
        p.text(pos2(rect.right() - 14.0, rect.center().y), Align2::RIGHT_CENTER, shortcut, font, tc);
    }
    resp
}

/// Check row of Creo's filter drop-downs; `state` None draws the mixed "(Alle auswählen)" box.
pub fn check_row(ui: &mut egui::Ui, state: Option<bool>, icon: Option<Icon>, label: &str) -> bool {
    let font = FontId::proportional(14.0);
    let w = (text_w(ui, label, &font) + 84.0).max(ui.available_width());
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    let p = ui.painter();
    anim::hover_fill(p, rect, 0.0, &resp, true, HOVER_BG);
    p.line_segment([pos2(rect.left() + 40.0, rect.top()), pos2(rect.left() + 40.0, rect.bottom())], Stroke::new(1.0_f32, Color32::from_rgb(226, 228, 230)));
    let b = Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), vec2(15.0, 15.0));
    p.rect_filled(b, 1.0, Color32::WHITE);
    p.rect_stroke(b, 1.0, Stroke::new(1.0_f32, Color32::from_rgb(90, 96, 104)), StrokeKind::Inside);
    let ticked = anim::toggle(ui.ctx(), resp.id.with(label), state == Some(true));
    match state {
        Some(_) => anim::tick(p, b, ticked, Color32::from_rgb(40, 44, 50)),
        None => {
            p.add(egui::Shape::convex_polygon(
                vec![b.left_bottom() + vec2(3.0, -3.0), b.right_top() + vec2(-3.0, 3.0), b.right_bottom() + vec2(-3.0, -3.0)],
                Color32::from_rgb(60, 66, 74),
                Stroke::NONE,
            ));
        }
    }
    let x = if let Some(ic) = icon {
        icons::paint(p, Rect::from_center_size(pos2(rect.left() + 60.0, rect.center().y), vec2(20.0, 20.0)), ic, true);
        rect.left() + 76.0
    } else {
        rect.left() + 50.0
    };
    p.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, label, font, TEXT);
    resp.clicked()
}

/// "(Alle auswählen)" plus one check row per flag.
pub fn check_list(ui: &mut egui::Ui, items: &mut [(Icon, &str, &mut bool)]) {
    let on = items.iter().filter(|i| *i.2).count();
    let all = if on == items.len() {
        Some(true)
    } else if on == 0 {
        Some(false)
    } else {
        None
    };
    if check_row(ui, all, None, "(Alle auswählen)") {
        let v = on != items.len();
        for it in items.iter_mut() {
            *it.2 = v;
        }
    }
    for (ic, l, v) in items.iter_mut() {
        if check_row(ui, Some(**v), Some(*ic), l) {
            **v = !**v;
        }
    }
}

/// Creo's command tooltip: icon and bold command name, then a description.
pub fn rich_tip(resp: Response, icon: Icon, title: &str, text: &str) -> Response {
    cmd_tip(resp, icon, title, "", text)
}

/// Creo's command tooltip with the keyboard shortcut after the name: "Rundung  (R)".
pub fn cmd_tip(resp: Response, icon: Icon, title: &str, key: &str, text: &str) -> Response {
    resp.on_hover_ui(|ui| cmd_tip_ui(ui, icon, title, key, text))
}

pub fn cmd_tip_ui(ui: &mut egui::Ui, icon: Icon, title: &str, key: &str, text: &str) {
    ui.set_max_width(400.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (r, _) = ui.allocate_exact_size(vec2(20.0, 22.0), Sense::hover());
        icons::paint(ui.painter(), r, icon, true);
        // bold name (drawn twice, half a pixel apart: the UI font has no bold face)
        let g = ui.painter().layout_no_wrap(title.to_string(), FontId::proportional(14.5), TEXT);
        let (tr, _) = ui.allocate_exact_size(g.size() + vec2(1.0, 0.0), Sense::hover());
        ui.painter().galley(tr.min, g.clone(), TEXT);
        ui.painter().galley(tr.min + vec2(0.6, 0.0), g, TEXT);
        if !key.is_empty() {
            ui.label(RichText::new(format!("({})", key)).size(13.5).color(TEXT));
        }
    });
    ui.add_space(3.0);
    ui.label(RichText::new(text).size(13.5).color(TEXT));
}

/// Popup attached to a ribbon control (overflow menus, split-button menus).
/// SOLIDDRAW_DEMO_POPUP=<key> keeps that drop-down open (documentation screenshots).
pub fn demo_popup(ui: &egui::Ui, id: egui::Id, key: &str) {
    if std::env::var("SOLIDDRAW_DEMO_POPUP").as_deref() == Ok(key) {
        ui.memory_mut(|m| m.open_popup(id));
    }
}

pub fn drop_menu(ui: &egui::Ui, key: &str, resp: &Response, f: impl FnOnce(&mut egui::Ui)) {
    let id = ui.id().with(("drop_menu", key));
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    demo_popup(ui, id, key);
    egui::popup_below_widget(ui, id, resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        menu_spacing(ui);
        f(ui)
    });
}

/// Popup id of the overflow menu under a group title (`group_impl` greys the title while it is open).
fn group_menu_id(title: &Response) -> egui::Id {
    title.id.with("group_menu")
}

/// Creo's group overflow menu: hangs flush under the group title, at least as wide as the group,
/// slightly rounded and without shadow.
pub fn group_menu(ui: &mut egui::Ui, key: &str, title: &Response, f: impl FnOnce(&mut egui::Ui)) {
    let id = group_menu_id(title);
    if title.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    demo_popup(ui, id, key);
    ui.scope(|ui| {
        let v = ui.visuals_mut();
        v.menu_corner_radius = egui::CornerRadius::same(3);
        v.popup_shadow = egui::Shadow::NONE;
        v.window_fill = Color32::WHITE;
        v.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(200, 204, 208));
        ui.spacing_mut().menu_margin = egui::Margin::ZERO;
        egui::popup_below_widget(ui, id, title, egui::PopupCloseBehavior::CloseOnClick, |ui| {
            menu_spacing(ui);
            ui.set_min_width(title.rect.width() - 2.0);
            f(ui)
        });
    });
}

/// Separator between menu rows: a hairline right of the icon column.
pub fn menu_sep(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 7.0), Sense::hover());
    let line = Stroke::new(1.0_f32, Color32::from_rgb(226, 228, 230));
    ui.painter().line_segment([pos2(rect.left() + 36.0, rect.top()), pos2(rect.left() + 36.0, rect.bottom())], line);
    ui.painter().line_segment([pos2(rect.left() + 44.0, rect.center().y), pos2(rect.right() - 2.0, rect.center().y)], Stroke::new(1.0_f32, Color32::from_rgb(206, 210, 214)));
}

/// A "Label ▸" menu row whose rows fold out to the right while the pointer is on it or on them.
pub fn flyout(ui: &mut egui::Ui, label: &str, f: impl FnOnce(&mut egui::Ui)) {
    let r = menu_row(ui, None, label, "▸", true, false);
    let id = ui.id().with(("flyout", label));
    let was: Option<Rect> = ui.ctx().data(|d| d.get_temp(id));
    let hover = ui.ctx().pointer_hover_pos();
    let open = r.hovered() || was.is_some_and(|sub| hover.is_some_and(|p| sub.expand(3.0).contains(p))) || std::env::var("SOLIDDRAW_DEMO_FLYOUT").as_deref() == Ok(label);
    if !open {
        ui.ctx().data_mut(|d| d.remove::<Rect>(id));
        return;
    }
    let area = egui::Area::new(id.with("area")).fixed_pos(r.rect.right_top()).order(egui::Order::Tooltip).show(ui.ctx(), |ui| {
        egui::Frame::menu(ui.style()).inner_margin(0.0).fill(Color32::WHITE).show(ui, |ui| {
            menu_spacing(ui);
            ui.set_max_width(230.0);
            f(ui)
        });
    });
    ui.ctx().data_mut(|d| d.insert_temp(id, area.response.rect));
}

/// Rows of every drop-down and right-click menu sit flush, as in Creo.
pub fn menu_spacing(ui: &mut egui::Ui) {
    ui.spacing_mut().item_spacing.y = 0.0;
}

/// A menu row with an icon; the same look in every drop-down and right-click menu.
pub fn menu_entry(ui: &mut egui::Ui, icon: Icon, label: &str, enabled: bool, selected: bool) -> Response {
    menu_row(ui, Some(icon), label, "", enabled, selected)
}

/// A menu entry: icon + label (greyed when the command is not available).
pub fn menu_item(ui: &mut egui::Ui, icon: Icon, label: &str, enabled: bool) -> bool {
    menu_entry(ui, icon, label, enabled, false).clicked()
}

/// Paints the ribbon body gradient behind the current panel.
pub fn ribbon_background(ui: &egui::Ui) {
    let r = ui.max_rect().expand(8.0);
    let mut m = egui::Mesh::default();
    m.colored_vertex(r.left_top(), RIB_TOP);
    m.colored_vertex(r.right_top(), RIB_TOP);
    m.colored_vertex(r.right_bottom(), RIB_BOT);
    m.colored_vertex(r.left_bottom(), RIB_BOT);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(m));
}

/// Takes the clicks meant for what was drawn in `ui` so far, without changing its look: the
/// second click of a double click that opened a ribbon must not hit the button now in its place.
pub fn shield(ui: &mut egui::Ui) {
    let id = ui.id().with("shield");
    ui.interact(ui.min_rect(), id, Sense::click());
    super::ui::no_hand(ui.ctx(), id);
}

/// Background of a tab in the strip: the opened tab lights up. The one left is dark at once,
/// like its text, which would be light on light while it fades.
fn tab_bg(p: &egui::Painter, rect: Rect, label: &str, active: bool, resp: &Response) {
    let on = anim::toggle(&resp.ctx, egui::Id::new(("tab_bg", label)), active);
    let on = if active { on } else { 0.0 };
    p.rect_filled(rect, 0.0, anim::mix(anim::mix(TAB_BG, TAB_HOVER, anim::hover(resp, true)), RIB_TOP, on));
}

/// A page's tab in the strip.
pub fn tab_button(ui: &mut egui::Ui, label: &str, active: bool, pad: f32) -> Response {
    let font = FontId::proportional(14.0);
    let w = text_w(ui, label, &font) + pad;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    tab_bg(ui.painter(), rect, label, active, &resp);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, font, if active { super::themes::accent() } else { TAB_TEXT });
    resp
}
