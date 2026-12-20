//! Browser entry point. The desktop and mobile targets keep their native backends.
use crate::{locale, preferences, theme, ui::Atlas};
use eframe::egui_wgpu;
use wasm_bindgen::prelude::*;

pub(crate) mod detail;

#[wasm_bindgen]
pub async fn start(canvas: web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
    locale::init(locale::Language::from_code(&preferences::load("language")));
    theme::init(preferences::load("theme").trim() == "light");
    let mut options = eframe::WebOptions {
        depth_buffer: 24,
        ..Default::default()
    };
    if let egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup {
        setup.instance_descriptor.backends = wgpu::Backends::GL;
        setup.device_descriptor = std::sync::Arc::new(|adapter| wgpu::DeviceDescriptor {
            required_limits: wgpu::Limits::downlevel_webgl2_defaults()
                .using_resolution(adapter.limits()),
            ..Default::default()
        });
    }
    eframe::WebRunner::new()
        .start(
            canvas,
            options,
            Box::new(|cc| {
                let state = cc.wgpu_render_state.as_ref().ok_or("WebGL 2 unavailable")?;
                // No compute shaders in WebGL 2. Advance the same tracer routes in
                // Rust/WASM and keep indexed instancing and shading on the GPU.
                let (app, gpu) = Atlas::new(
                    &cc.egui_ctx,
                    &state.device,
                    state.target_format,
                    &state.adapter,
                    false,
                );
                state.renderer.write().callback_resources.insert(gpu);
                Ok(Box::new(app))
            }),
        )
        .await
}
