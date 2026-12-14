use super::*;
impl Atlas {
    fn visible(&self, p: &an::Part) -> bool {
        (!self.isolate || self.circuit == 0 || self.circuit == p.circuit)
            && (p.kind != Kind::Lung || (self.mode == 0 && self.references))
    }
    fn pick(&self, r: Rect, mouse: Pos2) -> Option<Id> {
        let pose = self.camera.now;
        let vp = pose.vp(r);
        let mut best = f32::MAX;
        let mut result = None;
        for (i, p) in self.anatomy.parts.iter().enumerate() {
            if !self.visible(p) || p.kind == Kind::Transit {
                continue;
            }
            let mut probe = |x: glam::Vec3, radius: f32| {
                let Some(center) = screen(vp, r, x) else {
                    return;
                };
                let d = pose.eye().distance(x);
                let px = radius * r.height() / (0.685 * d);
                let dist = mouse.distance(center);
                if dist > px + 5. {
                    return;
                }
                let valve_bias = if self.mode == 1 && matches!(p.kind, Kind::Inlet | Kind::Outlet) {
                    2.
                } else {
                    0.
                };
                let score = if p.kind == Kind::Lung {
                    5000. + dist
                } else {
                    (dist / (px + 5.)).powi(2) * 4. + d - radius - valve_bias
                };
                if score < best {
                    best = score;
                    result = Some(i)
                }
            };
            if self.imported_section() {
                if i < 8 {
                    probe(self.structure_center(i), crate::exterior::LANDMARKS[i][3]);
                }
            } else if p.vessel() {
                if self.mode == 1 && p.radius < 0.52 {
                    continue;
                }
                for pair in p.points.windows(2) {
                    let (Some(u), Some(w)) = (screen(vp, r, pair[0]), screen(vp, r, pair[1]))
                    else {
                        continue;
                    };
                    let segment = w - u;
                    let t =
                        ((mouse - u).dot(segment) / segment.length_sq().max(0.00001)).clamp(0., 1.);
                    let point = pair[0].lerp(pair[1], t);
                    if self.mode == 1 && point.y < 1.1 && point.x.abs() < 5.4 && point.z > 0. {
                        continue;
                    }
                    probe(point, p.radius * self.sim.params.diameter)
                }
            } else {
                probe(p.center, p.axes.x)
            }
        }
        result
    }
    pub(super) fn viewport(&mut self, ui: &mut Ui, r: Rect, dt: f32, flow: [f32; 4]) {
        let resp = ui.interact(r, ui.id().with("viewport"), Sense::click_and_drag());
        self.camera.update(&resp, dt);
        if resp.dragged() {
            self.following = false
        }
        if resp.clicked()
            && self.mode != 2
            && let Some(id) = resp.interact_pointer_pos().and_then(|p| self.pick(r, p))
        {
            self.selected = id;
            self.following = false;
            if resp.double_clicked() {
                self.focus(id)
            }
        }
        if self.following {
            let id = self.guide.data[2] as usize;
            self.selected = id;
            self.camera.goal.center = self.guide.center();
            self.camera.goal.distance = 27.;
        }
        let pose = self.camera.now;
        let part = &self.anatomy.parts[self.selected];
        let beat = self.sim.beat.motion(self.sim.params.sv);
        let frame = Frame {
            landmarks: crate::exterior::LANDMARKS,
            vp: pose.vp(r).to_cols_array_2d(),
            eye: pose.eye().extend(r.aspect_ratio()).to_array(),
            beat,
            view: [
                self.mode as f32,
                self.selected as f32,
                self.circuit as f32,
                self.isolate as u8 as f32,
            ],
            flow,
            options: [
                self.sim.params.diameter,
                self.imported_section() as u8 as f32,
                part.oxygen,
                part.oxygen_at(1.) - part.oxygen,
            ],
        };
        if (self.software && self.realism != Realism::High) || pose.distance > 120. {
            self.detail = false
        } else if pose.distance < 105. {
            self.detail = true
        }
        ui.painter().add(egui_wgpu::Callback::new_paint_callback(
            r,
            Draw {
                realism: self.realism,
                micro_distance: self.sim.microscopic_distance(part),
                frame,
                detail: self.detail,
                heart_detail: pose.eye().length() < 90.,
                reset: std::mem::take(&mut self.reset),
                references: self.references,
                show_cells: self.cells,
            },
        ));
        ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
            ui.set_clip_rect(r);
            if !self.presentation {
                viewport_glass(ui, r);
            }
            if self.mode != 2 && self.labels && !self.following {
                self.annotations(ui, r)
            }
            if self.presentation {
                if button(
                    ui,
                    box_at(r.right_top() + vec2(-115., 18.), 98., 30.),
                    tr("Exit   [F]"),
                    false,
                ) {
                    self.presentation = false
                }
                return;
            }
            if self.mode != 2 {
                let mut x = 16.;
                ui.painter().rect_filled(
                    box_at(r.min + vec2(12., 14.), 294., 40.),
                    12,
                    TILE.gamma_multiply(0.72),
                );
                for (i, (s, w)) in [
                    (tr("Combined"), 94.),
                    (tr("Systemic"), 86.),
                    (tr("Pulmonary"), 96.),
                ]
                .into_iter()
                .enumerate()
                {
                    if button(
                        ui,
                        box_at(r.min + vec2(x, 18.), w, 32.),
                        s,
                        self.circuit == i as u8,
                    ) {
                        self.circuit = i as u8;
                        self.following = false;
                        if i > 0 && self.anatomy.parts[self.selected].circuit != self.circuit {
                            self.selected = if i == 2 { an::RV } else { an::LV }
                        }
                        if i == 0 {
                            self.isolate = false
                        }
                    }
                    x += 5. + w;
                }
                if self.circuit != 0
                    && button(
                        ui,
                        box_at(r.min + vec2(x + 6., 18.), 82., 32.),
                        tr("Isolate"),
                        self.isolate,
                    )
                {
                    self.isolate = !self.isolate
                }
                if button(
                    ui,
                    box_at(r.right_top() + vec2(-145., 18.), 125., 32.),
                    if self.following {
                        tr("Stop following")
                    } else {
                        tr("Follow flow  →")
                    },
                    self.following,
                ) {
                    self.following = !self.following;
                    if self.following {
                        self.mode = 0;
                        self.circuit = 0;
                        self.isolate = false;
                        self.cells = true;
                    }
                }
            } else {
                left(
                    ui,
                    r.min + vec2(23., 30.),
                    tr(&self.anatomy.parts[self.selected].name),
                    19.,
                    WHITE,
                );
                left(
                    ui,
                    r.min + vec2(23., 55.),
                    tr("Longitudinal cutaway   /   Relative cell scale"),
                    13.,
                    SUB,
                );
                right(
                    ui,
                    r.right_top() + vec2(-25., 31.),
                    format!(
                        "{}   {}× {}",
                        tr("Flow"),
                        number(format!(
                            "{:.2}",
                            simulation::blood::profile(&self.anatomy.parts[self.selected]).0 / 29.
                                * self.sim.params.velocity()
                                / simulation::Params::default().velocity()
                        )),
                        tr("aortic reference")
                    ),
                    15.,
                    TEAL,
                );
            }
            if self.following
                && let Some(pt) = screen(pose.vp(r), r, self.guide.center())
            {
                ui.painter().circle_stroke(pt, 10., (1.6, TEAL));
                left(
                    ui,
                    pt + vec2(17., 0.),
                    tr(&self.anatomy.parts[self.selected].name),
                    14.,
                    WHITE,
                );
            }
            let dock = r.right_bottom() + vec2(-55., -218.);
            ui.painter().rect_filled(
                box_at(
                    dock - vec2(4., 4.),
                    43.,
                    if self.mode == 2 { 125. } else { 166. },
                ),
                12,
                TILE.gamma_multiply(0.8),
            );
            for (i, (name, tip)) in [
                ("plus", tr("Zoom in")),
                ("minus", tr("Zoom out")),
                ("target", tr("Recenter")),
                ("labels", tr("Toggle labels")),
            ]
            .into_iter()
            .enumerate()
            {
                if self.mode == 2 && i == 3 {
                    break;
                }
                let rect = box_at(
                    r.right_bottom() + vec2(-55., -218. + i as f32 * 41.),
                    35.,
                    35.,
                );
                let res = hit(ui, rect, name).on_hover_text(tip);
                if res.hovered() || (i == 3 && self.labels) {
                    tile(ui, rect, if res.hovered() { EDGE } else { ACTIVE });
                }
                icon(
                    ui,
                    rect.center(),
                    name,
                    if i == 3 && self.labels { TEAL } else { WHITE },
                );
                if res.clicked() {
                    match i {
                        0 => {
                            self.camera.goal.distance = (self.camera.goal.distance / 1.35).max(0.4)
                        }
                        1 => {
                            self.camera.goal.distance = (self.camera.goal.distance * 1.35).min(650.)
                        }
                        2 => {
                            self.following = false;
                            self.camera.goal = Self::home(self.mode)
                        }
                        _ => self.labels = !self.labels,
                    }
                }
            }
            let mut x = 23.;
            if self.mode == 0 {
                for (s, w, d) in [
                    (tr("Full body"), 80., 310.),
                    (tr("Thorax"), 72., 62.),
                    (tr("Heart"), 66., 29.),
                ] {
                    if button(
                        ui,
                        box_at(r.left_bottom() + vec2(x, -50.), w, 30.),
                        s,
                        (self.camera.goal.distance - d).abs() < 0.1,
                    ) {
                        self.following = false;
                        self.camera.goal =
                            Pose::front(v(0., if d > 200. { -40. } else { 0.8 }, 0.), d);
                    }
                    x += w + 5.;
                }
            }
            if self.mode == 2 {
                left(
                    ui,
                    r.left_bottom() + vec2(x, -34.),
                    tr("Red blood cells    /    Vessel wall"),
                    14.,
                    SUB,
                );
                if let (Some(a), Some(b)) = (
                    screen(pose.vp(r), r, v(-2., 0., 0.)),
                    screen(pose.vp(r), r, v(2., 0., 0.)),
                ) {
                    let dir = (b - a).normalized();
                    if (b - a).length() > 1. {
                        let c = r.center_top() + vec2(0., if r.width() < 830. { 78. } else { 54. });
                        ui.painter().arrow(c - dir * 38., dir * 76., (1.7, TEAL));
                    }
                }
            }
            let mut edge = r.right_bottom() - vec2(16., 34.);
            for (s, c) in [(tr("Oxygen-poor"), BLUE), (tr("Oxygen-rich"), RED)] {
                let label =
                    ui.painter()
                        .layout_no_wrap(s.to_owned(), FontId::proportional(12.5), WHITE);
                let size = label.size();
                // Keep the apex clear when the section fills a narrow viewport.
                if self.mode == 1 && c == RED && r.width() < 850. {
                    edge.x = r.left() + 16. + size.x + 34.;
                }
                let rect = Rect::from_center_size(
                    edge - vec2((size.x + 34.) / 2., 0.),
                    vec2(size.x + 34., 28.),
                );
                tile(ui, rect, BG);
                ui.painter()
                    .circle_filled(rect.left_center() + vec2(12., 0.), 4., c);
                ui.painter()
                    .galley(rect.left_center() + vec2(23., -size.y / 2.), label, WHITE);
                edge = rect.left_center() - vec2(4., 0.);
            }
            if r.width() > 940. && self.mode == 0 {
                tile(
                    ui,
                    Rect::from_center_size(r.center_bottom() - vec2(0., 34.), vec2(322., 28.)),
                    BG.gamma_multiply(0.88),
                );
                txt(
                    ui,
                    r.center_bottom() - vec2(0., 34.),
                    Align2::CENTER_CENTER,
                    tr("Drag to orbit   ·   Right-drag to pan   ·   Scroll to zoom"),
                    12.,
                    SUB,
                );
            }
        });
    }
    fn annotations(&mut self, ui: &Ui, r: Rect) {
        let pose = self.camera.now;
        let vp = pose.vp(r);
        let full = pose.distance > 155.;
        let cut = self.mode == 1;
        let list = if cut {
            vec![
                (Some(an::RA), -1., 0.33),
                (Some(an::TRICUSPID), -1., 0.48),
                (Some(an::RV), -1., 0.69),
                (
                    Some(an::PULMONIC),
                    if self.imported_section() { 1. } else { -1. },
                    0.19,
                ),
                (Some(an::LA), 1., 0.33),
                (Some(an::MITRAL), 1., 0.48),
                (Some(an::LV), 1., 0.69),
                (
                    Some(an::AORTIC),
                    if self.imported_section() { -1. } else { 1. },
                    0.19,
                ),
            ]
        } else if full {
            vec![
                (
                    self.anatomy
                        .ipsilateral("Common carotid artery", an::RIGHT_LUNG),
                    -1.,
                    0.2,
                ),
                (Some(an::RIGHT_LUNG), -1., 0.33),
                (
                    self.anatomy.ipsilateral("Femoral artery", an::RIGHT_LUNG),
                    -1.,
                    0.65,
                ),
                (Some(an::LV), 1., 0.34),
                (self.anatomy.unique("Abdominal aorta"), 1., 0.48),
            ]
        } else {
            vec![
                (self.anatomy.unique("Superior vena cava"), -1., 0.23),
                (Some(an::RIGHT_LUNG), -1., 0.42),
                (Some(an::RV), -1., 0.66),
                (Some(an::AORTA), 1., 0.21),
                (self.anatomy.unique("Left pulmonary artery"), 1., 0.4),
                (Some(an::LV), 1., 0.62),
            ]
        };
        for (id, s, h) in list {
            let Some(id) = id else { continue };
            let part = &self.anatomy.parts[id];
            if !self.visible(part) {
                continue;
            }
            let Some(point) = screen(vp, r, self.structure_center(id)) else {
                continue;
            };
            if !r.shrink(54.).contains(point) {
                continue;
            }
            let y = r.top() + h * r.height();
            let x = if s < 0. {
                r.left() + 25.
            } else {
                r.right() - if h > 0.58 { 65. } else { 25. }
            };
            let layout = ui.painter().layout_no_wrap(
                tr(&part.name).to_owned(),
                FontId::proportional(if r.width() < 830. { 12.5 } else { 14. }),
                WHITE,
            );
            let rect = Rect::from_center_size(
                pos2(x - s * (layout.size().x * 0.5 + 11.), y),
                layout.size() + vec2(22., 13.),
            );
            let start = if s < 0. {
                rect.right_center()
            } else {
                rect.left_center()
            };
            if (start.x - point.x) * s < 12. {
                continue;
            }
            let elbow = pos2(point.x + (start.x - point.x) * 0.43, y);
            let res = hit(ui, rect, id);
            let active = id == self.selected || res.hovered();
            let c = if active { TEAL } else { SUB };
            ui.painter()
                .add(Shape::line(vec![start, elbow, point], (1., c)));
            ui.painter().circle_filled(point, 3., c);
            ui.painter()
                .circle_stroke(point, 6., (1., c.gamma_multiply(0.7)));
            tile(
                ui,
                rect,
                if active {
                    ACTIVE
                } else {
                    TILE.gamma_multiply(0.82)
                },
            );
            ui.painter().rect_stroke(
                rect,
                7,
                (
                    1.,
                    if active {
                        TEAL
                    } else {
                        WHITE.gamma_multiply(0.14)
                    },
                ),
                StrokeKind::Inside,
            );
            ui.painter().galley(rect.min + vec2(11., 6.), layout, WHITE);
            if res.clicked() {
                self.selected = id
            }
            if res.double_clicked() {
                self.focus(id)
            }
        }
    }
}
