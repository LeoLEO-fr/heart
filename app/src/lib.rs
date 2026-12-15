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

/// Android entry point: the NativeActivity glue (android-activity 0.6, via
/// winit's re-export — glue version must match winit's pinned one) calls this
/// on the app's main thread. Pattern per SPIKE.md / egui#5848 precedent.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use eframe::{Renderer, egui_wgpu};
    let config = config::AppConfig::from_android(&app);
    locale::init(config.language);
    theme::init(config.theme_light);
    init_logging(config.verbose);
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        verbose = config.verbose,
        "Pulse Atlas starting"
    );
    let mut options = eframe::NativeOptions {
        renderer: Renderer::Wgpu,
        depth_buffer: 24,
        multisampling: 4,
        // Required on Android so winit builds its event loop against the glue.
        android_app: Some(app),
        ..Default::default()
    };
    if let egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup {
        // Android exposes Vulkan through the system libvulkan.so; no
        // WGPU_BACKEND env override exists there.
        setup.instance_descriptor.backends = wgpu::Backends::VULKAN;
    }
    // No desktop viewport size — the window comes from the Activity.
    eframe::run_native(
        locale::tr("Pulse Atlas  ·  Cardiovascular Simulator"),
        options,
        Box::new(|cc| {
            let state = cc.wgpu_render_state.as_ref().expect("wgpu required");
            let (scene, gpu) = ui::Atlas::new(
                &cc.egui_ctx,
                &state.device,
                state.target_format,
                &state.adapter,
                config.cpu_particles,
            );
            state.renderer.write().callback_resources.insert(gpu);
            Ok(Box::new(scene))
        }),
    )
    .unwrap();
}
