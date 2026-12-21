use crate::locale::{number, tr};
use crate::theme::{self, Palette};
use crate::{
    camera::{Camera, Pose, screen},
    realism::Realism,
    renderer::{Draw, Frame, Gpu},
};
use anatomy::{self as an, Id, Kind, v};
use eframe::{egui::*, egui_wgpu};
use simulation::{Cell, Sim, blood::Blood};
use std::sync::Arc;
use tracing::{debug, info, warn};
use web_time::Instant;
mod directory;
mod mobile;
mod panels;
mod viewport;
mod widgets;
use widgets::*;

// Restrained type scale from DESIGN.md §2: four steps plus one display size.
const TITLE: f32 = 20.;
const SECTION: f32 = 16.;
const BODY: f32 = 13.5;
const CAPTION: f32 = 11.5;
const DISPLAY: f32 = 30.;
const MODES: [&str; 2] = ["Anatomy", "Microscopy"];
// Anatomy view presets shared by the desktop and compact layouts (name, camera distance).
const VIEW_PRESETS: [(&str, f32); 3] = [("Full body", 310.), ("Thorax", 62.), ("Heart", 29.)];

fn preset_goal(d: f32) -> Pose {
    Pose::front(v(0., if d > 200. { -40. } else { 0.8 }, 0.), d)
}

fn preset_active(current: f32, d: f32) -> bool {
    (current - d).abs() < 0.1
}

pub(crate) fn palette() -> Palette {
    theme::palette()
}

fn apply_style(ctx: &Context) {
    let p = palette();
    // Pin egui to the in-app choice before setting its active style. Otherwise
    // the browser's first prefers-color-scheme event can switch to an unstyled palette.
    ctx.set_theme(if p.sky > 0.5 {
        Theme::Light
    } else {
        Theme::Dark
    });
    let radius = CornerRadius::same(p.radius);
    let mut style = Style {
        visuals: if p.sky > 0.5 {
            Visuals::light()
        } else {
            Visuals::dark()
        },
        ..Default::default()
    };
    style.visuals.panel_fill = p.bg;
    style.visuals.window_fill = p.surface;
    style.visuals.window_stroke = Stroke::new(1_f32, p.edge);
    style.visuals.override_text_color = Some(p.text);
    style.visuals.selection.bg_fill = p.accent.gamma_multiply(0.2);
    style.visuals.hyperlink_color = p.accent_text;
    style.visuals.widgets.hovered.bg_fill = p.edge;
    style.visuals.widgets.inactive.bg_fill = p.surface;
    style.visuals.widgets.inactive.weak_bg_fill = p.surface;
    style.visuals.widgets.hovered.weak_bg_fill = p.edge;
    style.visuals.extreme_bg_color = p.surface;
    style.visuals.window_corner_radius = radius;
    style.visuals.menu_corner_radius = radius;
    // Hairline dividers use the border token, never a default gray.
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, p.edge);
    for widget in [
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
    ] {
        widget.corner_radius = radius;
    }
    // Selected state is the accent at 20% over the background; the glyph stays solid.
    style.visuals.widgets.active.bg_fill = p.accent.gamma_multiply(0.2);
    style.visuals.widgets.active.weak_bg_fill = p.accent.gamma_multiply(0.2);
    style.visuals.widgets.active.bg_stroke = Stroke::new(1_f32, p.edge);
    style.visuals.widgets.active.fg_stroke = Stroke::new(2_f32, p.accent_text);
    style.spacing.item_spacing = vec2(14., 12.);
    ctx.set_style(style);
    let mut fonts = FontDefinitions::default();
    fonts
        .families
        .get_mut(&FontFamily::Proportional)
        .unwrap()
        .insert(1, "Hack".to_owned());
    ctx.set_fonts(fonts);
}

pub struct Atlas {
    anatomy: Arc<an::Atlas>,
    pub(crate) realism: Realism,
    safe_area: Margin,
    controls: bool,
    settings: bool,
    save_failed: bool,
    blood: Arc<Blood>,
    camera: Camera,
    sim: Sim,
    last: Instant,
    steady: bool,
    mode: usize,
    selected: Id,
    directory: directory::Directory,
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
        cpu_particles: bool,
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
        debug!(
            storage_bytes = blood.segments.storage_bytes(),
            seeds = blood.seeds.len(),
            "built blood storage"
        );
        let compute = adapter
            .get_downlevel_capabilities()
            .flags
            .contains(wgpu::DownlevelFlags::COMPUTE_SHADERS)
            && d.limits().max_storage_buffers_per_shader_stage >= 3
            && size_of_val(blood.segments.geometry.as_slice())
                .max(size_of_val(blood.segments.routes.as_slice()))
                .max(size_of_val(blood.seeds.as_slice()))
                <= d.limits().max_storage_buffer_binding_size as usize
            && cpu_particles;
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
        apply_style(ctx);
        let guide = blood.seeds[0];
        (
            Self {
                anatomy,
                blood,
                camera: Camera::new(Self::home(0)),
                sim: Sim::default(),
                last: Instant::now(),
                steady: false,
                mode: 0,
                selected: an::AORTA,
                directory: Default::default(),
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
                safe_area: Margin::ZERO,
                controls: false,
                settings: false,
                save_failed: false,
                extra: false,
                detail: true,
            },
            gpu,
        )
    }
    fn flow_ratio(&self, part: &an::Part) -> f32 {
        simulation::blood::profile(part).0 / 29. * self.sim.params.velocity()
            / simulation::Params::default().velocity()
    }
    fn home(mode: usize) -> Pose {
        match mode {
            1 => Pose::front(v(0.6, 0., 0.), 25.),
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
    // Keep the home view opaque. After a user explicitly focuses the heart,
    // offer a separate dissection view in the same slot on wide and narrow screens.
    fn section_available(&self) -> bool {
        self.mode == 0 && self.selected < 8 && !self.following && self.camera.goal.distance <= 29.1
    }
    fn select_preset(&mut self, index: usize, desktop: bool) {
        if index == 2 && self.section_available() {
            self.switch(1);
            return;
        }
        self.following = false;
        if index == 2 {
            if desktop {
                self.realism = Realism::High;
            }
            self.selected = an::LV;
        }
        self.camera.goal = preset_goal(VIEW_PRESETS[index].1);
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
        if p.vessel() && (self.imported_section() || p.radius < 0.52 || p.center.length() > 14.) {
            self.mode = 0
        }
        let dist = if self.imported_section() && id < 8 {
            if id < 4 { 8. } else { 5.8 }
        } else if id < 8 {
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
        if !ctx.wants_keyboard_input() && ctx.input(|i| i.key_pressed(Key::Space)) {
            self.sim.paused = !self.sim.paused;
            info!(paused = self.sim.paused, "simulation pause toggled");
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.settings = false;
            self.presentation = false;
            self.following = false
        }
        if !ctx.wants_keyboard_input() && ctx.input(|i| i.key_pressed(Key::F)) {
            self.presentation = !self.presentation
        }
        let safe = ctx.screen_rect() - self.safe_area;
        if self.settings {
            let mut open = true;
            Window::new(tr("Settings"))
                .id(eframe::egui::Id::new("preferences"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .constrain_to(safe)
                .anchor(
                    Align2::CENTER_CENTER,
                    safe.center() - ctx.screen_rect().center(),
                )
                .vscroll(true)
                .default_height(278.)
                .max_height((safe.height() - 56.).max(1.))
                .show(ctx, |ui| {
                    ui.set_width((safe.width() - 30.).min(320.));
                    ui.label(tr("Language"));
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
                    ui.label(tr("Theme"));
                    ui.horizontal(|ui| {
                        let mut current = crate::theme::current();
                        for (value, label) in [
                            (crate::theme::Theme::Dark, tr("Dark")),
                            (crate::theme::Theme::Light, tr("Light")),
                        ] {
                            if ui.selectable_value(&mut current, value, label).clicked() {
                                let saved = crate::theme::select(value);
                                self.save_failed = saved.is_err();
                                debug!(?value, "theme changed");
                                if let Err(error) = saved {
                                    warn!(%error, "theme choice not persisted");
                                }
                                apply_style(ctx);
                                ctx.request_repaint();
                            }
                        }
                    });
                    ui.separator();
                    ui.label(tr("Graphics quality"));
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
                        ui.colored_label(
                            palette().coral,
                            tr("Setting applies to this session only"),
                        );
                    }
                });
            self.settings = open;
        }
        CentralPanel::default().frame(egui_frame()).show(ctx, |ui| {
            let all = ui.max_rect() - self.safe_area;
            if mobile::compact(all) {
                self.compact_layout(ui, all, dt);
                return;
            }
            self.controls = false;
            let pal = palette();
            let flow = self.sim.tick(dt);
            self.guide.advance(&self.blood.segments, flow);
            if self.presentation {
                self.viewport(ui, all, dt, flow);
                return;
            }
            // Floating rounded cards lift off the deep canvas (DESIGN.md §2):
            // nav, sidebar and monitor are separate soft surfaces with hairline
            // edges and generous gutters instead of one full-bleed chrome field.
            let m = 12.; // canvas margin
            let g = 10.; // gutter between cards
            let side_w = (all.width() * 0.234).clamp(288., 354.);
            let mon_h = (all.height() * 0.183).clamp(126., 190.);
            let nav = Rect::from_min_max(
                all.min + vec2(m, m),
                pos2(all.right() - m, all.top() + m + 58.),
            );
            let side_top = nav.bottom() + g;
            let side = Rect::from_min_max(
                pos2(all.right() - m - side_w, side_top),
                pos2(all.right() - m, all.bottom() - m),
            );
            let mon = Rect::from_min_max(
                pos2(all.left() + m, all.bottom() - m - mon_h),
                pos2(side.left() - g, all.bottom() - m),
            );
            let view = Rect::from_min_max(
                pos2(all.left() + m, side_top),
                pos2(side.left() - g, mon.top() - g),
            );
            card(ui, nav, &pal);
            self.nav(ui, nav);
            card(ui, side, &pal);
            ui.scope_builder(
                UiBuilder::new().max_rect(side.shrink2(vec2(16., 14.))),
                |ui| {
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.sidebar(ui, side.width() - 32.));
                },
            );
            self.viewport(ui, view, dt, flow);
            card(ui, mon, &pal);
            self.monitor(ui, mon);
        });
    }
}
fn egui_frame() -> eframe::egui::Frame {
    eframe::egui::Frame::NONE.fill(palette().bg)
}
impl eframe::App for Atlas {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        #[cfg(target_os = "ios")]
        {
            self.safe_area = mobile::insets(_frame, ctx.zoom_factor());
        }
        let now = Instant::now();
        // Clamp dt to 0.1 s: resuming from background (Android lifecycle) can
        // produce a huge delta — a known bug class; the clamp keeps the sim
        // clock sane on resume.
        let dt = (now - self.last).as_secs_f32().min(0.1);
        self.last = now;
        self.render(ctx, dt);
        if !self.steady {
            self.steady = true;
            info!(
                retained_bytes = crate::exterior::retained_bytes(),
                "ui steady"
            );
        }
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
    pub fn inspect_composite(&mut self, name: &str) {
        let section = name.contains("section") || name == "composite-systole";
        self.switch(if section { 1 } else { 0 });
        self.realism = if name.ends_with("medium") {
            Realism::Medium
        } else {
            Realism::High
        };
        self.camera = Camera::new(match name {
            "composite-near-shell" | "composite-near" => Pose::front(v(0.6, -1., 0.), 10.),
            "composite-inside-shell" | "composite-inside" => {
                Pose::looking_at(v(2.36, -3.29, 3.08), v(2.96, -1.32, 0.53))
            }
            "composite-section-mitral" => Pose::front(v(2.99, -1.47, 1.1), 5.85),
            "composite-section-tricuspid" => Pose::front(v(-1.39, -1.72, 1.1), 6.4),
            _ => Pose::front(v(0.6, 0., 0.), 25.),
        });
        self.sim.paused = true;
        self.sim.beat.phase = if name == "composite-systole" {
            0.5
        } else {
            0.15
        };
        self.presentation = true;
        self.references = false;
        self.cells = name == "composite-section-flow";
        self.labels = false;
    }

    pub fn inspect_joint(&mut self, name: &str) {
        let (center, distance) = match name {
            "shoulder-high" | "shoulder-low" | "shoulder-medium" => (v(-18.4, 7.35, 0.), 6.),
            "axillary" => (v(-23.55, -4., 0.), 8.),
            "elbow" => (v(-28.5, -21., 1.5), 7.),
            "thigh" => (v(-7.4, -49., 1.), 7.),
            "neck" => (v(-3.2, 23., 0.8), 8.),
            _ => unreachable!(),
        };
        self.camera = Camera::new(Pose::front(center, distance));
        self.presentation = true;
        self.references = false;
        self.cells = false;
        self.labels = false;
        self.realism = match name {
            "shoulder-low" => Realism::Low,
            "shoulder-medium" => Realism::Medium,
            _ => Realism::High,
        };
        self.sim.params.diameter = match name {
            "elbow" => 0.65,
            "thigh" => 1.45,
            _ => 1.,
        };
    }

    pub fn check_mobile(&self, idx: usize) {
        assert_eq!(self.mode, if idx < 2 { 0 } else { 2 });
        if idx == 1 {
            assert_eq!(self.camera.goal.distance, 29.);
        }
        assert_eq!(self.controls, idx >= 3);
        assert_eq!(self.settings, idx == 4);
    }
    pub fn check_mode(&self, idx: usize) {
        assert_eq!(self.settings, idx == 8);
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
