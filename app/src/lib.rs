//! Shared library for the desktop binary (`pulse-atlas`) and the Android
//! cdylib (`libpulse_atlas.so`). The whole module tree lives here so both
//! targets compile the same code; the desktop entry stays in `main.rs`, and
//! the Android entry (`android_main`) is added below under
//! `#[cfg(target_os = "android")]`.

pub mod camera;
pub mod config;
pub mod exterior;
pub mod locale;
pub mod preferences;
pub mod realism;
pub mod renderer;
pub mod theme;
pub mod ui;

#[cfg(test)]
mod capture;

/// Initialize logging.
///
/// Without `verbose`: normal logs only (info from our crates, warnings elsewhere).
/// With `verbose`: everything, including per-frame trace events. `RUST_LOG` overrides both.
///
/// Desktop logs to stderr via `tracing_subscriber::fmt`; Android logs to logcat
/// via the `tracing-android` layer (same EnvFilter semantics).
#[cfg(not(target_os = "android"))]
pub fn init_logging(verbose: bool) {
    use tracing_subscriber::EnvFilter;
    let default = if verbose {
        "trace"
    } else {
        "warn,pulse_atlas=info"
    };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();
}

#[cfg(target_os = "android")]
pub fn init_logging(verbose: bool) {
    use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};
    let default = if verbose {
        "trace"
    } else {
        "warn,pulse_atlas=info"
    };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default));
    // Tag is static and well under logcat's 23-byte cap; open cannot fail here.
    let layer = tracing_android::layer("pulse_atlas").expect("valid logcat tag");
    tracing_subscriber::registry()
        .with(filter)
        .with(layer)
        .init();
}
