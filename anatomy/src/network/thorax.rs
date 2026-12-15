use super::*;

impl Atlas {
    pub(super) fn coronaries(&mut self, root: Id, ra: Vec3) {
        let sinus = self.path(
            "Coronary sinus",
            Vein,
            false,
            0.32,
            &[v(0.6, -0.5, -2.8), v(-3.8, -0.36, -0.8), ra],
        );
        let root = Branch {
            out: vec![root],
            back: vec![sinus],
            lung: false,
        };
        let left = self.supply(
            &root,
            "Left coronary artery",
            0.21,
            &[v(2.6, 1.1, 2.4), v(3.2, 0., 3.4)],
        );
        let great = self.drain(
            &left,
            "Great cardiac vein",
            0.19,
            &[v(5.5, -0.6, 0.), v(5., -1., 2.8), v(3.5, -0.4, 3.55)],
        );
        let lad = self.pair(
            &great,
            (
                "Anterior interventricular artery",
                "Anterior interventricular vein",
            ),
            0.15,
            &[v(2., -1.4, 4.), v(2.5, -3.6, 3.7), v(3.1, -5.4, 2.1)],
            v(0.34, 0., 0.05),
        );
        self.bed(&lad, v(0.3, -0.7, -0.4), "Myocardial capillaries");
        self.territory(
            &lad,
            ("Septal branches", "Septal veins"),
            0.08,
            &[v(1.6, -3.7, 1.1)],
            v(-0.2, 0.5, -0.4),
        );
        let circumflex = self.supply(
            &great,
            "Circumflex artery",
            0.16,
            &[v(5., -0.65, 3.), v(5.8, -1., 0.5)],
        );
        self.territory(
            &circumflex,
            ("Left marginal artery", "Left marginal vein"),
            0.1,
            &[v(5.4, -3.5, 1.6)],
            v(-0.4, -0.8, 0.1),
        );
        let right = self.supply(
            &root,
            "Right coronary artery",
            0.21,
            &[
                v(-1.2, 0.62, 3.8),
                v(-2.45, -0.12, 3.75),
                v(-3.7, -0.65, 3.),
            ],
        );
        let small = self.drain(
            &right,
            "Small cardiac vein",
            0.16,
            &[v(-3.6, -0.8, 0.), v(-4., -1., 2.8)],
        );
        self.territory(
            &small,
            ("Right marginal artery", "Right marginal vein"),
            0.11,
            &[v(-3.4, -2., 3.5), v(-2.2, -3.7, 3.)],
            v(0.5, -0.6, -0.2),
        );
        let posterior = self.supply(
            &right,
            "Right coronary artery",
            0.16,
            &[v(-4., -0.7, 0.), v(-2., -0.85, -2.), v(0.3, -0.9, -2.5)],
        );
        let inferior = self.pair(
            &posterior,
            ("Posterior interventricular artery", "Middle cardiac vein"),
            0.13,
            &[v(1., -3., -2.7), v(2.7, -5.2, -1.6)],
            v(0.32, 0., 0.05),
        );
        self.bed(&inferior, v(0.5, -0.7, 0.4), "Myocardial capillaries");
    }
    fn intercostal(&mut self, b: &Branch, s: f32, level: usize) {
        let start = self.parts.len();
        let y = 2. - (level as f32 - 3.) * 1.6375;
        let width = (1. - (y.max(0.) * 0.026)).min(1.);
        let chest = self.pair(
            b,
            ("Intercostal artery", "Intercostal vein"),
            0.106,
            &[
                v(s * 6., y + 0.32, -6.8),
                v(s * 12. * width, y, -4.2),
                v(s * 13.8 * width, y - 1.6, 0.),
                v(s * 12. * width, y - 2.2, 4.8),
            ],
            v(0., -0.34, 0.),
        );
        self.fan(&chest, v(-s * 1.6, -0.2, 0.8), 0.063, 0, level as f32);
        self.code_since(
            start,
            [
                "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI",
            ][level - 1],
        );
        for p in &mut self.parts[start..] {
            p.side = if s < 0. { "Right" } else { "Left" };
        }
    }

    pub(super) fn upper_ribs(&mut self, shoulder: &Branch) {
        let s = self.parts[*shoulder.out.last().unwrap()].center.x.signum();
        let trunk = self.supply(
            shoulder,
            "Costocervical trunk",
            0.18,
            &[v(4.5 * s, 9., -3.5)],
        );
        let supreme = self.pair(
            &trunk,
            ("Supreme intercostal artery", "Supreme intercostal vein"),
            0.14,
            &[v(3.2 * s, 6., -5.8)],
            v(0., 0.35, -0.1),
        );
        self.intercostal(&supreme, s, 1);
        self.intercostal(&supreme, s, 2);
        self.territory(
            &trunk,
            ("Deep cervical artery", "Deep cervical vein"),
            0.13,
            &[v(4. * s, 14., -4.), v(3.5 * s, 22., -4.8)],
            v(0.5 * s, 1.1, 0.3),
        );
    }

    pub(super) fn thorax(&mut self, mut ribs: Branch, innominate: Id) -> Branch {
        let mut levels = vec![ribs.clone()];
        for k in 1..=8 {
            let y = 2. - k as f32 * 1.6375;
            ribs = self.supply(&ribs, "Thoracic aorta", 0.8, &[v(1.85, y, -5.)]);
            ribs = self.drain(&ribs, "Azygos vein", 0.39, &[v(-1.75, y, -5.8)]);
            levels.push(ribs.clone());
        }
        let mut superior = levels[0].clone();
        superior.back = vec![ribs.back[0], innominate];
        let superior = self.drain(
            &superior,
            "Left superior intercostal vein",
            0.22,
            &[v(4., 6., -4.), v(3.8, 1., -6.)],
        );
        let hemi = self.drain(
            &levels[5],
            "Hemiazygos vein",
            0.28,
            &[v(1., -6.5, -6.8), v(3.6, -8., -6.3)],
        );
        let accessory = self.drain(
            &levels[5],
            "Accessory hemiazygos vein",
            0.22,
            &[v(0., -5., -6.8), v(3.6, -4., -6.2)],
        );
        for (k, level) in levels.iter().enumerate() {
            self.intercostal(level, -1., k + 3);
            let collector = match k {
                0 | 1 => &superior,
                2..=5 => &accessory,
                _ => &hemi,
            };
            let left = Branch {
                out: level.out.clone(),
                ..collector.clone()
            };
            self.intercostal(&left, 1., k + 3);
        }
        self.territory(
            &levels[4],
            ("Esophageal branches", "Esophageal veins"),
            0.11,
            &[v(0., -3., -3.), v(0., -8., -2.)],
            v(0.23, -1., 0.1),
        );
        for s in [-1., 1.] {
            let first = self.parts.len();
            let drainage = if s < 0. { &levels[0] } else { &accessory };
            let bronchi = Branch {
                out: levels[0].out.clone(),
                ..drainage.clone()
            };
            self.territory(
                &bronchi,
                ("Bronchial artery", "Bronchial vein"),
                0.1,
                &[v(5. * s, 2., -3.), v(8. * s, 1., -2.)],
                v(s, -0.7, -0.5),
            );
            let subcostal = Branch {
                out: ribs.out.clone(),
                ..if s < 0. { ribs.clone() } else { hemi.clone() }
            };
            self.territory(
                &subcostal,
                ("Subcostal artery", "Subcostal vein"),
                0.12,
                &[v(9. * s, -13., -5.), v(13. * s, -15., 0.)],
                v(-s, 0., 1.4),
            );
            for p in &mut self.parts[first..] {
                p.side = if s < 0. { "Right" } else { "Left" };
            }
        }
        ribs
    }
}
