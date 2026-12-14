use super::*;
impl Atlas {
    pub(super) fn nav(&mut self, ui: &Ui, r: Rect) {
        let c = r.left_center();
        ui.painter().circle_filled(c + vec2(34., 0.), 18., ACTIVE);
        icon(ui, c + vec2(34., 0.), "pulse", TEAL);
        left(ui, c + vec2(63., -1.), "Pulse Atlas", 21., WHITE);
        let start = (r.width() * 0.27).min(r.width() - 724.).max(210.);
        let strip = box_at(r.min + vec2(start, 11.), 439., 44.);
        ui.painter().add(glass(strip));
        let mut x = start + 4.;
        for (i, name) in MODES.iter().enumerate() {
            let width = [121., 155., 155.][i];
            let rect = box_at(r.min + vec2(x, 15.), width, 36.);
            let response = hit(ui, rect, name);
            if response.clicked() {
                self.switch(i)
            }
            let is_current = self.mode == i;
            let transition =
                ui.ctx()
                    .animate_bool_with_time(response.id.with("mode"), is_current, 0.14);
            let fill = if response.hovered() {
                EDGE
            } else {
                Color32::TRANSPARENT
            };
            ui.painter()
                .rect_filled(rect, 9, fill.lerp_to_gamma(ACTIVE, transition));
            let col = if is_current {
                TEAL
            } else if response.hovered() {
                WHITE
            } else {
                SUB
            };
            let text = ui
                .painter()
                .layout_no_wrap(tr(name).into(), FontId::proportional(14.), col);
            let center = rect.center() - vec2(text.size().x / 2., 0.);
            icon(
                ui,
                center - vec2(6., 0.),
                ["body", "heart", "cells"][i],
                col,
            );
            ui.painter()
                .galley(center + vec2(13., -text.size().y / 2.), text, col);
            x += width;
        }
        let p = r.right_center() - vec2(215., 17.);
        let settings = box_at(p - vec2(42., 0.), 34., 34.);
        let button = hit(ui, settings, "settings").on_hover_text(tr("Settings"));
        tile(
            ui,
            settings,
            if self.settings {
                ACTIVE
            } else if button.hovered() {
                EDGE
            } else {
                TILE
            },
        );
        icon(ui, settings.center(), "sliders", WHITE);
        if button.clicked() {
            self.settings = !self.settings;
        }
        let pause = box_at(p, 109., 34.);
        let response = hit(ui, pause, "pause").on_hover_text(tr("Space"));
        tile(
            ui,
            pause,
            if response.hovered() {
                TEAL.lerp_to_gamma(WHITE, 0.25)
            } else {
                TEAL
            },
        );
        icon(
            ui,
            pause.left_center() + vec2(23., 0.),
            if self.sim.paused { "play" } else { "pause" },
            BG,
        );
        left(
            ui,
            pause.left_center() + vec2(41., 0.),
            if self.sim.paused {
                tr("Resume")
            } else {
                tr("Pause")
            },
            14.,
            BG,
        );
        if response.clicked() {
            self.sim.paused = !self.sim.paused
        }
        for (i, (name, tip)) in [
            ("reset", tr("Reset simulation")),
            ("full", tr("Presentation mode  ·  F")),
        ]
        .iter()
        .enumerate()
        {
            let rect = box_at(p + vec2(117. + i as f32 * 42., 0.), 34., 34.);
            let res = hit(ui, rect, name).on_hover_text(*tip);
            tile(ui, rect, if res.hovered() { EDGE } else { TILE });
            icon(ui, rect.center(), name, WHITE);
            if res.clicked() {
                if i == 0 {
                    self.reset_sim()
                } else {
                    self.presentation = true
                }
            }
        }
    }
    pub(super) fn sidebar(&mut self, ui: &mut Ui, width: f32) {
        let origin = ui.cursor().min;
        let w = width - 52.;
        // Reserve the background before laying out variable-height controls.
        let backdrop = ui.painter().add(Shape::Noop);
        ui.scope_builder(
            UiBuilder::new().max_rect(box_at(origin + vec2(22., 12.), w, 1.)),
            |ui| {
                let (r, _) = ui.allocate_exact_size(vec2(w, 34.), Sense::hover());
                icon(ui, r.left_center() + vec2(9., 0.), "sliders", TEAL);
                left(
                    ui,
                    r.left_center() + vec2(29., 0.),
                    tr("Simulation"),
                    18.,
                    WHITE,
                );
                if button(
                    ui,
                    box_at(r.right_top() - vec2(84., -3.), 84., 28.),
                    if self.extra {
                        tr("Less  −")
                    } else {
                        tr("More  +")
                    },
                    self.extra,
                ) {
                    self.extra = !self.extra
                }
                ui.add_space(5.);
                let p = &mut self.sim.params;
                slider(ui, tr("Heart rate"), &mut p.hr, [40., 180.], 1., tr("bpm"));
                slider(
                    ui,
                    tr("Stroke volume"),
                    &mut p.sv,
                    [35., 125.],
                    1.,
                    tr("mL"),
                );
                slider(
                    ui,
                    tr("Vessel diameter"),
                    &mut p.diameter,
                    [0.65, 1.45],
                    0.01,
                    "×",
                );
                slider(
                    ui,
                    tr("Simulation speed"),
                    &mut p.speed,
                    [0.1, 2.],
                    0.1,
                    "×",
                );
                if self.extra {
                    ui.label(RichText::new(tr("Linked controls")).color(SUB));
                    let mut output = p.output();
                    slider(
                        ui,
                        tr("Output via stroke volume"),
                        &mut output,
                        [p.hr * 0.035, p.hr * 0.125],
                        0.01,
                        tr("L/min"),
                    );
                    if output != p.output() {
                        p.sv = output * 1000. / p.hr
                    }
                    let mut vel = p.velocity();
                    let k = vel * p.diameter.powi(2);
                    slider(
                        ui,
                        tr("Velocity via diameter"),
                        &mut vel,
                        [k / 1.45_f32.powi(2), k / 0.65_f32.powi(2)],
                        0.1,
                        tr("cm/s"),
                    );
                    if vel != p.velocity() {
                        p.diameter = (k / vel).sqrt()
                    }
                    slider(
                        ui,
                        tr("Reference systolic"),
                        &mut p.systolic_ref,
                        [105., 170.],
                        1.,
                        tr("mmHg"),
                    );
                    slider(
                        ui,
                        tr("Reference diastolic"),
                        &mut p.diastolic_ref,
                        [60., 100.],
                        1.,
                        tr("mmHg"),
                    );
                    ui.label(
                        RichText::new(tr(
                            "Reference pressures apply at 72 bpm, 70 mL and 1× diameter.",
                        ))
                        .color(SUB)
                        .size(12.),
                    );
                }
                ui.add_space(3.);
                let (r, _) = ui.allocate_exact_size(vec2(w, 132.), Sense::hover());
                let (sys, dia) = p.pressure();
                for (i, (label, value, unit)) in [
                    (
                        tr("Cardiac output"),
                        number(format!("{:.2}", p.output())),
                        tr("L/min"),
                    ),
                    (
                        tr("Blood pressure"),
                        format!("{sys:.0}/{dia:.0}"),
                        tr("mmHg"),
                    ),
                    (
                        tr("Aortic velocity"),
                        number(format!("{:.1}", p.velocity())),
                        tr("cm/s"),
                    ),
                    (
                        tr("Cycle phase"),
                        format!("{:.0}", self.sim.beat.phase * 100.),
                        "%",
                    ),
                ]
                .iter()
                .enumerate()
                {
                    let card = box_at(
                        r.min + vec2((i % 2) as f32 * (w * 0.5 + 4.), (i / 2) as f32 * 70.),
                        w * 0.5 - 4.,
                        62.,
                    );
                    tile(ui, card, BG);
                    let caption = ui.painter().layout_no_wrap(
                        (*label).to_owned(),
                        FontId::proportional(11.5),
                        SUB,
                    );
                    let padding = ((card.width() - caption.size().x) * 0.5).clamp(4., 10.);
                    ui.painter()
                        .galley(card.min + vec2(padding, 8.), caption, SUB);
                    let text = ui.painter().text(
                        card.min + vec2(10., 40.),
                        Align2::LEFT_CENTER,
                        value,
                        FontId::proportional(if w < 275. { 14. } else { 18. }),
                        WHITE,
                    );
                    left(ui, text.right_center() + vec2(4., 2.), unit, 10., SUB);
                }
                let card_min = origin + vec2(6., 0.);
                let size = vec2(w + 32., r.bottom() - origin.y + 14.);
                ui.painter()
                    .set(backdrop, glass(Rect::from_min_size(card_min, size)));
                let details = ui.painter().add(Shape::Noop);
                let details_top = card_min + vec2(0., size.y + 10.);
                ui.add_space(30.);
                let (r, _) = ui.allocate_exact_size(vec2(w, 26.), Sense::hover());
                icon(ui, r.left_center() + vec2(9., 0.), "target", TEAL);
                left(
                    ui,
                    r.left_center() + vec2(29., 0.),
                    tr("Anatomy"),
                    18.,
                    WHITE,
                );
                let part = &self.anatomy.parts[self.selected];
                let mut selected = self.selected;
                ui.visuals_mut().widgets.inactive.weak_bg_fill = BG;
                ui.spacing_mut().interact_size.y = 34.;
                ComboBox::from_id_salt("structure")
                    .width(w)
                    .height(340.)
                    .selected_text(RichText::new(tr(&part.name)).size(16.).color(WHITE))
                    .show_ui(ui, |ui| {
                        let mut seen = std::collections::HashSet::new();
                        for (id, p) in self.anatomy.parts.iter().enumerate() {
                            if p.kind == Kind::Transit
                                || (self.mode == 2 && !p.vessel())
                                || !seen.insert(&p.name)
                            {
                                continue;
                            }
                            ui.selectable_value(&mut selected, id, tr(&p.name));
                        }
                    });
                ui.spacing_mut().interact_size.y = 24.;
                ui.add_space(1.);
                let color = if part.oxygen > 0.5 { RED } else { BLUE };
                let exchange = part.kind == Kind::Bed || part.kind == Kind::Lung;
                ui.label(
                    RichText::new(if exchange {
                        tr("Gas exchange")
                    } else if part.oxygen > 0.5 {
                        tr("Oxygen-rich")
                    } else {
                        tr("Oxygen-poor")
                    })
                    .color(if exchange { TEAL } else { color })
                    .size(13.),
                );
                ui.label(RichText::new(tr(part.info)).size(14.).color(SUB));
                ui.label(RichText::new(tr(part.direction)).size(13.5).color(WHITE));
                if part.vessel() {
                    ui.label(
                        RichText::new(format!(
                            "{}   {} {}",
                            tr("Illustrated diameter"),
                            number(format!("{:.2}", part.radius * 20. * p.diameter)),
                            tr("mm")
                        ))
                        .size(12.5)
                        .color(SUB),
                    );
                }
                ui.add_space(3.);
                let (r, _) = ui.allocate_exact_size(vec2(w, 32.), Sense::hover());
                let focus = button(ui, box_at(r.min, w * 0.43, 32.), tr("Focus"), false);
                let micro = part.vessel();
                if button(
                    ui,
                    box_at(r.min + vec2(w * 0.43 + 7., 0.), w * 0.57 - 7., 32.),
                    if self.mode == 2 {
                        tr("Locate vessel")
                    } else if micro {
                        tr("Microscopy")
                    } else if selected < 8 || part.kind == Kind::Transit {
                        tr("Heart section")
                    } else {
                        tr("Lung vessels")
                    },
                    true,
                ) {
                    if self.mode == 2 {
                        self.switch(0);
                        self.focus(selected)
                    } else if micro {
                        self.switch(2)
                    } else if selected < 8 || part.kind == Kind::Transit {
                        self.switch(1)
                    } else {
                        self.focus(selected);
                        self.circuit = 2
                    }
                }
                if selected != self.selected || focus {
                    self.focus(selected);
                    if self.mode == 2 {
                        self.camera.goal = Self::home(2)
                    }
                }
                ui.painter().set(
                    details,
                    glass(Rect::from_min_size(
                        details_top,
                        vec2(w + 32., r.bottom() - details_top.y + 14.),
                    )),
                );
                ui.add_space(18.);
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut self.cells, tr("Cells"));
                    ui.checkbox(&mut self.references, tr("Reference anatomy"));
                });
                if self.extra {
                    ui.label(
                        RichText::new(format!(
                            "{:?}  /  {}  ·  {}",
                            self.backend,
                            tr("tracers"),
                            tr(self.tracer_backend)
                        ))
                        .size(12.)
                        .color(SUB),
                    );
                }
                ui.add_space(16.);
            },
        );
    }
    pub(super) fn monitor(&mut self, ui: &Ui, r: Rect) {
        ui.painter().add(glass(r));
        let a = r.min + vec2(18., 20.);
        icon(ui, a + vec2(11., 0.), "pulse", TEAL);
        left(ui, a + vec2(33., 0.), tr("ECG"), 15., WHITE);
        let status = if self.sim.paused { SUB } else { TEAL };
        ui.painter().circle_filled(a + vec2(85., 0.), 3.5, status);
        left(
            ui,
            a + vec2(95., 0.),
            if self.sim.paused {
                tr("PAUSED")
            } else {
                tr("LIVE")
            },
            11.5,
            status,
        );
        let dial = pos2(a.x + 15., r.center().y);
        ui.painter().circle_stroke(dial, 14., (3., EDGE));
        let cycle = self.sim.beat.phase * std::f32::consts::TAU;
        let arc = (0..=48)
            .map(|k| {
                dial + Vec2::angled(cycle * k as f32 / 48. - std::f32::consts::FRAC_PI_2) * 14.
            })
            .collect();
        ui.painter().add(Shape::line(arc, (3., status)));
        icon(ui, dial, "heart", status);
        let rate = ui.painter().text(
            dial + vec2(26., -1.),
            Align2::LEFT_CENTER,
            format!("{:.0}", self.sim.params.hr),
            FontId::proportional(29.),
            WHITE,
        );
        left(ui, rate.right_center() + vec2(5., 4.), tr("bpm"), 13., SUB);
        left(
            ui,
            r.left_bottom() + vec2(18., -20.),
            tr(self.sim.beat.name()),
            13.,
            status,
        );
        let chart = Rect::from_min_max(r.min + vec2(198., 12.), r.max - vec2(16., 37.));
        tile(ui, chart, BG);
        let scale = self.history as f32;
        for i in 1..self.history * 10 {
            let x = chart.left() + chart.width() * i as f32 / (scale * 10.);
            line(
                ui,
                pos2(x, chart.top()),
                pos2(x, chart.bottom()),
                if i % 5 == 0 { EDGE } else { TILE },
            );
        }
        for i in 1..8 {
            let y = chart.top() + chart.height() * i as f32 / 8.;
            line(ui, pos2(chart.left(), y), pos2(chart.right(), y), TILE);
        }
        let n = self.history * simulation::HZ as usize;
        let hover = ui.interact(chart, ui.id().with("trace"), Sense::hover());
        hover.on_hover_text(tr("P   Atrial depolarization\nQRS   Ventricular depolarization\nT   Ventricular repolarization\nThe trace uses a normalized amplitude."));

        let points: Vec<_> = self
            .sim
            .history
            .samples
            .iter()
            .skip(simulation::HISTORY - n)
            .enumerate()
            .map(|(i, x)| {
                chart.min
                    + vec2(
                        chart.width() * i as f32 / n as f32,
                        chart.height() * (0.707 - x * 0.58),
                    )
            })
            .collect();
        // Locate peaks in the stored trace. Using today's HR to infer old
        // offsets would move the labels on historical beats after a rate edit.
        let mut peaks = points
            .windows(3)
            .filter(|w| w[1].y < w[0].y && w[1].y <= w[2].y)
            .map(|w| w[1])
            .rev();
        if let Some(t) = peaks.find(|p| {
            let y = (p.y - chart.top()) / chart.height();
            (0.50..0.58).contains(&y)
        }) && let (Some(qrs), Some(p)) = (peaks.next(), peaks.next())
            && qrs.x - p.x > 14.
            && t.x - qrs.x > 25.
        {
            txt(ui, p - vec2(0., 10.), Align2::CENTER_CENTER, "P", 10., SUB);
            txt(ui, qrs + vec2(6., 3.), Align2::LEFT_CENTER, "QRS", 10., SUB);
            txt(ui, t - vec2(0., 10.), Align2::CENTER_CENTER, "T", 10., SUB);
        }
        let tip = *points.last().unwrap();
        ui.painter()
            .circle_filled(tip, 7., TEAL.gamma_multiply(0.18));
        ui.painter().circle_filled(tip, 3., TEAL);
        ui.painter()
            .add(Shape::line(points, Stroke::new(1.7_f32, TEAL)));
        left(
            ui,
            chart.left_bottom() + vec2(0., 18.),
            tr("Educational ECG approximation  ·  Non-diagnostic"),
            12.,
            SUB,
        );
        for (i, n) in [3, 5, 8].into_iter().enumerate() {
            if button(
                ui,
                box_at(
                    chart.right_bottom() + vec2(-122. + 42. * i as f32, 6.),
                    38.,
                    23.,
                ),
                &format!("{n} {}", tr("s")),
                self.history == n,
            ) {
                self.history = n;
            }
        }
    }
}
