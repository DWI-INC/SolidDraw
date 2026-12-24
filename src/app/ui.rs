//! Small pieces the whole interface shares: the background of the drawing area, check boxes and
//! the pointing hand over what can be clicked.

use eframe::egui::{self, Color32, Rect, Stroke};

/// Graphics-window background presets ("Hintergrund Weiß/Standard/Dunkel").
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Background {
    #[default]
    Standard,
    White,
    Dark,
    /// gradient top and bottom colour
    Custom([u8; 3], [u8; 3]),
}

impl Background {
    /// Name stored in the app settings, so the choice survives a restart.
    pub fn key(self) -> String {
        match self {
            Background::Standard => "standard".into(),
            Background::White => "white".into(),
            Background::Dark => "dark".into(),
            Background::Custom(t, b) => format!("custom-{:02x}{:02x}{:02x}-{:02x}{:02x}{:02x}", t[0], t[1], t[2], b[0], b[1], b[2]),
        }
    }
    pub fn from_key(k: &str) -> Option<Background> {
        if let Some(rest) = k.strip_prefix("custom-") {
            let (a, b) = rest.split_once('-')?;
            let rgb = |h: &str| -> Option<[u8; 3]> {
                if h.len() != 6 {
                    return None;
                }
                let v = u32::from_str_radix(h, 16).ok()?;
                Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
            };
            return Some(Background::Custom(rgb(a)?, rgb(b)?));
        }
        [Background::Standard, Background::White, Background::Dark].into_iter().find(|b| b.key() == k)
    }
    pub fn colors(self) -> (Color32, Color32) {
        match self {
            Background::Custom(t, b) => (Color32::from_rgb(t[0], t[1], t[2]), Color32::from_rgb(b[0], b[1], b[2])),
            Background::Standard => (Color32::from_rgb(69, 95, 123), Color32::from_rgb(159, 202, 231)),
            Background::White => (Color32::WHITE, Color32::WHITE),
            Background::Dark => (Color32::from_rgb(38, 42, 48), Color32::from_rgb(70, 76, 86)),
        }
    }
}

pub(super) fn check_box(p: &egui::Painter, b: Rect, on: bool) {
    check_box_t(p, b, if on { 1.0 } else { 0.0 });
}

/// `check_box` with its tick drawn up to `t` (0 … 1).
pub(super) fn check_box_t(p: &egui::Painter, b: Rect, t: f32) {
    p.rect_filled(b, 1.0, Color32::WHITE);
    p.rect_stroke(b, 1.0, Stroke::new(1.0_f32, Color32::from_rgb(90, 96, 104)), egui::StrokeKind::Inside);
    super::anim::tick(p, b, t, Color32::from_rgb(40, 44, 50));
}

/// Widgets that sense clicks but are work areas, not buttons (drawing area, sheet, list rows,
/// title-bar drag zone): they keep the arrow cursor.
pub fn no_hand(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<egui::Id>>(egui::Id::new("sd_no_hand")).push(id));
}

/// Pointing-hand cursor over everything clickable (buttons, tabs, menus, check boxes …),
/// unless a widget already chose a cursor (text field, resize, drag).
pub fn hand_cursor(ctx: &egui::Context) {
    let skip: Vec<egui::Id> = ctx.data_mut(|d| std::mem::take(d.get_temp_mut_or_default::<Vec<egui::Id>>(egui::Id::new("sd_no_hand"))));
    if ctx.output(|o| o.cursor_icon) != egui::CursorIcon::Default || ctx.dragged_id().is_some() {
        return;
    }
    let hovered = ctx.interaction_snapshot(|i| i.hovered.clone());
    let clickable = hovered.iter().any(|id| !skip.contains(id) && ctx.read_response(*id).map(|r| r.enabled() && r.sense.senses_click()).unwrap_or(false));
    if clickable {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

/// Paints the background gradient of the drawing area into `rect`.
pub fn graphics_background_bg(painter: &egui::Painter, rect: Rect, bg: Background) {
    let (top, bot) = bg.colors();
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bot);
    mesh.colored_vertex(rect.left_bottom(), bot);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

/// A shortcut as this system writes it: `⇧⌘S` on a Mac, Strg+Umschalt+S elsewhere.
pub fn keys(mac: &str) -> String {
    if cfg!(target_os = "macos") {
        return mac.to_string();
    }
    let key = mac.trim_start_matches(['⇧', '⌘']);
    format!("{}{}{key}", if mac.contains('⌘') { "Strg+" } else { "" }, if mac.contains('⇧') { "Umschalt+" } else { "" })
}
