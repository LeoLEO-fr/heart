mod exterior;
mod locale;
mod preferences;
mod realism;
mod theme;
use locale::tr;
mod camera;
#[cfg(test)]
mod capture;
mod renderer;
mod ui;

use eframe::{egui, egui_wgpu};

fn main() -> eframe::Result {
    let verbose = std::env::args_os().any(|arg| arg == "--verbose");
    init_logging(verbose);
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        verbose,
        "Pulse Atlas starting"
    );
    let mut options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: if cfg!(target_os = "ios") {
            egui::ViewportBuilder::default()
        } else {
            egui::ViewportBuilder::default()
                .with_inner_size([1280., 850.])
                .with_min_inner_size([960., 660.])
        },
        depth_buffer: 24,
        multisampling: 4,
        ..Default::default()
    };
    if let egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup {
        let backend = if cfg!(target_vendor = "apple") {
            wgpu::Backends::METAL
        } else {
            wgpu::Backends::VULKAN
        };
        setup.instance_descriptor.backends = backend.with_env();
    }
    eframe::run_native(
        tr("Pulse Atlas  ·  Cardiovascular Simulator"),
        options,
        Box::new(|cc| {
            let state = cc.wgpu_render_state.as_ref().expect("wgpu required");
            let (app, gpu) = ui::Atlas::new(
                &cc.egui_ctx,
                &state.device,
                state.target_format,
                &state.adapter,
            );
            state.renderer.write().callback_resources.insert(gpu);
            Ok(Box::new(app))
        }),
    )
}

/// Without `--verbose`: normal logs only (info from our crates, warnings elsewhere).
/// With `--verbose`: everything, including per-frame trace events. `RUST_LOG` overrides both.
fn init_logging(verbose: bool) {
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
