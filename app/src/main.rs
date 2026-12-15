use eframe::{egui, egui_wgpu};
use pulse_atlas::{config::AppConfig, locale, theme, ui::Atlas};

fn main() -> eframe::Result {
    let config = AppConfig::from_desktop();
    locale::init(config.language);
    theme::init(config.theme_light);
    pulse_atlas::init_logging(config.verbose);
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        verbose = config.verbose,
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
        locale::tr("Pulse Atlas  ·  Cardiovascular Simulator"),
        options,
        Box::new(|cc| {
            let state = cc.wgpu_render_state.as_ref().expect("wgpu required");
            let (app, gpu) = Atlas::new(
                &cc.egui_ctx,
                &state.device,
                state.target_format,
                &state.adapter,
                config.cpu_particles,
            );
            state.renderer.write().callback_resources.insert(gpu);
            Ok(Box::new(app))
        }),
    )
}
