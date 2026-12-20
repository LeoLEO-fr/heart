//! Keep the high-detail GLBs out of the initial WASM. Only expose the pair
//! after both downloads have passed the browser's subresource integrity checks.
use crate::{locale::tr, realism::Realism};
use eframe::egui;
use std::cell::Cell;
use std::sync::OnceLock;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};

pub(crate) struct Assets {
    pub heart: Vec<u8>,
    pub interior: Vec<u8>,
}
static ASSETS: OnceLock<Assets> = OnceLock::new();

pub(crate) fn assets() -> &'static Assets {
    ASSETS.get().expect("High is gated on both assets")
}

#[derive(Clone, Copy, PartialEq)]
enum Download {
    Idle,
    Loading,
    Failed,
}
thread_local! {
    static STATE: Cell<Download> = const { Cell::new(Download::Idle) };
}

async fn fetch(path: &str, integrity: Option<&str>) -> Result<Vec<u8>, JsValue> {
    let opts = web_sys::RequestInit::new();
    opts.set_integrity(integrity.ok_or("Run packaging/web/build.py to include High assets")?);
    let response: web_sys::Response = JsFuture::from(
        web_sys::window()
            .ok_or("No window")?
            .fetch_with_str_and_init(path, &opts),
    )
    .await?
    .dyn_into()?;
    if !response.ok() {
        return Err(response.status_text().into());
    }
    let buffer = JsFuture::from(response.array_buffer()?).await?;
    Ok(js_sys::Uint8Array::new(&buffer).to_vec())
}

async fn download() -> Result<Assets, JsValue> {
    Ok(Assets {
        heart: fetch("human-heart.glb", option_env!("PULSE_HEART_SRI")).await?,
        interior: fetch("interior.glb", option_env!("PULSE_INTERIOR_SRI")).await?,
    })
}

pub(crate) fn available(requested: Realism, ctx: &egui::Context, rect: egui::Rect) -> Realism {
    if requested != Realism::High || ASSETS.get().is_some() {
        return requested;
    }
    if STATE.get() == Download::Idle {
        STATE.set(Download::Loading);
        let repaint = ctx.clone();
        spawn_local(async move {
            match download().await {
                Ok(pair) => {
                    let _ = ASSETS.set(pair);
                }
                Err(_) => STATE.set(Download::Failed),
            }
            repaint.request_repaint();
        });
    }

    egui::Area::new(egui::Id::new("web-detail"))
        .fixed_pos(rect.center_top() + egui::vec2(0., 58.))
        .pivot(egui::Align2::CENTER_TOP)
        .movable(false)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if STATE.get() == Download::Failed {
                        ui.label(tr("Model unavailable. Using Medium."));
                        if ui.button(tr("Retry")).clicked() {
                            STATE.set(Download::Idle);
                        }
                    } else {
                        ui.spinner();
                        ui.label(tr("Loading detailed anatomy…"));
                    }
                });
            });
        });
    Realism::Medium
}
