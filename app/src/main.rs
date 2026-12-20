// The browser uses the cdylib entry in web.rs. Keep workspace checks portable.
#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(not(target_arch = "wasm32"))]
use eframe::{egui, egui_wgpu};
#[cfg(not(target_arch = "wasm32"))]
use pulse_atlas::{config::AppConfig, locale, theme, ui::Atlas};

#[cfg(not(target_arch = "wasm32"))]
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
    #[cfg(unix)]
    if mem_bench_enabled(std::env::var_os("PULSE_MEM_BENCH")) {
        spawn_mem_sampler();
    }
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

/// PULSE_MEM_BENCH gate (capture.rs idiom): the RSS sampler is off by
/// default, so normal runs are unaffected.
#[cfg(unix)]
fn mem_bench_enabled(value: Option<std::ffi::OsString>) -> bool {
    value.is_some()
}

/// VmRSS/VmHWM (kB) from /proc status text; None when either is missing —
/// never panics. VmRSS is the per-stage figure (VmHWM is monotonic).
#[cfg(unix)]
fn parse_mem_status(status: &str) -> Option<(u64, u64)> {
    let mut rss: Option<u64> = None;
    let mut hwm: Option<u64> = None;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            rss = kib(rest);
        } else if let Some(rest) = line.strip_prefix("VmHWM:") {
            hwm = kib(rest);
        }
    }
    rss.zip(hwm)
}

#[cfg(unix)]
fn kib(rest: &str) -> Option<u64> {
    rest.split_whitespace().next().and_then(|v| v.parse().ok())
}

/// Background RSS sampler: every ~250 ms read /proc/self/status and log
/// rss_kib/hwm_kib via tracing. Touches only /proc + tracing — never
/// Gpu/wgpu objects (PATTERNS Pitfall 3).
#[cfg(unix)]
fn spawn_mem_sampler() {
    std::thread::spawn(|| {
        loop {
            if let Ok(status) = std::fs::read_to_string("/proc/self/status")
                && let Some((rss_kib, hwm_kib)) = parse_mem_status(&status)
            {
                tracing::debug!(rss_kib, hwm_kib, "mem sampler");
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    });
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
