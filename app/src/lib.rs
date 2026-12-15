//! Shared setup for the desktop binary (`pulse-atlas`) and the Android
//! cdylib (`libpulse_atlas.so`). The desktop entry stays in `main.rs`; the
//! Android entry point (`android_main`) is added under `#[cfg(target_os = "android")]`.

/// Initialize logging.
///
/// Without `verbose`: normal logs only (info from our crates, warnings elsewhere).
/// With `verbose`: everything, including per-frame trace events. `RUST_LOG` overrides both.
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
