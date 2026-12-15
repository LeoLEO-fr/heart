use super::*;
mod abdomen;
mod head;
mod limbs;
mod thorax;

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
            "Ascending aorta" => (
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
            "Hepatic portal vein" => (
                "Blood from the digestive organs and spleen crosses a second capillary bed in the liver.",
                "Digestive organs → liver sinusoids",
            ),
            "Hepatic sinusoids" => (
                "These liver channels receive blood from the hepatic artery and portal vein. Both routes drain into hepatic veins.",
                "Liver → hepatic veins",
            ),
            "Glomerular capillaries" => (
                "Fluid filters into the nephron while blood cells continue into the efferent arteriole.",
                "Afferent arteriole → efferent arteriole",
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
            side: "",
            code: "",
            kind: k,
            circuit: if lung { 2 } else { 1 },
            oxygen,
            gas_exchange: k == Bed,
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
    // Independent supply and drainage let several territories share a single
    // collecting vein or arterial trunk without duplicating geometry.
    fn supply(&mut self, b: &Branch, name: &str, r: f32, pts: &[Vec3]) -> Branch {
        let mut next = b.clone();
        let mut nodes = vec![*self.parts[*b.out.last().unwrap()].points.last().unwrap()];
        nodes.extend(pts);
        next.out.push(self.path(name, Artery, b.lung, r, &nodes));
        next
    }

    fn drain(&mut self, b: &Branch, name: &str, r: f32, pts: &[Vec3]) -> Branch {
        let mut next = b.clone();
        let mut nodes: Vec<_> = pts.iter().rev().copied().collect();
        nodes.push(self.parts[*b.back.last().unwrap()].points[0]);
        next.back.push(self.path(name, Vein, b.lung, r, &nodes));
        next
    }

    fn territory(&mut self, b: &Branch, names: (&str, &str), r: f32, pts: &[Vec3], dir: Vec3) {
        let offset = dir.normalize().any_orthonormal_vector() * (2.4 * r);
        let twig = self.pair(b, names, r, pts, offset);
        self.fan(&twig, dir, r * 0.46, 0, dir.x + dir.y);
    }

    fn code_since(&mut self, start: usize, code: &'static str) {
        for p in &mut self.parts[start..] {
            p.code = code;
        }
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
        let ostia = v(1.2, 1.5, 1.65);
        let root = self.path("Aortic root", Artery, false, 1.19, &[a, ostia]);
        let ascending = self.path(
            "Ascending aorta",
            Artery,
            false,
            1.18,
            &[ostia, v(1., 3., 1.55), v(-0.45, 5.75, 1.), arch],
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
            &[v(-1.9, -9., -3.4), v(-2.95, -3., -1.6), ra],
        );
        let arch_left = v(1.6, 8.35, -1.7);
        let origin = v(0.8, 8.22, -0.8);
        let turn = self.path("Aortic arch", Artery, false, 1.07, &[arch, origin]);
        let arch_branch = self.path("Aortic arch", Artery, false, 1.05, &[origin, arch_left]);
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
            &[v(2.6, 4.5, -5.), v(2., 2., -5.)],
        );
        let upper = Branch {
            out: vec![root, ascending],
            back: vec![svc],
            lung: false,
        };
        let azygos = self.path(
            "Azygos vein",
            Vein,
            false,
            0.4,
            &[v(-1.75, 2., -5.8), v(-1.8, 4., -5.), v(-3.55, 7.1, -0.6)],
        );
        let ribs = Branch {
            out: vec![root, ascending, turn, arch_branch, distal, desc],
            back: vec![svc, azygos],
            lung: false,
        };
        let innominate = self.path(
            "Left brachiocephalic vein",
            Vein,
            false,
            0.7,
            &[v(4.5, 9., 0.8), v(1., 8., 1.4), v(-3.55, 7.1, -0.6)],
        );
        let mut thorax = self.thorax(ribs, innominate);
        thorax.back = vec![ivc];
        let celiac = self.supply(&thorax, "Descending aorta", 0.79, &[v(1.55, -13., -5.)]);
        let mesenteric = self.supply(&celiac, "Abdominal aorta", 0.77, &[v(1.2, -15., -4.9)]);
        let lower = self.pair(
            &mesenteric,
            ("Abdominal aorta", "Inferior vena cava"),
            0.77,
            &[v(1., -18., -4.8)],
            v(-2.5, 0., 1.),
        );
        let distal_abdomen = self.pair(
            &lower,
            ("Abdominal aorta", "Inferior vena cava"),
            0.74,
            &[v(1., -25., -4.)],
            v(-1.85, 0., 0.35),
        );
        let pelvis = self.pair(
            &distal_abdomen,
            ("Abdominal aorta", "Inferior vena cava"),
            0.69,
            &[v(0.65, -34., -3.)],
            v(-1.85, 0., 0.35),
        );
        self.abdomen(&celiac, &mesenteric, &distal_abdomen);
        let basilar = self.path(
            "Basilar artery",
            Artery,
            false,
            0.22,
            &[v(0., 29., -2.), v(0., 32., -1.6)],
        );
        // A common confluence connects both transverse sinuses to the midline
        // sinuses without drawing duplicated veins on top of each other.
        let sagittal = self.path(
            "Superior sagittal sinus",
            Vein,
            false,
            0.31,
            &[
                v(0., 40., 5.),
                v(0., 42., -1.),
                v(0., 38., -6.7),
                v(0., 32., -7.),
            ],
        );
        let straight = self.path(
            "Straight sinus",
            Vein,
            false,
            0.24,
            &[v(0., 34., -2.), v(0., 32., -7.)],
        );
        let galen = self.path(
            "Great cerebral vein",
            Vein,
            false,
            0.21,
            &[v(0., 34.5, -1.), v(0., 34., -2.)],
        );
        let mut anterior = Vec::new();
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
            let lung_start = self.parts.len();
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
                let start = self.parts.len();
                let lobe = self.pair(
                    &b,
                    ("Lobar artery", "Lobar vein"),
                    0.46,
                    &[pt(8.5, 1.5 + h * 1.35, -1.7)],
                    pt(0.25, -0.36, -0.52),
                );
                self.code_since(
                    start,
                    if h > 0. {
                        "Superior lobe"
                    } else {
                        "Inferior lobe"
                    },
                );
                let middle = if h > 0. && s < 0. {
                    let start = self.parts.len();
                    let branch = self.pair(
                        &b,
                        ("Lobar artery", "Lobar vein"),
                        0.38,
                        &[pt(9., 0., 0.)],
                        pt(0.4, -0.35, -0.48),
                    );
                    self.code_since(start, "Middle lobe");
                    Some(branch)
                } else {
                    None
                };
                for k in 0..5 {
                    let start = self.parts.len();
                    // Typical bronchopulmonary territories S1–S10, including
                    // the right middle lobe and the left lingula (S4–5).
                    let index = k + if h > 0. { 0 } else { 5 };
                    let dest = [
                        pt(9., 7.4, -1.8),
                        pt(11., 5.3, -4.8),
                        pt(10., 4.7, 1.9),
                        pt(12.6, 1.5, 0.6),
                        pt(9., 0., 2.1),
                        pt(10.2, 0., -5.8),
                        pt(7.5, -4.6, -2.),
                        pt(9.8, -4.5, 1.5),
                        pt(13., -4.1, -1.8),
                        pt(10.8, -4.4, -5.5),
                    ][index];
                    let direction = (dest - pt(9.5, 1.7, -2.)).normalize() * 1.95;
                    let branch = self.pair(
                        if k >= 3 {
                            middle.as_ref().unwrap_or(&lobe)
                        } else {
                            &lobe
                        },
                        ("Segmental pulmonary artery", "Segmental pulmonary vein"),
                        0.29,
                        &[dest],
                        pt(0.42, -0.6, -0.52),
                    );
                    self.fan(&branch, direction, 0.18, 2, index as f32);
                    self.code_since(
                        start,
                        ["S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8", "S9", "S10"][index],
                    );
                }
            }
            for p in &mut self.parts[lung_start..] {
                if !p.name.starts_with(side) {
                    p.side = side;
                }
            }
            let mut great = if s < 0. {
                self.pair(
                    &upper,
                    ("Brachiocephalic trunk", "Right brachiocephalic vein"),
                    0.68,
                    &[v(-2.2, 9., -0.4)],
                    v(-2.1, 0., -0.25),
                )
            } else {
                Branch {
                    out: vec![root, ascending, turn],
                    back: vec![svc, innominate],
                    lung: false,
                }
            };
            let start = self.parts.len();
            let neck = self.pair(
                &great,
                ("Common carotid artery", "Internal jugular vein"),
                0.48,
                &[pt(2.1, 10., -0.8), pt(2.75, 16., 0.), pt(2.5, 23., 0.8)],
                pt(1.55, 0., -0.4),
            );
            if s > 0. {
                great.out.push(arch_branch);
            }
            let shoulder = self.pair(
                &great,
                ("Subclavian artery", "Subclavian vein"),
                0.55,
                &[pt(4., 10.5, 0.), pt(6., 10.8, 0.35)],
                pt(0.8, -1.3, 0.55),
            );
            anterior.push(self.head_neck(
                &neck,
                &shoulder,
                [basilar, sagittal, straight, galen],
                s,
            ));
            self.upper_ribs(&shoulder);
            self.arm(&shoulder, s);
            for (k, code) in ["I", "II", "III", "IV"].into_iter().enumerate() {
                let first = self.parts.len();
                let y = -20. - k as f32 * 3.6;
                let abdomen = self.pair(
                    if k < 2 { &lower } else { &distal_abdomen },
                    ("Lumbar artery", "Lumbar vein"),
                    0.16,
                    &[
                        pt(3., y + 1.5, -5.5),
                        pt(7., y, -5.6),
                        pt(10., y - 1., -3.5),
                    ],
                    v(0., 0.55, 0.),
                );
                self.fan(&abdomen, pt(0.85, -0.45, 1.9), 0.09, 1, k as f32);
                self.code_since(first, code);
            }
            self.territory(
                &celiac,
                ("Inferior phrenic artery", "Inferior phrenic vein"),
                0.14,
                &[pt(7., -10., -3.), pt(11., -9., -1.)],
                pt(0.9, -0.5, 0.5),
            );
            let renal = self.pair(
                &lower,
                ("Renal artery", "Renal vein"),
                0.36,
                &[pt(5., -17., -4.), pt(8., -18., -5.)],
                pt(0., 0.75, 0.6),
            );
            let mut gonadal = distal_abdomen.clone();
            if s > 0. {
                gonadal.back.clone_from(&renal.back);
            }
            self.territory(
                &gonadal,
                ("Gonadal artery", "Gonadal vein"),
                0.13,
                &[pt(4., -29., -2.), pt(5., -38., 0.)],
                pt(0.4, -1., 0.3),
            );
            let mut adrenal = if s < 0. { lower.clone() } else { renal.clone() };
            adrenal.out = lower.out.clone();
            self.territory(
                &adrenal,
                ("Middle suprarenal artery", "Suprarenal vein"),
                0.12,
                &[pt(6., -15., -4.)],
                pt(0.4, -0.1, 0.6),
            );
            self.kidney(&renal, s);
            self.leg(&pelvis, s);
            for p in &mut self.parts[start..] {
                p.side = side;
            }
        }
        self.collateral("Anterior communicating artery", &anterior[1], &anterior[0]);
        self.coronaries(root, ra);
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
