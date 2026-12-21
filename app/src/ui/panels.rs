use super::*;
impl Atlas {
    pub(super) fn nav(&mut self, ui: &Ui, r: Rect) {
        let p = palette();
        // Brand mark: quiet glyph and wordmark, no resting tile.
        let c = r.left_center() + vec2(16., 0.);
        icon(ui, c + vec2(11., 0.), "pulse", p.accent_text);
        left(ui, c + vec2(41., -1.), "Pulse Atlas", TITLE, p.text);
        // iOS-style segmented control: recessed track, selected segment is the
        // active surface with accent text; hover only lifts text weight.
        let widths = [125., 155.];
        let seg_h = 32.;
        let track = box_at(
            r.min + vec2(210., (r.height() - seg_h - 6.) * 0.5),
            widths.iter().sum::<f32>() + 8.,
            seg_h + 6.,
        );
        seg_track(ui, track);
        let mut x = 4.;
        for (i, name) in MODES.iter().enumerate() {
            let rect = box_at(track.min + vec2(x, 3.), widths[i], seg_h);
            let response = hit(ui, rect, name);
            let mode = if i == 0 { 0 } else { 2 };
            if self.mode == mode {
                ui.painter()
                    .rect_filled(rect, 9., p.accent.gamma_multiply(0.2));
            }
            let col = if self.mode == mode {
                p.accent_text
            } else if response.hovered() {
                p.text
            } else {
                p.muted
            };
            icon(
                ui,
                rect.left_center() + vec2(21., 0.),
                ["body", "cells"][i],
                col,
            );
            left(ui, rect.left_center() + vec2(39., 0.), tr(name), BODY, col);
            if response.clicked() {
                self.switch(mode)
            }
            x += widths[i];
        }
        let q = r.right_center() - vec2(215., 17.);
        let settings = box_at(q - vec2(42., 0.), 34., 34.);
        let button = hit(ui, settings, "settings").on_hover_text(tr("Settings"));
        // Borderless chrome: controls are quiet glyphs at rest and only
        // lift on hover or when live — no resting fills competing with data.
        if button.hovered() {
            ui.painter().rect_filled(settings, 10., p.edge);
        }
        icon(
            ui,
            settings.center(),
            "sliders",
            if self.settings { p.accent } else { p.text },
        );
        if button.clicked() {
            self.settings = !self.settings;
        }
        let pause = box_at(q, 109., 34.);
        let response = hit(ui, pause, "pause").on_hover_text(tr("Space"));
        if response.hovered() && !self.sim.paused {
            ui.painter()
                .rect_filled(pause, pause.height() * 0.5, p.edge);
        }
        // Pause state stays visible: accent only while the simulation is held.
        let tone = if self.sim.paused {
            p.accent_text
        } else if response.hovered() {
            p.text
        } else {
            p.muted
        };
        icon(
            ui,
            pause.left_center() + vec2(23., 0.),
            if self.sim.paused { "play" } else { "pause" },
            tone,
        );
        left(
            ui,
            pause.left_center() + vec2(41., 0.),
            if self.sim.paused {
                tr("Resume")
            } else {
                tr("Pause")
            },
            BODY,
            tone,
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
            let rect = box_at(q + vec2(117. + i as f32 * 42., 0.), 34., 34.);
            let res = hit(ui, rect, name).on_hover_text(*tip);
            if res.hovered() {
                ui.painter().rect_filled(rect, 10., p.edge);
            }
            icon(
                ui,
                rect.center(),
                name,
                if res.hovered() { p.text } else { p.muted },
            );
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
        let p = palette();
        let origin = ui.cursor().min;
        let w = width;
        ui.scope_builder(UiBuilder::new().max_rect(box_at(origin, w, 1.)), |ui| {
            let (r, _) = ui.allocate_exact_size(vec2(w, 34.), Sense::hover());
            icon(ui, r.left_center() + vec2(9., 0.), "sliders", p.muted);
            left(
                ui,
                r.left_center() + vec2(29., 0.),
                tr("Simulation"),
                SECTION,
                p.text,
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
            let s = &mut self.sim.params;
            slider(ui, tr("Heart rate"), &mut s.hr, [40., 180.], 1., tr("bpm"));
            slider(
                ui,
                tr("Stroke volume"),
                &mut s.sv,
                [35., 125.],
                1.,
                tr("mL"),
            );
            slider(
                ui,
                tr("Vessel diameter"),
                &mut s.diameter,
                [0.65, 1.45],
                0.01,
                "×",
            );
            slider(
                ui,
                tr("Simulation speed"),
                &mut s.speed,
                [0.1, 2.],
                0.1,
                "×",
            );
            if self.extra {
                ui.label(RichText::new(tr("Linked controls")).color(p.muted));
                let mut output = s.output();
                slider(
                    ui,
                    tr("Output via stroke volume"),
                    &mut output,
                    [s.hr * 0.035, s.hr * 0.125],
                    0.01,
                    tr("L/min"),
                );
                if output != s.output() {
                    s.sv = output * 1000. / s.hr
                }
                let mut vel = s.velocity();
                let k = vel * s.diameter.powi(2);
                slider(
                    ui,
                    tr("Velocity via diameter"),
                    &mut vel,
                    [k / 1.45_f32.powi(2), k / 0.65_f32.powi(2)],
                    0.1,
                    tr("cm/s"),
                );
                if vel != s.velocity() {
                    s.diameter = (k / vel).sqrt()
                }
                slider(
                    ui,
                    tr("Reference systolic"),
                    &mut s.systolic_ref,
                    [105., 170.],
                    1.,
                    tr("mmHg"),
                );
                slider(
                    ui,
                    tr("Reference diastolic"),
                    &mut s.diastolic_ref,
                    [60., 100.],
                    1.,
                    tr("mmHg"),
                );
                ui.label(
                    RichText::new(tr(
                        "Reference pressures apply at 72 bpm, 70 mL and 1× diameter.",
                    ))
                    .color(p.muted)
                    .size(CAPTION),
                );
            }
            ui.add_space(2.);
            let (r, _) = ui.allocate_exact_size(vec2(w, 208.), Sense::hover());
            let (sys, dia) = s.pressure();
            for (i, (label, value, unit)) in [
                (
                    tr("Cardiac output"),
                    number(format!("{:.2}", s.output())),
                    tr("L/min"),
                ),
                (
                    tr("Blood pressure"),
                    format!("{sys:.0}/{dia:.0}"),
                    tr("mmHg"),
                ),
                (
                    tr("Aortic velocity"),
                    number(format!("{:.1}", s.velocity())),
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
                // Grouped iOS-style list: hairline rows instead of boxed
                // cards, so live values read as one calm instrument column.
                let row = box_at(r.min + vec2(0., i as f32 * 52.), w, 52.);
                if i > 0 {
                    line(ui, row.left_top(), row.right_top(), p.edge);
                }
                left(ui, row.min + vec2(2., 16.), label, CAPTION, p.muted);
                let text = mono(
                    ui,
                    row.min + vec2(2., 38.),
                    Align2::LEFT_CENTER,
                    value,
                    if w < 272. { BODY } else { SECTION },
                    p.text,
                );
                left(
                    ui,
                    text.right_center() + vec2(5., 2.),
                    unit,
                    CAPTION,
                    p.muted,
                );
            }
            ui.add_space(8.);
            ui.separator();
            ui.add_space(4.);
            let (r, _) = ui.allocate_exact_size(vec2(w, 24.), Sense::hover());
            icon(ui, r.left_center() + vec2(9., 0.), "target", p.muted);
            left(
                ui,
                r.left_center() + vec2(29., 0.),
                tr("Anatomy"),
                SECTION,
                p.text,
            );
            let part = &self.anatomy.parts[self.selected];
            let mut selected = self.selected;
            self.directory
                .show(ui, &self.anatomy, &mut selected, w, self.mode == 2);
            ui.add_space(1.);
            let color = if part.oxygen > 0.5 { p.coral } else { p.blue };
            let exchange = part.oxygen_at(1.) != part.oxygen || part.kind == Kind::Lung;
            ui.label(
                RichText::new(if exchange {
                    tr("Gas exchange")
                } else if part.oxygen > 0.5 {
                    tr("Oxygen-rich")
                } else {
                    tr("Oxygen-poor")
                })
                .color(if exchange { p.accent_text } else { color })
                .size(BODY),
            );
            ui.label(RichText::new(tr(part.info)).size(BODY).color(p.muted));
            ui.label(RichText::new(tr(part.direction)).size(BODY).color(p.text));
            if part.vessel() {
                ui.label(
                    RichText::new(format!(
                        "{}   {} {}",
                        tr("Illustrated diameter"),
                        number(format!("{:.2}", part.radius * 20. * s.diameter)),
                        tr("mm")
                    ))
                    .size(CAPTION)
                    .color(p.muted),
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
                } else if selected < 8 {
                    if self.mode == 1 {
                        tr("Anatomy")
                    } else {
                        tr("Heart section")
                    }
                } else if part.kind == Kind::Transit {
                    tr("Focus")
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
                } else if selected < 8 {
                    if self.mode == 1 {
                        self.section_action(0);
                    } else {
                        self.switch(1);
                    }
                } else if part.kind == Kind::Transit {
                    self.focus(selected)
                } else {
                    self.focus(selected);
                    self.circuit = 2
                }
            }
            if selected == self.selected {
                directory::connections(ui, &self.anatomy, &mut selected);
            }
            if selected != self.selected || focus {
                if self.mode == 2 && !self.anatomy.parts[selected].vessel() {
                    self.switch(0);
                }

                self.focus(selected);
                if self.mode == 2 {
                    self.camera.goal = Self::home(2)
                }
            }
            ui.add_space(8.);
            ui.separator();
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.cells, tr("Cells"));
                ui.checkbox(&mut self.references, tr("Reference anatomy"));
            });
            ui.label(
                RichText::new(format!(
                    "{:?}  /  {}  ·  {}",
                    self.backend,
                    tr("tracers"),
                    tr(self.tracer_backend)
                ))
                .size(CAPTION)
                .color(p.muted),
            );
            ui.add_space(16.);
        });
    }
    pub(super) fn monitor(&mut self, ui: &Ui, r: Rect) {
        let pal = palette();
        let a = r.min + vec2(24., 22.);
        icon(ui, a + vec2(11., 0.), "pulse", pal.accent);
        left(ui, a + vec2(33., 0.), tr("ECG"), SECTION, pal.text);
        // Live state is the only accent here; pause reads as a quiet notice.
        left(
            ui,
            a + vec2(83., 1.),
            if self.sim.paused {
                tr("PAUSED")
            } else {
                tr("LIVE")
            },
            CAPTION,
            if self.sim.paused {
                pal.muted
            } else {
                pal.accent_text
            },
        );
        let rate = mono(
            ui,
            a + vec2(0., 38.),
            Align2::LEFT_CENTER,
            format!("{:.0}", self.sim.params.hr),
            DISPLAY,
            pal.text,
        );
        left(
            ui,
            rate.right_center() + vec2(7., 5.),
            tr("bpm"),
            BODY,
            pal.muted,
        );
        left(
            ui,
            r.left_bottom() + vec2(24., -24.),
            tr(self.sim.beat.name()),
            BODY,
            pal.accent_text,
        );
        let chart = Rect::from_min_max(r.min + vec2(200., 17.), r.max - vec2(24., 37.));
        self.waveform(ui, chart);
        // Anchor both sets of controls on the right so translation length
        // and browser window width cannot push the disclaimer under a button.
        let disclaimer = tr("Educational ECG approximation  ·  Non-diagnostic");
        let text_width = ui
            .painter()
            .layout_no_wrap(
                disclaimer.to_owned(),
                FontId::proportional(CAPTION),
                pal.muted,
            )
            .size()
            .x;
        left(
            ui,
            chart.left_bottom() + vec2(0., 18.),
            if chart.width() >= text_width + 280. {
                disclaimer
            } else {
                tr("Non-diagnostic")
            },
            CAPTION,
            pal.muted,
        );
        // EXPERIMENT E-04: lead selector row (I / II / III / V1) - educational,
        // non-diagnostic. Switching the lead regenerates the stored trace.
        for (i, lead) in simulation::Lead::ALL.into_iter().enumerate() {
            if button(
                ui,
                box_at(
                    chart.right_bottom() + vec2(-270. + 34. * i as f32, 6.),
                    30.,
                    23.,
                ),
                lead.name(),
                self.sim.ecg_lead == lead,
            ) {
                self.sim.ecg_lead = lead;
                self.sim.history = simulation::History::new_with(lead, self.sim.params.hr);
            }
        }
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

    pub(super) fn waveform(&self, ui: &Ui, chart: Rect) {
        let pal = palette();
        tile(ui, chart, pal.chart);
        let scale = self.history as f32;
        for i in 1..self.history * 10 {
            let x = chart.left() + chart.width() * i as f32 / (scale * 10.);
            line(
                ui,
                pos2(x, chart.top()),
                pos2(x, chart.bottom()),
                if i % 5 == 0 {
                    pal.grid_major
                } else {
                    pal.grid_minor
                },
            );
        }
        for i in 1..8 {
            let y = chart.top() + chart.height() * i as f32 / 8.;
            line(
                ui,
                pos2(chart.left(), y),
                pos2(chart.right(), y),
                pal.grid_row,
            );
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
        if let Some(top) = peaks.find(|w| {
            let y = (w.y - chart.top()) / chart.height();
            (0.50..0.58).contains(&y)
        }) && let (Some(qrs), Some(p_wave)) = (peaks.next(), peaks.next())
            && qrs.x - p_wave.x > 14.
            && top.x - qrs.x > 25.
        {
            txt(
                ui,
                p_wave - vec2(0., 10.),
                Align2::CENTER_CENTER,
                "P",
                CAPTION,
                pal.muted,
            );
            txt(
                ui,
                qrs + vec2(6., 3.),
                Align2::LEFT_CENTER,
                "QRS",
                CAPTION,
                pal.muted,
            );
            txt(
                ui,
                top - vec2(0., 10.),
                Align2::CENTER_CENTER,
                "T",
                CAPTION,
                pal.muted,
            );
        }
        ui.painter()
            .circle_filled(*points.last().unwrap(), 3., pal.accent);
        ui.painter()
            .add(Shape::line(points, Stroke::new(1.7_f32, pal.accent)));
    }
}
