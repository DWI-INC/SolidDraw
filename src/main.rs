//! SolidDraw — 2D CAD.

// no console window behind the app on Windows
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle};
use soliddraw::app::App;
use std::sync::Arc;

fn style(ctx: &egui::Context) {
    let mut s = (*ctx.style()).clone();
    use soliddraw::app::ribbon::theme::{HOVER_BG, HOVER_BORDER, SEL_BG, SEL_BORDER};
    let mut v = egui::Visuals::light();
    v.panel_fill = Color32::from_rgb(244, 246, 248);
    v.window_fill = Color32::WHITE;
    v.extreme_bg_color = Color32::WHITE;
    v.faint_bg_color = Color32::from_rgb(246, 248, 250);
    v.window_corner_radius = CornerRadius::same(4);
    v.menu_corner_radius = CornerRadius::same(2);
    v.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(170, 176, 184));
    v.selection.bg_fill = Color32::from_rgb(204, 227, 248);
    v.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(30, 80, 160));
    let border = Color32::from_rgb(196, 200, 206);
    for (w, fill) in [
        (&mut v.widgets.inactive, Color32::from_rgb(248, 249, 250)),
        (&mut v.widgets.hovered, HOVER_BG),
        (&mut v.widgets.active, SEL_BG),
        (&mut v.widgets.open, SEL_BG),
    ] {
        w.bg_fill = fill;
        w.weak_bg_fill = fill;
        w.corner_radius = CornerRadius::same(2);
        w.bg_stroke = Stroke::new(1.0_f32, border);
        w.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(30, 35, 41));
    }
    // rail and handle of a slider, as in the dialogs
    v.widgets.inactive.bg_fill = Color32::from_rgb(208, 213, 218);
    v.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.4 };
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, HOVER_BORDER);
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, SEL_BORDER);
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, SEL_BORDER);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(214, 219, 225));
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(40, 46, 54));
    s.visuals = v;
    s.spacing.item_spacing = egui::vec2(6.0, 4.0);
    s.spacing.button_padding = egui::vec2(6.0, 2.0);
    s.spacing.slider_rail_height = 4.0;
    s.text_styles = [
        (TextStyle::Heading, FontId::new(15.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(12.5, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(12.5, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(10.5, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(12.0, FontFamily::Monospace)),
    ]
    .into();
    // menus, dialogs and tooltips fade in; short enough never to wait for them
    s.animation_time = 0.12;
    ctx.set_style(s);

    // Arial (Liberation Sans on Linux has the same widths) and a font with the symbols for each
    // system; what is not installed is skipped, egui's own fonts are always there.
    let mut fonts = egui::FontDefinitions::default();
    let mut add = |name: &str, path: &str, front: bool| {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(name.into(), Arc::new(egui::FontData::from_owned(bytes)));
            let fam = fonts.families.entry(FontFamily::Proportional).or_default();
            if front {
                fam.insert(0, name.into());
            } else {
                fam.push(name.into());
            }
            if !front {
                fonts.families.entry(FontFamily::Monospace).or_default().push(name.into());
            }
        }
    };
    add("arial", "/System/Library/Fonts/Supplemental/Arial.ttf", true);
    add("apple-symbols", "/System/Library/Fonts/Apple Symbols.ttf", false);
    add("arial-unicode", "/System/Library/Fonts/Supplemental/Arial Unicode.ttf", false);
    add("win-arial", "C:\\Windows\\Fonts\\arial.ttf", true);
    add("win-symbols", "C:\\Windows\\Fonts\\seguisym.ttf", false);
    for dir in ["/usr/share/fonts/truetype/liberation", "/usr/share/fonts/truetype/liberation2", "/usr/share/fonts/liberation-sans", "/usr/share/fonts/liberation"] {
        add("liberation", &format!("{dir}/LiberationSans-Regular.ttf"), true);
    }
    for dir in ["/usr/share/fonts/truetype/dejavu", "/usr/share/fonts/dejavu-sans-fonts", "/usr/share/fonts/TTF"] {
        add("dejavu", &format!("{dir}/DejaVuSans.ttf"), false);
    }
    ctx.set_fonts(fonts);
}

/// Dock/window icon. eframe would otherwise put its default egui logo over the bundle icon:
/// inside SolidDraw.app the empty icon keeps the bundle's SolidDraw.icns, elsewhere (cargo run) we
/// use the same image as `make_icon`.
fn app_icon() -> egui::IconData {
    let bundled = std::env::current_exe().map(|p| p.to_string_lossy().contains(".app/Contents/MacOS")).unwrap_or(false);
    if bundled {
        return egui::IconData::default();
    }
    let size = 256;
    egui::IconData { rgba: soliddraw::icon::render_icon(size), width: size as u32, height: size as u32 }
}

fn main() -> eframe::Result<()> {
    soliddraw::macos_open::install();
    // a drawing named on the command line (`soliddraw plan.dxf`)
    for p in std::env::args_os().skip(1).map(std::path::PathBuf::from).filter(|p| p.is_file()).take(1) {
        soliddraw::macos_open::push(std::path::absolute(&p).unwrap_or(p));
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_title("SolidDraw")
            .with_min_inner_size([960.0, 620.0])
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
            .with_drag_and_drop(true)
            .with_icon(app_icon()),
        multisampling: 4,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "SolidDraw",
        options,
        Box::new(move |cc| {
            style(&cc.egui_ctx);
            let mut app = App::new();
            app.load_prefs(|k| cc.storage.and_then(|st| st.get_string(k)));
            // ⌘Q asks before it closes the window
            let ctx = cc.egui_ctx.clone();
            soliddraw::macos_open::on_quit(move || ctx.request_repaint());
            Ok(Box::new(app))
        }),
    )
}
