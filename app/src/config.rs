//! Platform-abstracted startup configuration.
//!
//! Desktop sources (semantics preserved from the pre-Android port): argv flags
//! `--verbose` / `--en` / `--el`, the `PULSE_CPU` env var, and persisted
//! preferences (`language`, `theme`). Android sources: the bundled
//! `assets/config.json` with keys `english`, `verbose`, `cpu_particles`;
//! defaults are Russian, non-verbose, GPU particles, dark theme.
use crate::locale::Language;
use crate::preferences;

pub struct AppConfig {
    pub verbose: bool,
    pub language: Language,
    /// GPU particle tracing; `false` forces the CPU tracer.
    /// Desktop: forced when `PULSE_CPU` is set. Android: `cpu_particles` key.
    pub cpu_particles: bool,
    pub theme_light: bool,
}

impl AppConfig {
    pub fn from_desktop() -> Self {
        let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
        let verbose = args.iter().any(|arg| arg == "--verbose");
        let language = args
            .iter()
            .find_map(|arg| {
                if arg == "--en" {
                    Some(Language::English)
                } else if arg == "--el" {
                    Some(Language::Greek)
                } else {
                    None
                }
            })
            .unwrap_or_else(|| Language::from_code(&preferences::load("language")));
        Self {
            verbose,
            language,
            cpu_particles: std::env::var_os("PULSE_CPU").is_none(),
            theme_light: preferences::load("theme").trim() == "light",
        }
    }

    /// Android: read `assets/config.json` through the APK's asset manager.
    #[cfg(target_os = "android")]
    pub fn from_android(app: &winit::platform::android::activity::AndroidApp) -> Self {
        use std::ffi::CString;
        use std::io::Read;
        let json = app
            .asset_manager()
            .open(&CString::new("config.json").unwrap())
            .and_then(|mut asset| {
                let mut buf = Vec::new();
                asset.read_to_end(&mut buf).ok()?;
                String::from_utf8(buf).ok()
            });
        let flag = |key: &str| json.as_deref().and_then(|text| config_bool(text, key));
        Self {
            verbose: flag("verbose").unwrap_or(false),
            language: if flag("english").unwrap_or(false) {
                Language::English
            } else {
                Language::Russian
            },
            cpu_particles: flag("cpu_particles").unwrap_or(true),
            theme_light: false,
        }
    }
}

/// Minimal boolean lookup in a flat JSON object (avoids a serde dependency).
#[cfg(target_os = "android")]
fn config_bool(json: &str, key: &str) -> Option<bool> {
    let needle = format!("\"{key}\"");
    let start = json.find(&needle)?.checked_add(needle.len())?;
    let rest = json[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}
