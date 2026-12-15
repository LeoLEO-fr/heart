use super::*;

impl Atlas {
    pub(super) fn abdomen(&mut self, celiac: &Branch, mesenteric: &Branch, distal: &Branch) {
        let liver = self.drain(
            celiac,
            "Hepatic vein",
            0.53,
            &[v(-5., -10., -1.), v(-9., -12., 1.)],
        );
        let trunk = self.supply(&liver, "Celiac trunk", 0.41, &[v(0., -13., -1.)]);
        let hepatic = self.supply(
            &trunk,
            "Common hepatic artery",
            0.28,
            &[v(-3., -14., 1.), v(-5., -14., 2.)],
        );
        let proper = self.supply(&hepatic, "Proper hepatic artery", 0.21, &[v(-6., -12., 1.)]);
        for (name, x) in [("Right hepatic artery", -11.), ("Left hepatic artery", -4.)] {
            let lobar = self.supply(&proper, name, 0.15, &[v(x, -11., 2.)]);
            self.bed(&lobar, v(-0.2, -1., 1.), "Hepatic sinusoids");
        }
        // Portal blood has already crossed the gut/splenic bed. Model its
        // passage through sinusoids at the venous end of the colour scale.
        let mut portal = trunk.clone();
        let sinusoid = self.path(
            "Hepatic sinusoids",
            Bed,
            false,
            0.08,
            &[
                v(-7., -13., 2.),
                v(-8., -14., 2.8),
                v(-10., -13., 2.),
                v(-9., -12., 1.),
            ],
        );
        self.parts[sinusoid].oxygen = 0.;
        self.parts[sinusoid].gas_exchange = false;
        portal.back.push(sinusoid);
        let portal = self.drain(
            &portal,
            "Hepatic portal vein",
            0.57,
            &[v(-4., -15., 1.), v(-1., -17., 0.)],
        );
        self.territory(
            &portal,
            ("Left gastric artery", "Left gastric vein"),
            0.15,
            &[v(2., -11., 2.), v(5., -13., 3.)],
            v(1., -0.8, 0.4),
        );
        let gastric = Branch {
            out: proper.out,
            ..portal.clone()
        };
        self.territory(
            &gastric,
            ("Right gastric artery", "Right gastric vein"),
            0.12,
            &[v(-3., -15., 2.6), v(1., -15., 3.)],
            v(1., 0.3, 0.5),
        );
        let splenic = self.pair(
            &portal,
            ("Splenic artery", "Splenic vein"),
            0.29,
            &[v(3., -14., 0.), v(5., -13.4, -1.), v(7., -15., -1.6)],
            v(0., -1.1, -0.5),
        );
        let spleen = self.pair(
            &splenic,
            ("Splenic artery", "Splenic vein"),
            0.24,
            &[v(10., -14., -2.), v(12., -13., -3.)],
            v(0., -0.7, -0.4),
        );
        self.fan(&spleen, v(0.9, -1.2, 0.5), 0.12, 1, 1.);
        self.territory(
            &spleen,
            ("Short gastric arteries", "Short gastric veins"),
            0.11,
            &[v(9., -11., 0.), v(7., -11., 2.)],
            v(-0.8, 0.1, 0.6),
        );
        self.territory(
            &splenic,
            ("Left gastro-omental artery", "Left gastro-omental vein"),
            0.13,
            &[v(8., -16., 2.), v(6., -18., 4.)],
            v(-1.3, -0.1, 0.2),
        );
        self.territory(
            &splenic,
            ("Pancreatic branches", "Pancreatic veins"),
            0.12,
            &[v(4., -16., -0.2)],
            v(-1., 0.1, 0.5),
        );
        let superior = Branch {
            out: mesenteric.out.clone(),
            ..portal
        };
        let sma = self.pair(
            &superior,
            ("Superior mesenteric artery", "Superior mesenteric vein"),
            0.36,
            &[v(0., -17., -1.), v(0.4, -21., 2.)],
            v(-1., 0., 0.4),
        );
        let duodenum = Branch {
            out: hepatic.out,
            ..sma.clone()
        };
        let gastroduodenal = self.supply(
            &duodenum,
            "Gastroduodenal artery",
            0.19,
            &[v(-4., -17., 2.)],
        );
        self.territory(
            &gastroduodenal,
            ("Right gastro-omental artery", "Right gastro-omental vein"),
            0.13,
            &[v(-2., -18., 4.), v(2., -18.5, 4.)],
            v(1., 0., 0.1),
        );
        self.territory(
            &gastroduodenal,
            (
                "Superior pancreaticoduodenal artery",
                "Superior pancreaticoduodenal vein",
            ),
            0.11,
            &[v(-4., -19., 1.)],
            v(0.7, -0.6, -0.6),
        );
        for (names, x, y) in [
            (("Middle colic artery", "Middle colic vein"), 0., -19.),
            (("Right colic artery", "Right colic vein"), -10., -24.),
            (("Jejunal arteries", "Jejunal veins"), 5., -23.),
            (("Ileal arteries", "Ileal veins"), -3., -29.),
            (("Ileocolic artery", "Ileocolic vein"), -9., -31.),
        ] {
            self.territory(
                &sma,
                names,
                0.18,
                &[v(x * 0.55, y * 0.45 - 11., 3.7), v(x, y, 4.2)],
                v(if x < 0. { -1.3 } else { 1.3 }, -0.85, 0.4),
            );
        }
        // A common drainage variant has the inferior mesenteric vein join the splenic vein.
        let inferior = Branch {
            out: distal.out.clone(),
            ..splenic
        };
        let ima = self.pair(
            &inferior,
            ("Inferior mesenteric artery", "Inferior mesenteric vein"),
            0.22,
            &[v(3., -26., -1.), v(5., -29., 1.)],
            v(0.75, 0., 0.45),
        );
        for (names, x, y) in [
            (("Left colic artery", "Left colic vein"), 10., -23.),
            (("Sigmoid arteries", "Sigmoid veins"), 7., -34.),
            (("Superior rectal artery", "Superior rectal vein"), 0., -39.),
        ] {
            self.territory(
                &ima,
                names,
                0.15,
                &[v(x * 0.5 + 3., (y - 29.) * 0.5, 2.), v(x, y, 1.)],
                v(-0.4, -1.2, 0.2),
            );
        }
    }
    pub(super) fn kidney(&mut self, renal: &Branch, s: f32) {
        let p = |x, y, z| v(s * x, y, z);
        let hilum = p(8., -18., -5.);
        for (code, dir) in [
            ("Superior segment", p(0.55, 0.84, 0.)),
            ("Anterosuperior segment", p(0.71, 0.4, 0.58)),
            ("Anteroinferior segment", p(0.71, -0.4, 0.58)),
            ("Inferior segment", p(0.55, -0.84, 0.)),
            ("Posterior segment", p(0.78, 0., -0.65)),
        ] {
            let start = self.parts.len();
            let tangent = dir.any_orthonormal_vector();
            let offset = dir.cross(tangent);
            let segment = self.supply(renal, "Segmental renal artery", 0.17, &[hilum + dir * 1.25]);
            let interlobar = self.pair(
                &segment,
                ("Interlobar renal artery", "Interlobar renal vein"),
                0.12,
                &[hilum + dir * 2.35],
                offset * 0.34,
            );
            let arc = hilum + dir * 2.7 + tangent * 0.7;
            let arcuate = self.pair(
                &interlobar,
                ("Arcuate renal artery", "Arcuate renal vein"),
                0.09,
                &[arc],
                offset * 0.27,
            );
            let cortex = arc + dir * 0.55;
            let radiate = self.pair(
                &arcuate,
                ("Cortical radiate artery", "Cortical radiate vein"),
                0.065,
                &[cortex],
                offset * 0.22,
            );
            let inlet = cortex + tangent * 0.39;
            let mut afferent = self.supply(&radiate, "Afferent arteriole", 0.046, &[inlet]);
            // Blood cells stay in the capillary tuft during filtration.
            let outlet = inlet + dir * 0.23;
            let tuft = self.path(
                "Glomerular capillaries",
                Bed,
                false,
                0.033,
                &[
                    inlet,
                    inlet + tangent * 0.17,
                    inlet + tangent * 0.23 + dir * 0.2,
                    outlet,
                ],
            );
            self.parts[tuft].gas_exchange = false;
            afferent.out.push(tuft);
            let efferent = self.supply(
                &afferent,
                "Efferent arteriole",
                0.039,
                &[outlet + offset * 0.27],
            );
            self.bed(
                &efferent,
                -dir * 0.4 + offset * 0.25,
                "Peritubular capillaries",
            );
            self.code_since(start, code);
        }
    }
}
