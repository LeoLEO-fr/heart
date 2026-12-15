//! Dark and light palettes from DESIGN.md §2. The light palette extends the
//! warm-paper scheme with derived tokens where DESIGN.md stops short.
use crate::preferences;
use eframe::egui::Color32;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Theme {
    Dark,
    Light,
}

pub struct Palette {
    pub bg: Color32,
    /// Soft blue-gray chrome panels (nav, sidebar, monitor) that lift off the
    /// deep canvas — derived, since DESIGN.md fixes bg/surface but not panels.
    pub panel: Color32,
    pub surface: Color32,
    pub edge: Color32,
    pub text: Color32,
    pub muted: Color32,
    /// Interactive and live-state color: strokes, fills, traces.
    pub accent: Color32,
    /// Accent-colored text; must stay readable on the surface behind it.
    pub accent_text: Color32,
    pub coral: Color32,
    pub blue: Color32,
    pub active: Color32,
    /// ECG canvas and its grid.
    pub chart: Color32,
    pub grid_major: Color32,
    pub grid_minor: Color32,
    pub grid_row: Color32,
    /// Floating label chips over the 3D scene.
    pub chip: Color32,
    pub hint: Color32,
    /// Dim annotation leader lines and inactive label text.
    pub label: Color32,
    pub radius: u8,
    /// Shader mix factor: 0.0 dark, 1.0 light.
    pub sky: f32,
}

fn dark() -> Palette {
    Palette {
        bg: Color32::from_rgb(12, 19, 30),
        panel: Color32::from_rgb(26, 40, 54),
        surface: Color32::from_rgb(20, 31, 46),
        edge: Color32::from_rgb(36, 51, 69),
        text: Color32::from_rgb(231, 239, 250),
        muted: Color32::from_rgb(147, 167, 191),
        accent: Color32::from_rgb(59, 223, 199),
        accent_text: Color32::from_rgb(59, 223, 199),
        coral: Color32::from_rgb(255, 87, 105),
        blue: Color32::from_rgb(78, 154, 255),
        active: Color32::from_rgb(19, 57, 61),
        chart: Color32::from_rgb(8, 17, 26),
        grid_major: Color32::from_rgb(25, 57, 65),
        grid_minor: Color32::from_rgb(15, 35, 45),
        grid_row: Color32::from_rgb(18, 41, 49),
        chip: Color32::from_rgba_unmultiplied(15, 26, 41, 240),
        hint: Color32::from_rgba_unmultiplied(10, 18, 31, 208),
        label: Color32::from_rgb(125, 155, 178),
        radius: 12,
        sky: 0.,
    }
}

fn light() -> Palette {
    Palette {
        bg: Color32::from_rgb(242, 240, 227),        // warm paper
        panel: Color32::from_rgb(239, 234, 219),     // derived: chrome panel
        surface: Color32::from_rgb(247, 244, 234),   // derived: raised card
        edge: Color32::from_rgb(213, 207, 189),      // derived: divider
        text: Color32::from_rgb(46, 46, 46),         // ink
        muted: Color32::from_rgb(114, 109, 95),      // derived
        accent: Color32::from_rgb(99, 247, 139),     // green accent
        accent_text: Color32::from_rgb(31, 133, 78), // derived: readable on paper
        coral: Color32::from_rgb(247, 111, 83),
        blue: Color32::from_rgb(98, 135, 245),
        active: Color32::from_rgb(221, 234, 212), // derived: selected state
        chart: Color32::from_rgb(232, 227, 208),  // derived: recessed canvas
        grid_major: Color32::from_rgb(191, 184, 160),
        grid_minor: Color32::from_rgb(211, 205, 184),
        grid_row: Color32::from_rgb(201, 194, 171),
        chip: Color32::from_rgba_unmultiplied(250, 247, 238, 240),
        hint: Color32::from_rgba_unmultiplied(242, 240, 227, 208),
        label: Color32::from_rgb(109, 104, 91),
        radius: 13,
        sky: 1.,
    }
}

static THEME: AtomicU8 = AtomicU8::new(Theme::Dark as u8);
/// Set the startup theme (fed from [`crate::config::AppConfig`]).
/// Defaults to dark until initialized.
pub fn init(light: bool) {
    THEME.store(
        if light {
            Theme::Light as u8
        } else {
            Theme::Dark as u8
        },
        Ordering::Relaxed,
    );
}

pub fn current() -> Theme {
    if THEME.load(Ordering::Relaxed) == 1 {
        Theme::Light
    } else {
        Theme::Dark
    }
}

pub fn select(theme: Theme) -> std::io::Result<()> {
    THEME.store(theme as u8, Ordering::Relaxed);
    preferences::save(
        "theme",
        if theme == Theme::Light {
            "light"
        } else {
            "dark"
        },
    )
}

pub fn palette() -> Palette {
    match current() {
        Theme::Dark => dark(),
        Theme::Light => light(),
    }
}

#[test]
fn theme_choice_persists() {
    select(Theme::Light).unwrap();
    assert_eq!(current(), Theme::Light);
    assert_eq!(preferences::load("theme"), "light");
    assert!(palette().sky > 0.5);
    select(Theme::Dark).unwrap();
    assert_eq!(current(), Theme::Dark);
    assert_eq!(preferences::load("theme"), "dark");
    assert!(palette().sky < 0.5);
}
