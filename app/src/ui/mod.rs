use crate::locale::{number, tr};
use crate::{
    camera::{Camera, Pose, screen},
    realism::Realism,
    renderer::{Draw, Frame, Gpu},
};
use anatomy::{self as an, Id, Kind, v};
use eframe::{egui::*, egui_wgpu};
use simulation::{Cell, Sim, blood::Blood};
use std::{sync::Arc, time::Instant};
use tracing::{debug, info, warn};
mod panels;
mod viewport;
mod widgets;
use widgets::*;

const BG: Color32 = Color32::from_rgb(12, 19, 30);
const TILE: Color32 = Color32::from_rgb(20, 31, 46);
const EDGE: Color32 = Color32::from_rgb(36, 51, 69);
const WHITE: Color32 = Color32::from_rgb(231, 239, 250);
const SUB: Color32 = Color32::from_rgb(147, 167, 191);
const TEAL: Color32 = Color32::from_rgb(59, 223, 199);
const RED: Color32 = Color32::from_rgb(255, 87, 105);
const BLUE: Color32 = Color32::from_rgb(78, 154, 255);
const ACTIVE: Color32 = Color32::from_rgb(19, 57, 61);
const MODES: [&str; 3] = ["Anatomy", "Heart section", "Microscopy"];

pub struct Atlas {
    anatomy: Arc<an::Atlas>,
    pub(crate) realism: Realism,
    settings: bool,
    save_failed: bool,
    blood: Arc<Blood>,
    camera: Camera,
    sim: Sim,
    last: Instant,
    mode: usize,
    selected: Id,
    circuit: u8,
    isolate: bool,
    labels: bool,
    references: bool,
    cells: bool,
    presentation: bool,
    reset: bool,
    following: bool,
    guide: Cell,
    history: usize,
    backend: wgpu::Backend,
    tracer_backend: &'static str,
    software: bool,
    extra: bool,
    detail: bool,
}
impl Atlas {
    pub fn new(
        ctx: &Context,
        d: &wgpu::Device,
        format: wgpu::TextureFormat,
        adapter: &wgpu::Adapter,
    ) -> (Self, Gpu) {
        let anatomy = Arc::new(an::Atlas::build());
        debug!(parts = anatomy.parts.len(), "built procedural anatomy");
        let software = adapter.get_info().device_type == wgpu::DeviceType::Cpu;
        debug!(
            backend = ?adapter.get_info().backend,
            device = %adapter.get_info().name,
            device_type = ?adapter.get_info().device_type,
            software,
            "graphics adapter"
        );
        let blood = Arc::new(Blood::new(&anatomy));
        let compute = adapter
            .get_downlevel_capabilities()
            .flags
            .contains(wgpu::DownlevelFlags::COMPUTE_SHADERS)
            && d.limits().max_storage_buffers_per_shader_stage >= 3
            && size_of_val(blood.segments.geometry.as_slice())
                .max(size_of_val(blood.segments.routes.as_slice()))
                .max(size_of_val(blood.seeds.as_slice()))
                <= d.limits().max_storage_buffer_binding_size as usize
            && std::env::var_os("PULSE_CPU").is_none();
        let gpu = Gpu::new(d, format, anatomy.clone(), blood.clone(), compute);
        let tracer_backend = if !compute {
            "CPU"
        } else if software {
            "software compute"
        } else {
            "GPU"
        };
        info!(compute, %tracer_backend, "particle tracer backend");
        let realism = Realism::load(software);
        debug!(realism = %realism.name(), "graphics quality");
        let mut style = Style {
            visuals: Visuals::dark(),
            ..Default::default()
        };
        let theme = &mut style.visuals;
        theme.panel_fill = BG;
        theme.window_fill = BG;
        theme.window_corner_radius = CornerRadius::same(16);
        theme.window_stroke = Stroke::new(1_f32, EDGE);
        theme.popup_shadow = Shadow::NONE;
        theme.override_text_color = Some(WHITE);
        theme.selection.bg_fill = ACTIVE;
        theme.selection.stroke = Stroke::new(1.5_f32, TEAL);
        theme.extreme_bg_color = BG;
        theme.faint_bg_color = TILE;
        for (widget, fill, text) in [
            (&mut theme.widgets.noninteractive, BG, SUB),
            (&mut theme.widgets.inactive, TILE, WHITE),
            (&mut theme.widgets.hovered, EDGE, WHITE),
            (&mut theme.widgets.active, ACTIVE, TEAL),
            (&mut theme.widgets.open, ACTIVE, TEAL),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.fg_stroke.color = text;
            widget.bg_stroke = Stroke::new(1_f32, EDGE);
            widget.corner_radius = CornerRadius::same(8);
            widget.expansion = 0.;
        }
        style.animation_time = 0.14;
        style.spacing.item_spacing = vec2(8., 6.);
        style.spacing.window_margin = Margin::same(18);
        style.spacing.button_padding = vec2(10., 6.);
        style.spacing.interact_size.y = 28.;
        ctx.set_style(style);
        let mut fonts = FontDefinitions::default();
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(1, "Hack".to_owned());
        ctx.set_fonts(fonts);
        let guide = blood.seeds[0];
        (
            Self {
                anatomy,
                blood,
                camera: Camera::new(Self::home(0)),
                sim: Sim::default(),
                last: Instant::now(),
                mode: 0,
                selected: an::AORTA,
                circuit: 0,
                isolate: false,
                labels: true,
                references: true,
                cells: true,
                presentation: false,
                reset: false,
                following: false,
                guide,
                history: 5,
                backend: adapter.get_info().backend,
                tracer_backend,
                software,
                realism,
                settings: false,
                save_failed: false,
                extra: false,
                detail: true,
            },
            gpu,
        )
    }
    fn home(mode: usize) -> Pose {
        match mode {
            1 => Pose::front(v(0.6, 0.6, 0.), 29.),
            2 => Pose::front(v(0., 0., 0.), 12.),
            _ => Pose::front(v(0., 0.8, 0.), 62.),
        }
    }
    fn switch(&mut self, mode: usize) {
        self.following = false;
        if mode == 2 && !self.anatomy.parts[self.selected].vessel() {
            self.selected = match self.selected {
                an::RA | an::TRICUSPID => self.anatomy.unique("Superior vena cava"),
                an::RV | an::PULMONIC => self.anatomy.unique("Pulmonary trunk"),
                an::LA | an::MITRAL => self.anatomy.unique("Left superior pulmonary vein"),
                an::LEFT_LUNG | an::RIGHT_LUNG => self
                    .anatomy
                    .ipsilateral("Alveolar capillaries", self.selected),
                _ => None,
            }
            .unwrap_or(an::AORTA);
        }
        if mode == 2 && self.mode != 2 {
            self.camera.now = Pose::front(v(0., 0., 0.), 28.);
        } else if self.mode == 2 && mode != 2 {
            self.camera.now = Pose::front(self.anatomy.parts[self.selected].center, 4.);
        }
        if mode == 1 && self.selected >= 8 {
            self.selected = an::LV
        }
        self.mode = mode;
        debug!(mode, "view mode changed");
        self.camera.goal = Self::home(mode);
        self.circuit = 0;
        self.isolate = false;
    }
    fn imported_section(&self) -> bool {
        self.mode == 1 && self.realism != Realism::Low
    }
    fn structure_center(&self, id: Id) -> glam::Vec3 {
        if self.imported_section() && id < 8 {
            glam::Vec3::from_slice(&crate::exterior::LANDMARKS[id])
        } else {
            self.anatomy.parts[id].center
        }
    }
    fn focus(&mut self, id: Id) {
        self.following = false;
        self.selected = id;
        if self.mode == 2 {
            return;
        }
        let p = &self.anatomy.parts[id];
        if self.isolate && self.circuit != p.circuit {
            self.isolate = false
        }
        if id == 8 || id == 9 {
            self.mode = 0;
            self.references = true
        }
        if id < 8 {
            self.mode = 1
        } else if p.vessel()
            && (self.imported_section() || p.radius < 0.52 || p.center.length() > 14.)
        {
            self.mode = 0
        }
        let dist = if id < 8 {
            18.
        } else if p.kind == Kind::Lung {
            44.
        } else {
            (p.length * 1.9).clamp(4., 54.)
        };
        self.camera.goal = Pose::front(self.structure_center(id), dist);
    }
    fn reset_sim(&mut self) {
        debug!("simulation reset to defaults");
        self.sim = Sim::default();
        self.reset = true;
        self.following = false;
        self.guide = self.blood.seeds[0];
    }
    pub(crate) fn render(&mut self, ctx: &Context, dt: f32) {
        if ctx.input(|i| i.key_pressed(Key::Space)) {
            self.sim.paused = !self.sim.paused;
            info!(paused = self.sim.paused, "simulation pause toggled");
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.settings = false;
            self.presentation = false;
            self.following = false
        }
        if ctx.input(|i| i.key_pressed(Key::F)) {
            self.presentation = !self.presentation
        }
        if self.settings {
            let mut open = true;
            Window::new(tr("Settings"))
                .id(eframe::egui::Id::new("preferences"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_width(358.);
                    ui.spacing_mut().item_spacing = vec2(8., 12.);
                    ui.add_space(3.);
                    ui.label(RichText::new(tr("Language")).color(SUB));
                    ui.horizontal(|ui| {
                        let mut language = crate::locale::current();
                        for (value, label) in crate::locale::Language::CHOICES {
                            if ui.selectable_value(&mut language, value, label).clicked() {
                                let saved = crate::locale::select(value);
                                self.save_failed = saved.is_err();
                                debug!(?value, "language changed");
                                if let Err(error) = saved {
                                    warn!(%error, "language choice not persisted");
                                }
                                ctx.send_viewport_cmd(ViewportCommand::Title(
                                    tr("Pulse Atlas  ·  Cardiovascular Simulator").to_owned(),
                                ));
                                ctx.request_repaint();
                            }
                        }
                    });
                    ui.separator();
                    ui.label(RichText::new(tr("Graphics quality")).color(SUB));
                    ui.horizontal(|ui| {
                        for level in Realism::ALL {
                            if ui
                                .selectable_value(&mut self.realism, level, tr(level.name()))
                                .clicked()
                            {
                                let saved = level.save();
                                self.save_failed = saved.is_err();
                                debug!(realism = %level.name(), "graphics quality changed");
                                if let Err(error) = saved {
                                    warn!(%error, "graphics quality not persisted");
                                }
                            }
                        }
                    });
                    ui.label(tr(match self.realism {
                        Realism::Low => "Original heart and vessels",
                        Realism::Medium => "Reduced Grab3D heart and original vessels",
                        Realism::High => "Full Grab3D heart and detailed vessels",
                    }));
                    if self.save_failed {
                        ui.colored_label(RED, tr("Setting applies to this session only"));
                    }
                });
            self.settings = open;
        }
        CentralPanel::default().frame(egui_frame()).show(ctx, |ui| {
            let all = ui.max_rect();
            let top = all.top() + if self.presentation { 0. } else { 66. };
            let right = all.right()
                - if self.presentation {
                    0.
                } else {
                    (all.width() * 0.234).clamp(288., 354.)
                };
            let bottom = all.bottom()
                - if self.presentation {
                    0.
                } else {
                    (all.height() * 0.183).clamp(126., 190.)
                };
            let view = if self.presentation {
                all
            } else {
                Rect::from_min_max(pos2(all.left() + 12., top), pos2(right - 4., bottom - 6.))
            };
            if !self.presentation {
                backdrop(ui, all);
                ui.painter().add(glass_shadow(view));
                self.nav(ui, Rect::from_min_max(all.min, pos2(all.right(), top)));
                let side = Rect::from_min_max(pos2(right, top), all.max - vec2(0., 10.));
                ui.scope_builder(
                    UiBuilder::new().max_rect(side.shrink2(vec2(0., 1.))),
                    |ui| {
                        ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| self.sidebar(ui, side.width()));
                    },
                );
            }
            let flow = self.sim.tick(dt);
            self.guide.advance(&self.blood.segments, flow);
            self.viewport(ui, view, dt, flow);
            if !self.presentation {
                self.monitor(
                    ui,
                    Rect::from_min_max(
                        view.left_bottom() + vec2(0., 10.),
                        pos2(view.right(), all.bottom() - 12.),
                    ),
                )
            }
        });
    }
}
fn egui_frame() -> eframe::egui::Frame {
    eframe::egui::Frame::NONE.fill(BG)
}
impl eframe::App for Atlas {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(0.1);
        self.last = now;
        self.render(ctx, dt);
        let settled = self.camera.settled();
        if !self.sim.paused || !settled {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
    }
}
#[cfg(test)]
impl Atlas {
    pub fn check_mode(&self, idx: usize) {
        assert_eq!(self.settings, idx == 8);
        assert_eq!(self.extra, idx >= 11);
        assert_eq!(self.presentation, idx == 12);
        if idx >= 9 {
            assert_eq!(self.mode, 1);
        } else if idx >= 5 {
            assert_eq!(self.camera.goal.distance, 29.);
            assert_eq!(self.mode, 0);
        } else if idx == 4 {
            assert_eq!(self.circuit, 2);
            assert!(self.isolate && self.sim.paused);
            assert!(self.sim.params.hr > 90.);
        } else {
            assert_eq!(self.mode, idx % 3);
        }
        if idx == 3 {
            assert_eq!(self.camera.goal.distance, 310.)
        }
    }
}
