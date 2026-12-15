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
    /// Interactive and live-state color: solid strokes and traces; surface
    /// fills render it at 20% so the background shows through.
    pub accent: Color32,
    /// Accent-colored text; must stay readable on the surface behind it.
    pub accent_text: Color32,
    pub coral: Color32,
    pub blue: Color32,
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
    // iOS 18 dark: neutral grays over a black canvas, iOS system-blue accent.
    // Blood keeps the physiology convention (coral = oxygen-rich, blue = poor).
    Palette {
        bg: Color32::from_rgb(0, 0, 0),               // systemBackground
        panel: Color32::from_rgb(28, 28, 30),         // secondarySystemBackground
        surface: Color32::from_rgb(44, 44, 46),       // tertiarySystemBackground
        edge: Color32::from_rgb(58, 58, 60),          // systemGray4 divider
        text: Color32::from_rgb(255, 255, 255),       // label
        muted: Color32::from_rgb(152, 152, 158),      // secondaryLabel
        accent: Color32::from_rgb(10, 132, 255),      // systemBlue
        accent_text: Color32::from_rgb(10, 132, 255), // systemBlue
        coral: Color32::from_rgb(255, 69, 58),        // systemRed (oxygen-rich)
        // Oxygen-poor stays clearly blue but lightened off the accent blue.
        blue: Color32::from_rgb(100, 162, 255),
        chart: Color32::from_rgb(16, 16, 18), // recessed ECG canvas
        grid_major: Color32::from_rgb(40, 52, 70),
        grid_minor: Color32::from_rgb(28, 34, 44),
        grid_row: Color32::from_rgb(32, 42, 56),
        chip: Color32::from_rgba_unmultiplied(28, 28, 30, 240),
        hint: Color32::from_rgba_unmultiplied(16, 16, 18, 208),
        label: Color32::from_rgb(152, 152, 158),
        radius: 16,
        sky: 0.,
    }
}

fn light() -> Palette {
    // iOS 18 light: grouped gray canvas with white cards, iOS system-blue accent.
    Palette {
        bg: Color32::from_rgb(242, 242, 247), // systemGroupedBackground
        panel: Color32::from_rgb(255, 255, 255), // secondarySystemGroupedBackground
        surface: Color32::from_rgb(232, 232, 237), // recessed control / tile fill
        edge: Color32::from_rgb(209, 209, 214), // separator divider
        text: Color32::from_rgb(0, 0, 0),     // label
        muted: Color32::from_rgb(142, 142, 147), // systemGray secondary text
        accent: Color32::from_rgb(0, 122, 255), // systemBlue
        accent_text: Color32::from_rgb(0, 122, 255), // systemBlue
        coral: Color32::from_rgb(255, 59, 48), // systemRed (oxygen-rich)
        // Oxygen-poor stays clearly blue but lightened off the accent blue.
        blue: Color32::from_rgb(77, 159, 255),
        chart: Color32::from_rgb(240, 240, 245), // recessed ECG canvas
        grid_major: Color32::from_rgb(196, 210, 232),
        grid_minor: Color32::from_rgb(214, 222, 236),
        grid_row: Color32::from_rgb(205, 216, 234),
        chip: Color32::from_rgba_unmultiplied(255, 255, 255, 240),
        hint: Color32::from_rgba_unmultiplied(242, 242, 247, 208),
        label: Color32::from_rgb(142, 142, 147),
        radius: 16,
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
