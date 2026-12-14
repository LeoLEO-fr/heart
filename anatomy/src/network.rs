use super::*;
use std::f32::consts::TAU;

// A branch carries both the outward chain and its return, in root-to-tip order.
#[derive(Clone, Default)]
struct Branch {
    out: Vec<Id>,
    back: Vec<Id>,
    lung: bool,
}
impl Atlas {
    fn path(&mut self, name: &str, k: Kind, lung: bool, r: f32, nodes: &[Vec3]) -> Id {
        assert!(nodes.len() >= 2, "Vessel {name} needs at least two nodes");
        let points = smooth(nodes);
        let length = points.windows(2).map(|p| p[0].distance(p[1])).sum();
        let oxygen = if (k == Vein) == lung { 1. } else { 0. };
        let (info, direction) = match (k, lung) {
            (Artery, true) => (
                "Carries oxygen-poor blood from the right heart into progressively smaller branches around the alveoli.",
                "Right ventricle → lung capillaries",
            ),
            (Vein, true) => (
                "Returns oxygenated blood from the gas exchange surface to the left side of the heart.",
                "Lung capillaries → left atrium",
            ),
            (Bed, true) => (
                "Oxygen diffuses into red cells across the thin alveolar barrier. The gradient here represents net uptake.",
                "Pulmonary arteriole → venule",
            ),
            (Bed, false) => (
                "Small, thin-walled vessels allow oxygen delivery to tissue. The colour gradient represents net extraction.",
                "Systemic arteriole → venule",
            ),
            (Artery, false) => (
                "Branches from the high-pressure systemic tree. Pulsatile flow delivers oxygen to downstream tissues.",
                "Left ventricle → tissue capillaries",
            ),
            _ => (
                "Low-pressure return pathway. Tributaries converge to bring oxygen-poor blood back to the right heart.",
                "Tissue capillaries → right atrium",
            ),
        };
        let (info, direction) = match name {
            "Aorta" => (
                "The largest artery receives the left ventricle’s stroke volume. Its elastic wall stretches during ejection and recoils during relaxation.",
                "Aortic valve → aortic arch",
            ),
            "Aortic arch" => (
                "The arch curves over the left main bronchus. Its branches supply the head, neck and arms.",
                "Ascending → descending aorta",
            ),
            "Superior vena cava" => (
                "This wide vein drains the upper body, including the head and arms. It enters the right atrium from above.",
                "Brachiocephalic veins → right atrium",
            ),
            "Inferior vena cava" => (
                "The main return vessel below the diaphragm collects blood from the abdomen, pelvis and legs.",
                "Iliac veins → right atrium",
            ),
            "Pulmonary trunk" => (
                "This short vessel leaves the right ventricle and divides into the two pulmonary arteries. It carries oxygen-poor blood.",
                "Pulmonary valve → lung arteries",
            ),
            "Common carotid artery" => (
                "A paired artery in the neck. Its internal and external branches supply the brain and the face.",
                "Aortic branches → head and neck",
            ),
            "Left coronary artery" | "Right coronary artery" => (
                "Arises near the aortic root and feeds the heart muscle itself. These branches lie along the outer surface.",
                "Aortic root → myocardium",
            ),
            "Coronary sinus" => (
                "Collects blood from the heart muscle into a common venous channel on the posterior heart.",
                "Cardiac veins → right atrium",
            ),
            "Renal artery" => (
                "A paired branch of the abdominal aorta that supplies a kidney for oxygen delivery and filtration.",
                "Abdominal aorta → kidney",
            ),
            "Femoral artery" => (
                "A major continuation of the external iliac artery into the thigh. Its branches supply muscles of the lower limb.",
                "Iliac artery → lower limb",
            ),
            _ => (info, direction),
        };
        let id = self.parts.len();
        self.parts.push(Part {
            name: name.into(),
            kind: k,
            circuit: if lung { 2 } else { 1 },
            oxygen,
            center: points[points.len() / 2],
            axes: Vec3::splat(r),
            info,
            direction,
            points,
            radius: r,
            length,
        });
        id
    }
    fn pair(
        &mut self,
        b: &Branch,
        names: (&str, &str),
        r: f32,
        pts: &[Vec3],
        offset: Vec3,
    ) -> Branch {
        let mut next = b.clone();
        let mut out = vec![*self.parts[*b.out.last().unwrap()].points.last().unwrap()];
        out.extend(pts);
        let mut back = vec![self.parts[*b.back.last().unwrap()].points[0]];
        for (i, p) in pts.iter().enumerate() {
            back.push(*p + offset + Vec3::Z * r * 0.52 * (i as f32 * 2.).sin());
        }
        back.reverse();
        next.out.push(self.path(names.0, Artery, b.lung, r, &out));
        next.back
            .push(self.path(names.1, Vein, b.lung, r * 1.16, &back));
        next
    }
    fn bed(&mut self, b: &Branch, dir: Vec3, name: &str) {
        let start = *self.parts[*b.out.last().unwrap()].points.last().unwrap();
        let end = self.parts[*b.back.last().unwrap()].points[0];
        let u = dir.normalize().any_orthonormal_vector();
        for j in -1..=1 {
            let shift = u * (j as f32) * dir.length() * 0.32;
            let cap = self.path(
                name,
                Bed,
                b.lung,
                0.038,
                &[
                    start,
                    start + dir * 0.42 + shift,
                    start.lerp(end, 0.45) + dir + shift * 1.3,
                    end + dir * 0.55 + shift,
                    end,
                ],
            );
            let mut ids = b.out.clone();
            ids.push(cap);
            ids.extend(b.back.iter().rev());
            if b.lung {
                self.pulmonary.push(ids)
            } else {
                self.systemic.push(ids)
            }
        }
    }
    fn fan(&mut self, b: &Branch, d: Vec3, r: f32, depth: u32, seed: f32) {
        let start = *self.parts[*b.out.last().unwrap()].points.last().unwrap();
        let (u, w) = d.normalize().any_orthonormal_pair();
        let lateral = u * seed.cos() + w * seed.sin();
        for side in [-1., 1.] {
            let arm = d + lateral * side * d.length() * 0.67;
            let names = if b.lung {
                ("Pulmonary arteriole", "Pulmonary venule")
            } else {
                ("Arteriole", "Venule")
            };
            let twig = self.pair(
                b,
                names,
                r,
                &[start + arm * 0.48 + d * 0.14, start + arm],
                (w + u) * r * 1.8,
            );
            if depth == 0 {
                self.bed(
                    &twig,
                    arm * 0.65,
                    if b.lung {
                        "Alveolar capillaries"
                    } else {
                        "Tissue capillaries"
                    },
                )
            } else {
                self.fan(&twig, arm * 0.52, r * 0.68, depth - 1, seed + side * 1.35)
            }
        }
    }
    pub(super) fn network(&mut self) {
        let [ra, rv, la, lv, t, m, p, a] = std::array::from_fn(|i| self.parts[i].center);
        let arch = v(0., 7.7, 0.);
        let root = self.path(
            "Aorta",
            Artery,
            false,
            1.18,
            &[a, v(1., 3., 1.55), v(-0.45, 5.75, 1.), arch],
        );
        let svc = self.path(
            "Superior vena cava",
            Vein,
            false,
            1.04,
            &[v(-3.55, 7.1, -0.6), v(-3.65, 4.6, 0.2), ra],
        );
        let ivc = self.path(
            "Inferior vena cava",
            Vein,
            false,
            1.06,
            &[
                v(-1.5, -18., -3.8),
                v(-1.9, -9., -3.4),
                v(-2.95, -3., -1.6),
                ra,
            ],
        );
        let arch_left = v(1.6, 8.35, -1.7);
        let turn = self.path(
            "Aortic arch",
            Artery,
            false,
            1.07,
            &[arch, v(0.8, 8.22, -0.8), arch_left],
        );
        let distal = self.path(
            "Distal aortic arch",
            Artery,
            false,
            1.02,
            &[arch_left, v(3., 7.2, -4.), v(2.6, 4.5, -5.)],
        );
        let desc = self.path(
            "Descending aorta",
            Artery,
            false,
            0.86,
            &[v(2.6, 4.5, -5.), v(2., -3., -5.)],
        );
        let upper = Branch {
            out: vec![root],
            back: vec![svc],
            lung: false,
        };
        let azygos = self.path(
            "Azygos vein",
            Vein,
            false,
            0.4,
            &[v(-1.75, -3., -5.8), v(-1.8, 4., -5.), v(-3.55, 7.1, -0.6)],
        );
        let mut ribs = Branch {
            out: vec![root, turn, distal, desc],
            back: vec![svc, azygos],
            lung: false,
        };
        for k in 0..4 {
            let y = -3. - k as f32 * 2.7;
            for s in [-1., 1.] {
                let chest = self.pair(
                    &ribs,
                    ("Intercostal artery", "Intercostal vein"),
                    0.13,
                    &[
                        v(s * 6., y + 0.48, -6.8),
                        v(s * 12., y, -4.2),
                        v(s * 13.8, y - 1.6, 0.),
                        v(s * 12., y - 2.2, 4.8),
                    ],
                    v(0., -0.44, 0.),
                );
                self.fan(&chest, v(-s * 1.6, -0.2, 0.8), 0.073, 1, k as f32);
            }
            if k != 3 {
                ribs = self.pair(
                    &ribs,
                    ("Thoracic aorta", "Azygos vein"),
                    0.73,
                    &[v(1.85, y - 2.7, -5.)],
                    v(-3.6, 0., -0.8),
                );
            }
        }
        let mut lower = ribs;
        lower.back = vec![ivc];
        lower.out.push(self.path(
            "Descending aorta",
            Artery,
            false,
            0.77,
            &[v(1.85, -11.1, -5.), v(1., -18., -4.8)],
        ));
        let pelvis = self.pair(
            &lower,
            ("Abdominal aorta", "Inferior vena cava"),
            0.74,
            &[v(1., -25., -4.), v(0.65, -34., -3.)],
            v(-1.85, 0., 0.35),
        );
        for s in [-1., 1.] {
            for k in 0..3 {
                let y = -21. - k as f32 * 3.6;
                let abdomen = self.pair(
                    &lower,
                    ("Lumbar artery", "Lumbar vein"),
                    0.2,
                    &[
                        v(s * 3., y + 1.5, -5.5),
                        v(s * 7., y, -5.6),
                        v(s * 10., y - 1., -3.5),
                    ],
                    v(0., 0.55, 0.),
                );
                self.fan(&abdomen, v(s * 0.85, -0.45, 1.9), 0.1, 1, k as f32);
            }
        }
        let trunk = self.path(
            "Pulmonary trunk",
            Artery,
            true,
            1.14,
            &[p, v(-0.15, 2.1, 3.8), v(1.6, 4.65, 3.1), v(2.35, 5., 0.2)],
        );
        for s in [-1., 1.] {
            let side = if s < 0. { "Right" } else { "Left" };
            let pt = |x, y, z| v(s * x, y, z);
            let va = self.path(
                &format!("{side} pulmonary artery"),
                Artery,
                true,
                0.82,
                &[v(2.35, 5., 0.2), pt(4.5, 4., -1.), pt(7.5, 2., -1.5)],
            );
            for h in [-1., 1.] {
                let base = pt(8., 1. + h * 1.6, -2.8);
                let vein = self.path(
                    &format!(
                        "{side} {} pulmonary vein",
                        if h > 0. { "superior" } else { "inferior" }
                    ),
                    Vein,
                    true,
                    0.61,
                    &[base, pt(5.5, 1.35 + h, -3.15), la],
                );
                let b = Branch {
                    out: vec![trunk, va],
                    back: vec![vein],
                    lung: true,
                };
                for k in 0..5 {
                    let angle = TAU * (k as f32) / 5. + 0.5;
                    let ray = pt(
                        2. + angle.cos() * 2.9,
                        h * (3.25 + angle.cos()),
                        angle.sin() * 4.,
                    );
                    let dest = pt(7.5, 1.6, -2.) + ray;
                    let branch = self.pair(
                        &b,
                        ("Lobar artery", "Lobar vein"),
                        0.34,
                        &[dest - ray * 0.48, dest],
                        pt(0.42, -0.6, -0.52),
                    );
                    self.fan(
                        &branch,
                        pt(0.5 + angle.cos() * 1.1, h * 1.95, angle.sin() * 1.15),
                        0.18,
                        2,
                        angle,
                    );
                }
            }
            let great = if s < 0. {
                self.pair(
                    &upper,
                    ("Brachiocephalic trunk", "Right brachiocephalic vein"),
                    0.68,
                    &[v(-2.2, 9., -0.4)],
                    v(-2.1, 0., -0.25),
                )
            } else {
                let innominate = self.path(
                    "Left brachiocephalic vein",
                    Vein,
                    false,
                    0.7,
                    &[v(4.5, 9., 0.8), v(1., 8., 1.4), v(-3.55, 7.1, -0.6)],
                );
                Branch {
                    out: vec![root, turn],
                    back: vec![svc, innominate],
                    lung: false,
                }
            };
            let neck = self.pair(
                &great,
                ("Common carotid artery", "Internal jugular vein"),
                0.48,
                &[pt(2.1, 10., -0.8), pt(2.75, 16., 0.), pt(2.5, 23., 0.8)],
                pt(1.55, 0., -0.4),
            );
            for k in 0..6 {
                let angle = TAU * k as f32 / 6.;
                let head = self.pair(
                    &neck,
                    ("Cranial artery", "Cranial vein"),
                    0.24,
                    &[
                        pt(3., 27., angle.sin() * 3.),
                        pt(
                            4. + angle.cos() * 2.4,
                            32. + angle.cos() * 4.,
                            angle.sin() * 5.,
                        ),
                    ],
                    pt(0.5, 0.4, -0.38),
                );
                self.fan(
                    &head,
                    pt(angle.cos(), 2.9, angle.sin() * 1.6),
                    0.14,
                    2,
                    angle,
                );
            }
            let face = self.pair(
                &neck,
                ("Facial artery", "Facial vein"),
                0.19,
                &[pt(4.5, 26., 4.), pt(4., 29., 7.)],
                pt(0.5, 0., 0.1),
            );
            self.fan(&face, pt(-1., 1.2, 0.25), 0.092, 2, s);
            let arm = self.pair(
                &great,
                ("Subclavian artery", "Subclavian vein"),
                0.55,
                &[pt(4., 10.5, 0.), pt(10., 11., 0.6), pt(18., 8., 0.)],
                pt(0.8, -1.3, 0.55),
            );
            self.fan(&arm, pt(1.55, 0.05, 0.), 0.22, 2, 0.);
            let upper_arm = self.pair(
                &arm,
                ("Axillary artery", "Axillary vein"),
                0.42,
                &[pt(21., 3., 0.5), pt(23., -4., 0.)],
                pt(1.1, 0., -0.3),
            );
            let deep = self.pair(
                &upper_arm,
                ("Deep brachial artery", "Deep brachial vein"),
                0.21,
                &[pt(25., -7., -1.), pt(27., -12., -1.)],
                pt(0.52, 0., -0.1),
            );
            self.fan(&deep, pt(0.35, -1.85, 0.), 0.12, 2, 1.2);
            let elbow = self.pair(
                &upper_arm,
                ("Brachial artery", "Brachial vein"),
                0.36,
                &[pt(25., -12., 0.), pt(28., -21., 1.5)],
                pt(1.1, 0., -0.3),
            );
            for h in [-1., 1.] {
                let wrist = self.pair(
                    &elbow,
                    if h < 0. {
                        ("Ulnar artery", "Ulnar vein")
                    } else {
                        ("Radial artery", "Radial vein")
                    },
                    0.24,
                    &[pt(31. + h * 1.4, -29., 2.), pt(36. + h, -45., 4.)],
                    pt(0.62, 0., 0.35),
                );
                for j in 0..if h < 0. { 3 } else { 2 } {
                    let x = 36. + h * (j as f32 * 1.65 + 0.65);
                    let digit = self.pair(
                        &wrist,
                        ("Digital artery", "Digital vein"),
                        0.105,
                        &[pt(x, -50., 5.), pt(x + 1., -57. + (x - 37.).abs(), 5.5)],
                        pt(0.32, 0., 0.05),
                    );
                    self.bed(&digit, v(0.2, -1., 0.1), "Fingertip capillaries");
                }
            }
            let renal = self.pair(
                &lower,
                ("Renal artery", "Renal vein"),
                0.36,
                &[pt(5., -17., -4.), pt(8., -18., -5.)],
                pt(0., 0.75, 0.6),
            );
            self.fan(&renal, pt(1.65, 0., -0.3), 0.17, 2, 0.2);
            let hip = self.pair(
                &pelvis,
                ("Iliac artery", "Iliac vein"),
                0.57,
                &[pt(4., -39., -3.), pt(8., -45., 0.)],
                pt(-1.35, 0., 0.4),
            );
            self.fan(&hip, pt(2., -2., -1.), 0.25, 2, 0.);
            let deep_leg = self.pair(
                &hip,
                ("Deep femoral artery", "Deep femoral vein"),
                0.31,
                &[pt(11., -51., -1.), pt(12., -62., 0.)],
                pt(-0.9, 0., 0.45),
            );
            self.fan(&deep_leg, pt(0., -3.5, 0.), 0.16, 2, 0.3);
            let thigh = self.pair(
                &hip,
                ("Femoral artery", "Femoral vein"),
                0.46,
                &[pt(9., -57., 1.), pt(7., -70., -1.), pt(8., -82., -2.)],
                pt(-1.15, 0., 0.1),
            );
            self.fan(&thigh, pt(0., -1.7, 0.), 0.18, 2, 0.6);
            for h in [-1., 1.] {
                let shin = self.pair(
                    &thigh,
                    ("Tibial artery", "Tibial vein"),
                    0.26,
                    &[
                        pt(8. + h * 1.65, -91., -1.),
                        pt(9. + h, -111., 0.),
                        pt(9. + h, -119., 2.),
                    ],
                    pt(0.62, 0., 0.3),
                );
                self.fan(&shin, pt(h * 0.3, -0.7, 2.4), 0.14, 2, 0.3);
            }
        }
        // The coronary ostia arise above the aortic valve. Both marginal
        // trees drain through cardiac veins to the coronary sinus.
        let sinus = self.path(
            "Coronary sinus",
            Vein,
            false,
            0.32,
            &[v(-3.8, -0.36, -0.8), ra],
        );
        for s in [-1., 1.] {
            let (artery, vein) = if s < 0. {
                ("Right coronary artery", "Small cardiac vein")
            } else {
                ("Left coronary artery", "Great cardiac vein")
            };
            let art = self.path(
                artery,
                Artery,
                false,
                0.21,
                &[
                    a,
                    v(0.6 + s * 1.8, 0.62, 3.8),
                    v(0.55 + s * 3., -0.12, 3.75),
                    v(0.6 + s * 4.38, -0.65, 3.),
                ],
            );
            let ret = self.path(
                vein,
                Vein,
                false,
                0.19,
                &[
                    v(0.6 + s * 4.26, -1., 3.05),
                    v(0.6 + s * 4.9, -1.1, 1.7),
                    v(0.6 + s * 5., -0.6, 0.),
                    v(0.6, -0.5, -2.8),
                    v(-3.8, -0.36, -0.8),
                ],
            );
            let coronary = Branch {
                out: vec![art],
                back: vec![sinus, ret],
                lung: false,
            };
            for j in 0..3 {
                let f = j as f32;
                let branch = self.pair(
                    &coronary,
                    ("Coronary branch", "Cardiac vein"),
                    0.11,
                    &[
                        v(1. + s * (4.4 - f * 1.5), -1.4, 3.1 + f * 0.62),
                        v(2. + s * (3.6 - f * 1.43), -3.35, 2.96 + f * 0.52),
                    ],
                    v(0.19, -0.05, 0.),
                );
                self.bed(&branch, v(0.4, -0.78, -0.7), "Myocardial capillaries");
            }
        }
        // Split transit at each valve so tracer motion can be gated independently.
        let left = self.path(
            "Left ventricular outflow",
            Transit,
            false,
            0.7,
            &[lv, v(2., -1., 1.25), a],
        );
        let right = self.path(
            "Right ventricular outflow",
            Transit,
            true,
            0.7,
            &[rv, v(-0.9, -1.35, 2.9), p],
        );
        let tr = self.path("Right ventricular inflow", Transit, true, 0.8, &[ra, t, rv]);
        let mi = self.path("Left ventricular inflow", Transit, false, 0.8, &[la, m, lv]);
        self.parts[tr].oxygen = 0.;
        self.parts[mi].oxygen = 1.;
        for (path, valve) in [
            (tr, TRICUSPID),
            (mi, MITRAL),
            (right, PULMONIC),
            (left, AORTIC),
        ] {
            self.parts[path].info = self.parts[valve].info;
            self.parts[path].direction = self.parts[valve].direction;
        }
        self.fit_reference();
        for route in &mut self.systemic {
            route.insert(0, left);
            route.push(tr)
        }
        for route in &mut self.pulmonary {
            route.insert(0, right);
            route.push(mi)
        }
    }

    // Compress terminal beds into the reference silhouette. Apply the same
    // continuous transform at shared endpoints, then recompute arclength.
    fn fit_reference(&mut self) {
        for p in self.parts.iter_mut().filter(|p| p.vessel()) {
            for x in &mut p.points {
                let s = x.x.signum();
                if x.y > 24. {
                    let center = v(0., 34., 0.);
                    let axes = v(8.35, 10., 9.2);
                    *x = center + ((*x - center) / axes).clamp_length_max(1.) * axes;
                } else if x.y < -114. {
                    let center = v(9. * s, -121., 6.);
                    let axes = v(3.75, 2.5, 8.);
                    let t = ((-114. - x.y) * 0.20).clamp(0., 1.);
                    *x = x.lerp(
                        center + ((*x - center) / axes).clamp_length_max(0.98) * axes,
                        t,
                    );
                } else if x.x.abs() > 29. && x.y < -45. {
                    x.x = s * (x.x.abs().clamp(33.9, 40.5));
                } else if p.circuit == 2 && x.x.abs() > 6.5 {
                    let center = v(10. * s, 1., -2.);
                    let axes = v(5.83, 10.7, 6.6);
                    *x = center + ((*x - center) / axes).clamp_length_max(1.) * axes;
                }
            }
            p.center = p.points[p.points.len() / 2];
            p.length = p.points.windows(2).map(|p| p[0].distance(p[1])).sum();
        }
    }
}
