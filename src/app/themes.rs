//! App themes (the ▾ menu at the right of the tab strip): „Original“ with Creo's green File tab
//! and accents, and „Rot“ and „Blau“, which show the same interface with their colour in place of
//! the green.
//!
//! The code names the original colours and passes them through `tint`. In the original theme that
//! returns them unchanged. Green that carries a meaning is not passed through it and stays green
//! in every theme: „in Ordnung“, the Y axis, selected geometry, circuit boards, colour scales.
//!
//! The theme shown belongs to this window; the standard is kept in the settings and is what
//! SolidDraw starts with.

use super::icons::Icon;
use super::ribbon::theme::*;
use eframe::egui::{ecolor::Hsva, Color32};
use std::cell::Cell;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Theme {
    #[default]
    Original,
    Red,
    Blue,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Original, Theme::Red, Theme::Blue];

    pub fn name(self) -> &'static str {
        match self {
            Theme::Original => "Original",
            Theme::Red => "Rot",
            Theme::Blue => "Blau",
        }
    }

    /// Name stored in the app settings.
    pub fn key(self) -> &'static str {
        match self {
            Theme::Original => "original",
            Theme::Red => "red",
            Theme::Blue => "blue",
        }
    }

    pub fn from_key(k: &str) -> Option<Theme> {
        Theme::ALL.into_iter().find(|t| t.key() == k)
    }

    /// `c` as this theme shows it: greens become its colour in the same strength, the rest stays.
    pub fn tint(self, c: Color32) -> Color32 {
        if self == Theme::Original {
            return c;
        }
        let [r, g, b, a] = c.to_srgba_unmultiplied();
        // hue, saturation and value of the sRGB numbers (not of linear light)
        let mut h = Hsva::from_rgb([r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]);
        if !(75.0..=170.0).contains(&(h.h * 360.0)) || h.s < 0.06 {
            return c;
        }
        // (blue: that of the app icon)
        h.h = if self == Theme::Blue { 219.0 } else { 357.0 } / 360.0;
        // red and blue look darker than green, and their pale tones stronger than pale green
        h.s = if h.v > 0.9 && h.s < 0.3 { h.s * 0.6 } else { (h.s * 1.15).min(1.0) };
        h.v = h.v.powf(0.7);
        let [r, g, b] = h.to_rgb().map(|x| (x * 255.0).round() as u8);
        Color32::from_rgba_unmultiplied(r, g, b, a)
    }
}

thread_local! {
    /// the theme the interface is drawn in (everything is painted on the main thread)
    static SHOWN: Cell<Theme> = const { Cell::new(Theme::Original) };
}

pub fn shown() -> Theme {
    SHOWN.get()
}

pub fn show(t: Theme) {
    SHOWN.set(t);
}

/// An original colour as the shown theme has it.
pub fn tint(c: Color32) -> Color32 {
    shown().tint(c)
}

/// The File tab and progress bars.
pub fn file_tab() -> Color32 {
    tint(FILE_GREEN)
}

/// Active tabs, sliders, switches and highlighted text.
pub fn accent() -> Color32 {
    tint(ACCENT)
}

/// Contextual tabs on the dark tab strip.
pub fn tab_light() -> Color32 {
    match shown() {
        Theme::Original => Color32::from_rgb(150, 214, 120),
        Theme::Red => Color32::from_rgb(255, 156, 152),
        Theme::Blue => Color32::from_rgb(142, 190, 255),
    }
}

/// Icons whose green means something: ticks, axes, circuit boards, selected geometry, colour scales.
pub fn keeps_green(icon: Icon) -> bool {
    use Icon::*;
    matches!(
        icon,
        Ok | RegenOk | SkCheck | Requirements | GdtAdvisor | EzTol | Csys | AsmDefault | SelFace | SelEdge | DepthSelected
            | FabPcb | PcbGroup | PcbBoard | PcbSchematic | PcbWire | PcbLabel | PcbErc | PcbDrc | PcbUpdate | PcbOutline | PcbTrack
            | PcbVia | PcbZone | PcbFill | Pcb3d | PcbAutoroute | PcbFlip | PcbLayers
            | Slope | ShadedCurvature | Deviation | AnimOptions | Simulate | Flow | PerfOptions | Layers | PrTravel | Globe | Svg
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_keeps_every_colour() {
        for c in [FILE_GREEN, ACCENT, SEL_BG, Color32::from_rgba_unmultiplied(20, 200, 70, 90)] {
            assert_eq!(Theme::Original.tint(c), c);
        }
    }

    #[test]
    fn red_and_blue_replace_green_and_nothing_else() {
        for c in [FILE_GREEN, ACCENT, Color32::from_rgb(48, 160, 60), Color32::from_rgb(28, 112, 38), Color32::from_rgb(230, 248, 212)] {
            let t = Theme::Red.tint(c);
            assert!(t.r() > t.g() && t.r() > t.b(), "{c:?} -> {t:?}");
            let t = Theme::Blue.tint(c);
            assert!(t.b() > t.g() && t.g() >= t.r(), "{c:?} -> {t:?}");
        }
        for c in [TITLE_BG, TAB_BG, PANEL_BG, TEXT, SEL_BG, SEL_BORDER, DATUM, Color32::WHITE, Color32::BLACK, Color32::from_rgb(214, 56, 44)] {
            assert_eq!(Theme::Red.tint(c), c);
            assert_eq!(Theme::Blue.tint(c), c);
        }
    }

    #[test]
    fn key_round_trip() {
        for t in Theme::ALL {
            assert_eq!(Theme::from_key(t.key()), Some(t));
        }
        assert_eq!(Theme::from_key("blau"), None);
    }
}
