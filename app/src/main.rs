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

// PULSE_MEM_BENCH gate (capture.rs idiom): sampler off by default.
#[cfg(unix)]
fn mem_bench_enabled(_value: Option<std::ffi::OsString>) -> bool {
    false
}

#[cfg(unix)]
fn parse_mem_status(_status: &str) -> Option<(u64, u64)> {
    None
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn mem_status_parser_reads_rss_and_hwm() {
        let fixture = "Name:\tpulse-atlas\nVmPeak:\t 2097152 kB\nVmHWM:\t 1234567 kB\nVmRSS:\t  987654 kB\nThreads:\t8\n";
        assert_eq!(parse_mem_status(fixture), Some((987654, 1234567)));
        assert_eq!(parse_mem_status("VmRSS:\t 42 kB\n"), None);
        assert_eq!(parse_mem_status(""), None);
        assert_eq!(parse_mem_status("VmHWM:\t 7 kB\nVmRSS:\t bogus kB\n"), None);
    }

    #[test]
    fn mem_bench_gate_is_off_by_default() {
        assert!(!mem_bench_enabled(None));
        assert!(mem_bench_enabled(Some(std::ffi::OsString::from("1"))));
    }
}
