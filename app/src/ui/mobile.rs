//! Keep the desktop workspace on large iPads and reuse its panels on narrow screens.
use super::*;

pub(super) fn compact(bounds: Rect) -> bool {
    bounds.width() < 960. || bounds.height() < 660.
}

#[cfg(target_os = "ios")]
pub(super) fn insets(frame: &eframe::Frame, zoom: f32) -> Margin {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let Ok(handle) = frame.window_handle() else {
        return Margin::ZERO;
    };
    let RawWindowHandle::UiKit(window) = handle.as_raw() else {
        return Margin::ZERO;
    };
    // SAFETY: winit supplies a live UIView for the lifetime of the borrowed handle.
    // eframe calls update on the UIKit main thread. Never retain the reference.
    let view = unsafe { window.ui_view.cast::<objc2_ui_kit::UIView>().as_ref() };
    let safe = view.safeAreaInsets();
    let points = |v: f64| (v / f64::from(zoom)).ceil() as i8;
    Margin {
        top: points(safe.top),
        bottom: points(safe.bottom),
        left: points(safe.left),
        right: points(safe.right),
    }
}

impl Atlas {
    pub(super) fn compact_layout(&mut self, ui: &mut Ui, all: Rect, dt: f32) {
        let pal = palette();
        let flow = self.sim.tick(dt);
        self.guide.advance(&self.blood.segments, flow);
        if self.presentation {
            self.viewport(ui, all, dt, flow);
            return;
        }
        let width = (all.width() / 6.).min(84.);
        let x = all.center().x - width * 3.;
        for (i, (glyph, name)) in [
            ("body", MODES[0]),
            ("cells", MODES[1]),
            (
                if self.sim.paused { "play" } else { "pause" },
                if self.sim.paused { "Resume" } else { "Pause" },
            ),
            ("sliders", "Simulation"),
            ("settings", "Settings"),
            ("full", "Presentation mode  ·  F"),
        ]
        .into_iter()
        .enumerate()
        {
            let r = box_at(pos2(x + width * i as f32, all.top()), width, 52.);
            let active = if self.controls {
                i == 3
            } else {
                i == usize::from(self.mode == 2)
            };
            let res = hit(ui, r, ("mobile", i)).on_hover_text(tr(name));
            let cell = r.shrink(4.);
            ui.painter().rect_filled(
                cell,
                12.,
                if active {
                    pal.accent.gamma_multiply(0.2)
                } else {
                    pal.surface
                },
            );
            if !active {
                ui.painter()
                    .rect_stroke(cell, 12., (1., pal.edge), StrokeKind::Inside);
            }
            icon(
                ui,
                r.center(),
                glyph,
                if active || i == 2 {
                    pal.accent
                } else {
                    pal.text
                },
            );
            if res.clicked() {
                match i {
                    0..=1 => {
                        self.controls = false;
                        self.switch(if i == 0 { 0 } else { 2 });
                    }
                    2 => self.sim.paused = !self.sim.paused,
                    3 => self.controls = !self.controls,
                    4 => self.settings = true,
                    _ => {
                        self.controls = false;
                        self.presentation = true;
                    }
                }
            }
        }
        let mut content = all;
        content.min.y += 52.;
        if self.controls {
            let w = content.width().min(480.);
            let panel = Rect::from_center_size(content.center(), vec2(w, content.height()));
            ui.scope_builder(UiBuilder::new().max_rect(panel), |ui| {
                ui.set_clip_rect(panel);
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().interact_size.y = 40.;
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(tr("Reset simulation")).clicked() {
                                self.reset_sim();
                            }
                            if ui.button(tr("Recenter")).clicked() {
                                self.camera.goal = Self::home(self.mode);
                                self.following = false;
                                self.controls = false;
                            }
                            if self.mode != 2 {
                                if ui
                                    .selectable_label(
                                        self.following,
                                        tr(if self.following {
                                            "Stop following"
                                        } else {
                                            "Follow flow  →"
                                        }),
                                    )
                                    .clicked()
                                {
                                    self.toggle_follow();
                                    self.controls = false;
                                }
                                if self.circuit != 0 {
                                    ui.toggle_value(&mut self.isolate, tr("Isolate"));
                                }
                                ui.toggle_value(&mut self.labels, tr("Toggle labels"));
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(tr("ECG"));
                            for n in [3, 5, 8] {
                                ui.selectable_value(
                                    &mut self.history,
                                    n,
                                    format!("{n} {}", tr("s")),
                                );
                            }
                        });
                        let previous = (self.selected, self.mode, self.camera.goal.distance);
                        self.sidebar(ui, w);
                        if previous != (self.selected, self.mode, self.camera.goal.distance) {
                            self.controls = false;
                        }
                    });
            });
            return;
        }
        let height = if content.height() > 420. { 122. } else { 72. };
        let ecg = Rect::from_min_max(pos2(content.left(), content.bottom() - height), content.max);
        content.max.y = ecg.top();
        let narrow = content.width() < 620. || content.height() < 390.;
        let mut scene = content;
        if narrow && content.height() >= 390. {
            // Reserve room for the toolbars instead of masking the apex or arch.
            scene.min.y += 48.;
            scene.max.y -= if self.mode != 2 { 96. } else { 50. };
        }
        self.viewport(ui, scene, dt, flow);
        if narrow {
            self.compact_overlay(ui, content, scene);
        }
        if ecg.width() >= 620. && ecg.height() >= 120. {
            self.monitor(ui, ecg);
        } else {
            line(ui, ecg.left_top(), ecg.right_top(), pal.edge);
            left(ui, ecg.min + vec2(10., 15.), tr("ECG"), 14., pal.text);
            left(
                ui,
                ecg.min + vec2(10., 35.),
                format!("{:.0} {}", self.sim.params.hr, tr("bpm")),
                12.,
                pal.accent,
            );
            let trace = Rect::from_min_max(ecg.min + vec2(94., 4.), ecg.max - vec2(10., 23.));
            self.waveform(ui, trace);
            if height > 80. {
                left(
                    ui,
                    ecg.min + vec2(10., 60.),
                    tr(if self.sim.paused { "PAUSED" } else { "LIVE" }),
                    12.,
                    if self.sim.paused {
                        pal.muted
                    } else {
                        pal.accent
                    },
                );
            }
            txt(
                ui,
                ecg.center_bottom() - vec2(0., 11.),
                Align2::CENTER_CENTER,
                tr("Educational ECG approximation  ·  Non-diagnostic"),
                11.,
                pal.muted,
            );
        }
    }

    fn compact_overlay(&mut self, ui: &Ui, r: Rect, scene: Rect) {
        let pal = palette();
        let short = r.height() < 390. && r.width() >= 500.;
        let third = (r.width() - 16.) / 3.;
        if self.mode != 2 {
            for (i, key) in ["Combined", "Systemic", "Pulmonary"]
                .into_iter()
                .enumerate()
            {
                if button(
                    ui,
                    if short {
                        box_at(r.min + vec2(4., 4. + 46. * i as f32), 110., 42.)
                    } else {
                        box_at(r.min + vec2(4. + (third + 4.) * i as f32, 4.), third, 42.)
                    },
                    tr(key),
                    self.circuit == i as u8,
                ) {
                    self.choose_circuit(i as u8);
                }
            }
        } else {
            let part = &self.anatomy.parts[self.selected];
            let speed = self.flow_ratio(part);
            left(
                ui,
                r.min + vec2(12., 20.),
                format!(
                    "{}  {}× {}",
                    tr("Flow"),
                    number(format!("{speed:.2}")),
                    tr("aortic reference")
                ),
                13.,
                pal.accent,
            );
            let vp = self.camera.now.vp(scene);
            if let (Some(a), Some(b)) = (
                screen(vp, scene, v(-2., 0., 0.)),
                screen(vp, scene, v(2., 0., 0.)),
            ) && a.distance(b) > 1.
            {
                let delta = (b - a).normalized() * 18.;
                ui.painter().arrow(
                    r.right_top() + vec2(-42., 24.) - delta,
                    2. * delta,
                    (2., pal.accent),
                );
            }
        }
        let p = &self.anatomy.parts[self.selected];
        if self.labels || self.following {
            let rect = if short {
                box_at(
                    r.left_bottom() + vec2(5., -47.),
                    (r.width() * 0.32).min(255.),
                    42.,
                )
            } else {
                box_at(r.left_bottom() + vec2(5., -47.), r.width() - 10., 42.)
            };
            let name = self.anatomy.label(self.selected, tr);
            let name_width = ui
                .painter()
                .layout_no_wrap(name.clone(), FontId::proportional(13.), pal.accent)
                .size()
                .x;
            let response = hit(ui, rect, "mobile-selection");
            tile(ui, rect, pal.accent.gamma_multiply(0.2));
            txt(
                ui,
                rect.center() + vec2(6., 0.),
                Align2::CENTER_CENTER,
                name,
                13. * ((rect.width() - 36.) / name_width).min(1.),
                pal.accent,
            );
            if response.clicked() {
                self.controls = true;
            }
            ui.painter().circle_filled(
                rect.left_center() + vec2(12., 0.),
                4.,
                if p.oxygen > 0.5 { pal.coral } else { pal.blue },
            );
            if let Some(pt) = screen(
                self.camera.now.vp(scene),
                scene,
                self.structure_center(self.selected),
            ) && self.mode != 2
                && scene.shrink(12.).contains(pt)
            {
                ui.painter().circle_stroke(pt, 7., (1.5, pal.accent));
            }
        }
        if self.mode != 2 {
            for (i, (key, d)) in VIEW_PRESETS.into_iter().enumerate() {
                let rect = if short {
                    box_at(r.right_top() + vec2(-114., 4. + 46. * i as f32), 110., 42.)
                } else {
                    box_at(
                        r.left_bottom() + vec2(4. + (third + 4.) * i as f32, -93.),
                        third,
                        42.,
                    )
                };
                if self.mode == 1 {
                    if button(ui, rect, tr(["Heart", "Heart section", "Focus"][i]), i == 1) {
                        self.section_action(i);
                        break;
                    }
                } else {
                    let section = i == 2 && self.section_available();
                    if button(
                        ui,
                        rect,
                        tr(if section { "Heart section" } else { key }),
                        !section && preset_active(self.camera.goal.distance, d),
                    ) {
                        self.select_preset(i, false);
                        break;
                    }
                }
            }
        }
    }
}
