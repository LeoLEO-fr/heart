use super::*;

impl Atlas {
    pub(super) fn arm(&mut self, shoulder: &Branch, s: f32) {
        let p = |x, y, z| v(s * x, y, z);
        let mut thoracic = shoulder.clone();
        thoracic.back.pop(); // internal thoracic veins drain to the brachiocephalic veins
        let mammary = self.pair(
            &thoracic,
            ("Internal thoracic artery", "Internal thoracic vein"),
            0.16,
            &[p(3.4, 8., 4.), p(3.1, -1., 6.4), p(3.2, -9., 6.)],
            p(0.55, 0., 0.2),
        );
        self.territory(
            &mammary,
            ("Superior epigastric artery", "Superior epigastric vein"),
            0.11,
            &[p(3., -18., 6.)],
            p(0.5, -1.7, -0.1),
        );
        self.territory(
            &mammary,
            ("Musculophrenic artery", "Musculophrenic vein"),
            0.11,
            &[p(10., -12., 4.)],
            p(0.5, -0.6, -0.8),
        );
        let thyroid = self.supply(shoulder, "Thyrocervical trunk", 0.17, &[p(6., 12., 0.)]);
        self.territory(
            &thyroid,
            ("Suprascapular artery", "Suprascapular vein"),
            0.11,
            &[p(11., 11., -2.), p(16., 8., -3.5)],
            p(-0.2, -0.9, -0.8),
        );
        let arm = self.pair(
            shoulder,
            ("Subclavian artery", "Subclavian vein"),
            0.5,
            &[p(10., 11., 0.6), p(18., 8., 0.)],
            p(0.8, -1.3, 0.55),
        );
        let axilla = self.pair(
            &arm,
            ("Axillary artery", "Axillary vein"),
            0.42,
            &[p(21., 3., 0.5), p(23., -4., 0.)],
            p(1.1, 0., -0.3),
        );
        self.territory(
            &axilla,
            ("Lateral thoracic artery", "Lateral thoracic vein"),
            0.14,
            &[p(16., -1., 2.), p(14., -5., 3.)],
            p(-0.7, -1., 0.5),
        );
        self.territory(
            &axilla,
            ("Subscapular artery", "Subscapular vein"),
            0.17,
            &[p(16., 0., -4.), p(14., -5., -5.)],
            p(-0.7, -1., 0.1),
        );
        self.territory(
            &axilla,
            (
                "Posterior circumflex humeral artery",
                "Posterior circumflex humeral vein",
            ),
            0.13,
            &[p(23., 0., -2.), p(24., 2., -1.)],
            p(-0.1, 0.7, 0.7),
        );
        let deep = self.pair(
            &axilla,
            ("Deep brachial artery", "Deep brachial vein"),
            0.21,
            &[p(25., -7., -1.), p(27., -12., -1.)],
            p(0.52, 0., -0.1),
        );
        self.fan(&deep, p(0.35, -1.85, 0.), 0.12, 2, 1.2);
        let elbow = self.pair(
            &axilla,
            ("Brachial artery", "Brachial vein"),
            0.36,
            &[p(25., -12., 0.), p(28., -21., 1.5)],
            p(1.1, 0., -0.3),
        );
        let cephalic = self.drain(
            &axilla,
            "Cephalic vein",
            0.19,
            &[p(25., -6., 1.3), p(28., -14., 2.), p(30., -21., 2.8)],
        );
        let basilic = self.drain(
            &axilla,
            "Basilic vein",
            0.2,
            &[p(23., -10., 1.8), p(26., -20., 2.6)],
        );
        let median = self.drain(
            &basilic,
            "Median cubital vein",
            0.15,
            &[p(28., -21., 3.2), p(30., -21., 2.8)],
        );
        for (h, names, surface, superficial, arches) in [
            (
                -1.,
                ("Ulnar artery", "Ulnar vein"),
                basilic,
                "Basilic vein",
                ("Superficial palmar arch", "Superficial palmar venous arch"),
            ),
            (
                1.,
                ("Radial artery", "Radial vein"),
                cephalic,
                "Cephalic vein",
                ("Deep palmar arch", "Deep palmar venous arch"),
            ),
        ] {
            let proximal = self.pair(
                &elbow,
                names,
                0.24,
                &[p(31. + h * 1.4, -29., 2.)],
                p(0.62, 0., 0.35),
            );
            if h < 0. {
                let interosseous = self.supply(
                    &proximal,
                    "Common interosseous artery",
                    0.14,
                    &[p(31., -30., 1.2)],
                );
                self.territory(
                    &interosseous,
                    ("Anterior interosseous artery", "Anterior interosseous vein"),
                    0.1,
                    &[p(34., -40., 2.5)],
                    p(0.2, -1.2, 0.2),
                );
                self.territory(
                    &interosseous,
                    (
                        "Posterior interosseous artery",
                        "Posterior interosseous vein",
                    ),
                    0.1,
                    &[p(33., -37., 0.4)],
                    p(0.2, -1.1, 0.4),
                );
            }
            let wrist = self.pair(
                &proximal,
                names,
                0.2,
                &[p(36. + h, -45., 4.)],
                p(0.62, 0., 0.35),
            );
            let palm = self.pair(
                &wrist,
                arches,
                0.14,
                &[
                    p(36.8 + h * 1.4, -47., 4.7),
                    p(37. + h * 0.6, -49., 4.8 - h * 0.35),
                ],
                p(0.3, 0., 0.26),
            );
            let digits: &[(&str, f32, f32)] = if h < 0. {
                &[("III", 36.8, -57.), ("IV", 35.6, -56.), ("V", 34.3, -54.)]
            } else {
                &[("I", 39.7, -52.), ("II", 38.1, -56.)]
            };
            for &(code, x, y) in digits {
                let start = self.parts.len();
                let digit = self.pair(
                    &palm,
                    (
                        if code == "I" {
                            "Principal artery of thumb"
                        } else {
                            "Palmar digital artery"
                        },
                        "Palmar digital vein",
                    ),
                    0.083,
                    &[p(x, -50., 5.), p(x, y, 5.5)],
                    p(0.25, 0., 0.05),
                );
                self.bed(&digit, p(0.1, -0.8, 0.1), "Fingertip capillaries");
                self.code_since(start, code);
            }
            let mut dorsal = self.drain(
                &surface,
                superficial,
                0.17,
                &[p(31. + h * 2., -30., 3.4), p(36. + h * 1.7, -45., 3.2)],
            );
            dorsal.out = wrist.out;
            self.territory(
                &dorsal,
                ("Dorsal carpal branch", "Dorsal venous network of hand"),
                0.11,
                &[p(37. + h, -48., 3.)],
                p(-0.35 * h, -1.1, 0.1),
            );
            if h > 0. {
                let forearm = Branch {
                    out: proximal.out,
                    ..median.clone()
                };
                self.territory(
                    &forearm,
                    ("Muscular branches", "Median antebrachial vein"),
                    0.12,
                    &[p(31., -31., 3.1), p(34., -40., 4.)],
                    p(0.35, -1.2, 0.2),
                );
            }
        }
    }

    pub(super) fn leg(&mut self, pelvis: &Branch, s: f32) {
        let p = |x, y, z| v(s * x, y, z);
        let iliac = self.pair(
            pelvis,
            ("Common iliac artery", "Common iliac vein"),
            0.57,
            &[p(4., -39., -3.)],
            p(-1.35, 0., 0.4),
        );
        let internal = self.pair(
            &iliac,
            ("Internal iliac artery", "Internal iliac vein"),
            0.35,
            &[p(4., -42., -3.6)],
            p(-0.85, 0., 0.3),
        );
        for (names, x, y, z) in [
            (
                ("Superior gluteal artery", "Superior gluteal vein"),
                10.,
                -42.,
                -5.,
            ),
            (
                ("Inferior gluteal artery", "Inferior gluteal vein"),
                9.,
                -47.,
                -4.,
            ),
            (("Obturator artery", "Obturator vein"), 5., -49., 0.5),
            (
                ("Superior vesical artery", "Vesical venous plexus"),
                1.4,
                -42.,
                2.,
            ),
            (
                ("Internal pudendal artery", "Internal pudendal vein"),
                2.4,
                -47.,
                -1.,
            ),
            (
                ("Middle rectal artery", "Middle rectal vein"),
                1.,
                -43.,
                -2.,
            ),
            (("Iliolumbar artery", "Iliolumbar vein"), 7., -35., -4.5),
        ] {
            self.territory(&internal, names, 0.15, &[p(x, y, z)], p(0.4, -1., 0.4));
        }
        let hip = self.pair(
            &iliac,
            ("External iliac artery", "External iliac vein"),
            0.48,
            &[p(8., -45., 0.)],
            p(-1.35, 0., 0.4),
        );
        self.territory(
            &hip,
            ("Inferior epigastric artery", "Inferior epigastric vein"),
            0.14,
            &[p(5., -39., 3.8), p(3., -30., 5.6)],
            p(0.5, 2., 0.1),
        );
        self.territory(
            &hip,
            ("Deep circumflex iliac artery", "Deep circumflex iliac vein"),
            0.12,
            &[p(11., -39., 1.), p(13., -36., -1.)],
            p(-0.4, 1., -0.3),
        );
        let femoral = self.pair(
            &hip,
            ("Femoral artery", "Femoral vein"),
            0.46,
            &[p(8., -49., 1.)],
            p(-1.15, 0., 0.1),
        );
        let deep = self.pair(
            &femoral,
            ("Deep femoral artery", "Deep femoral vein"),
            0.31,
            &[p(10., -52., -1.), p(11., -55., -2.)],
            p(-0.9, 0., 0.45),
        );
        self.territory(
            &deep,
            (
                "Medial circumflex femoral artery",
                "Medial circumflex femoral vein",
            ),
            0.16,
            &[p(7., -53., -2.)],
            p(-0.6, 1., -0.2),
        );
        self.territory(
            &deep,
            (
                "Lateral circumflex femoral artery",
                "Lateral circumflex femoral vein",
            ),
            0.18,
            &[p(13., -54., 0.)],
            p(0.5, -1., 0.4),
        );
        let perforators = self.pair(
            &deep,
            ("Perforating arteries", "Perforating veins"),
            0.18,
            &[p(12., -64., -1.)],
            p(-0.5, 0., 0.2),
        );
        self.fan(&perforators, p(-0.3, -3.3, 0.), 0.11, 2, 0.3);
        let thigh = self.pair(
            &femoral,
            ("Femoral artery", "Femoral vein"),
            0.4,
            &[p(9., -57., 1.), p(7., -70., -1.), p(8., -78., -2.)],
            p(-1.15, 0., 0.1),
        );
        let knee = self.pair(
            &thigh,
            ("Popliteal artery", "Popliteal vein"),
            0.36,
            &[p(8., -82., -2.), p(8.5, -86., -1.8)],
            p(-0.85, 0., 0.2),
        );
        self.territory(
            &knee,
            ("Genicular arteries", "Genicular veins"),
            0.14,
            &[p(10., -82., 0.), p(9., -82., 2.)],
            p(-1., 0.65, 0.1),
        );
        let shin = self.pair(
            &knee,
            ("Anterior tibial artery", "Anterior tibial vein"),
            0.22,
            &[p(9., -91., 1.6), p(9.4, -111., 1.8), p(9., -119., 3.)],
            p(0.57, 0., 0.2),
        );
        let calf = self.pair(
            &knee,
            ("Tibioperoneal trunk", "Tibioperoneal venous trunk"),
            0.27,
            &[p(8., -90., -2.)],
            p(-0.7, 0., 0.2),
        );
        let fibular = self.pair(
            &calf,
            ("Fibular artery", "Fibular vein"),
            0.18,
            &[p(11., -98., -2.), p(11., -113., -1.)],
            p(-0.55, 0., 0.25),
        );
        self.fan(&fibular, p(-0.2, -1.75, 0.7), 0.09, 1, s);
        let tibial = self.pair(
            &calf,
            ("Posterior tibial artery", "Posterior tibial vein"),
            0.23,
            &[p(7., -97., -2.), p(7., -111., -1.), p(7., -120., 1.)],
            p(0.56, 0., 0.14),
        );
        self.territory(
            &tibial,
            ("Medial plantar artery", "Medial plantar veins"),
            0.14,
            &[p(7., -122., 6.)],
            p(0., 0.1, 1.35),
        );
        let plantar = self.pair(
            &tibial,
            ("Lateral plantar artery", "Lateral plantar veins"),
            0.16,
            &[p(10.6, -122., 4.), p(10.7, -122., 7.5)],
            p(-0.36, 0.15, 0.1),
        );
        self.territory(
            &plantar,
            ("Deep plantar arch", "Plantar venous arch"),
            0.13,
            &[p(9., -122., 9.), p(7.5, -122., 9.)],
            p(-0.1, 0., 1.1),
        );
        let foot = self.pair(
            &shin,
            ("Dorsalis pedis artery", "Dorsal veins of foot"),
            0.16,
            &[p(8., -119.6, 6.), p(8., -119.9, 8.5)],
            p(0.42, 0.1, 0.1),
        );
        let arch = self.pair(
            &foot,
            ("Arcuate artery", "Dorsal venous arch of foot"),
            0.11,
            &[p(9., -120., 9.), p(10., -120., 8.7)],
            p(0.25, 0.1, 0.12),
        );
        for (i, code) in ["I", "II", "III", "IV", "V"].into_iter().enumerate() {
            let start = self.parts.len();
            let x = 7.2 + i as f32 * 0.9;
            let source = if i < 2 { &foot } else { &arch };
            let metatarsal = self.pair(
                source,
                ("Dorsal metatarsal artery", "Dorsal metatarsal vein"),
                0.082,
                &[p(x, -120.6, 10.4)],
                p(0.2, 0., 0.1),
            );
            let toe = self.pair(
                &metatarsal,
                (
                    "Dorsal digital artery of foot",
                    "Dorsal digital vein of foot",
                ),
                0.061,
                &[p(x, -121., 12.6 - i as f32 * 0.25)],
                p(0.15, 0., 0.02),
            );
            self.bed(&toe, p(0., 0., 0.5), "Toe capillaries");
            self.code_since(start, code);
        }
        for (b, name, h, pts) in [
            (
                &femoral,
                "Great saphenous vein",
                -1.,
                vec![
                    p(5., -55., 2.),
                    p(4.5, -76., 0.5),
                    p(5., -95., 1.),
                    p(6.5, -118., 2.),
                ],
            ),
            (
                &knee,
                "Small saphenous vein",
                1.,
                vec![p(9., -96., -3.5), p(10.5, -111., -2.), p(11.6, -118., 1.)],
            ),
        ] {
            let mut superficial = self.drain(b, name, 0.2, &pts);
            superficial.out = foot.out.clone();
            self.territory(
                &superficial,
                (
                    if h < 0. {
                        "Medial tarsal arteries"
                    } else {
                        "Lateral tarsal artery"
                    },
                    "Marginal vein of foot",
                ),
                0.1,
                &[p(9. + h * 2.35, -120., 6.)],
                p(0., 0.25, 1.1),
            );
        }
    }
}
