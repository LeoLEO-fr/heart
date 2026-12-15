use super::*;

impl Atlas {
    // Route a representative collateral flow through an anastomosis. Beyond
    // the junction the collateral uses the same distal vessels as its recipient.
    pub(super) fn collateral(&mut self, name: &str, source: &Branch, target: &Branch) {
        let junction = *self.parts[*target.out.last().unwrap()]
            .points
            .last()
            .unwrap();
        let mut ids = self.supply(source, name, 0.1, &[junction]).out;
        let recipient = self
            .systemic
            .iter()
            .find(|r| r.starts_with(&target.out))
            .unwrap();
        ids.extend_from_slice(&recipient[target.out.len()..]);
        self.systemic.push(ids);
    }

    pub(super) fn head_neck(
        &mut self,
        neck: &Branch,
        shoulder: &Branch,
        [basilar, sagittal, straight, galen]: [Id; 4],
        s: f32,
    ) -> Branch {
        let p = |x, y, z| v(s * x, y, z);
        let external = self.supply(
            neck,
            "External carotid artery",
            0.26,
            &[p(3.2, 25., 1.5), p(4.8, 27., 1.)],
        );
        let face = self.drain(&external, "Common facial vein", 0.25, &[p(4.3, 25., 2.8)]);
        self.territory(
            &face,
            ("Facial artery", "Facial vein"),
            0.16,
            &[p(4.6, 26., 4.), p(3.8, 29., 6.4), p(2., 31., 7.5)],
            p(-0.7, 0.65, 0.2),
        );
        self.territory(
            &face,
            ("Lingual artery", "Lingual vein"),
            0.14,
            &[p(2.4, 26., 3.1), p(1., 26., 5.)],
            p(-0.3, 0.2, 0.5),
        );
        self.territory(
            &external,
            ("Superior thyroid artery", "Superior thyroid vein"),
            0.15,
            &[p(2.1, 23., 2.), p(1.7, 20., 2.6)],
            p(-0.6, -0.5, 0.3),
        );
        let scalp = Branch {
            out: external.out,
            ..shoulder.clone()
        };
        let jugular = self.drain(
            &scalp,
            "External jugular vein",
            0.3,
            &[p(5.8, 16., 0.4), p(5.2, 23., 0.8), p(5., 26., 0.4)],
        );
        let temple = self.drain(&jugular, "Retromandibular vein", 0.21, &[p(5.6, 28., 1.)]);
        for (names, x, y, z, dy) in [
            (("Maxillary artery", "Maxillary vein"), 3., 30., 4., 0.8),
            (
                ("Superficial temporal artery", "Superficial temporal vein"),
                6.6,
                35.,
                2.,
                2.1,
            ),
            (
                ("Posterior auricular artery", "Posterior auricular vein"),
                6.9,
                32.,
                -2.,
                1.,
            ),
            (("Occipital artery", "Occipital vein"), 4., 34., -7., 2.1),
        ] {
            let b = if z > 0. { &temple } else { &jugular };
            self.territory(
                b,
                names,
                0.14,
                &[p(6., 29., z * 0.52), p(x, y, z)],
                p(-0.45, dy, 0.7),
            );
        }
        let internal = self.supply(
            neck,
            "Internal carotid artery",
            0.29,
            &[p(2., 27., -0.8), p(1.5, 30., 0.), p(1.4, 32., 1.4)],
        );
        let sigmoid = self.drain(
            &internal,
            "Sigmoid sinus",
            0.36,
            &[p(3.8, 28., -1.), p(5.2, 30., -3.1)],
        );
        let cavernous = self.drain(
            &sigmoid,
            "Inferior petrosal sinus",
            0.15,
            &[p(2., 30., -0.8)],
        );
        let orbit = self.drain(&cavernous, "Cavernous sinus", 0.25, &[p(2., 31., 1.5)]);
        self.territory(
            &orbit,
            ("Ophthalmic artery", "Superior ophthalmic vein"),
            0.09,
            &[p(2.9, 31.8, 4.), p(3., 32., 6.)],
            p(0.35, 0.2, 0.4),
        );
        let transverse = self.drain(
            &sigmoid,
            "Transverse sinus",
            0.34,
            &[p(4.8, 31., -5.), v(0., 32., -7.)],
        );
        let mut cortex = transverse.clone();
        cortex.back.push(sagittal);
        let mut deep = transverse.clone();
        deep.back.extend([straight, galen]);
        self.territory(
            &deep,
            ("Anterior choroidal artery", "Internal cerebral vein"),
            0.1,
            &[p(1., 33., -0.8), p(1.7, 35., -1.6)],
            p(0.3, 0.8, 0.5),
        );
        let middle = self.pair(
            &orbit,
            ("Middle cerebral artery", "Superficial middle cerebral vein"),
            0.19,
            &[p(4., 33., 1.), p(6., 35., 0.)],
            p(-0.45, 0.45, 0.2),
        );
        self.fan(&middle, p(-0.3, 2.1, 0.6), 0.105, 2, s);
        let aca = self.supply(
            &cortex,
            "Anterior cerebral artery",
            0.17,
            &[p(0.55, 33., 2.1)],
        );
        let anterior = self.pair(
            &aca,
            ("Anterior cerebral artery", "Superior cerebral veins"),
            0.15,
            &[p(0.75, 34., 3.), p(1.2, 37., 4.7), p(1.5, 39., 2.5)],
            p(0.55, -0.25, 0.3),
        );
        self.fan(&anterior, p(0.6, 0.55, -1.7), 0.09, 2, s);
        let vertebral = self.pair(
            shoulder,
            ("Vertebral artery", "Vertebral vein"),
            0.21,
            &[p(3.2, 14., -2.6), p(2.5, 24., -3.), p(2., 28., -3.)],
            p(0.65, 0., 0.2),
        );
        self.territory(
            &vertebral,
            ("Spinal branches", "Spinal veins"),
            0.1,
            &[p(1., 25., -3.8), p(0.8, 18., -3.6)],
            p(0.3, -1.2, 0.1),
        );
        let hindbrain = Branch {
            out: vertebral.out,
            ..transverse
        };
        self.territory(
            &hindbrain,
            (
                "Posterior inferior cerebellar artery",
                "Inferior cerebellar veins",
            ),
            0.12,
            &[p(3.8, 29., -4.)],
            p(-0.5, 0.4, -1.1),
        );
        let mut posterior = self.supply(&hindbrain, "Vertebral artery", 0.19, &[v(0., 29., -2.)]);
        posterior.out.push(basilar);
        self.territory(
            &posterior,
            ("Superior cerebellar artery", "Superior cerebellar veins"),
            0.12,
            &[p(2., 31., -3.), p(3., 31., -4.)],
            p(0.45, 0.1, -1.2),
        );
        let mut pca = self.supply(
            &posterior,
            "Posterior cerebral artery",
            0.17,
            &[p(1.75, 32., -1.4)],
        );
        pca.back = deep.back;
        let occipital = self.pair(
            &pca,
            ("Posterior cerebral artery", "Basal vein"),
            0.16,
            &[p(2.5, 33., -2.), p(3.6, 35., -5.)],
            p(-0.45, 0.35, 0.1),
        );
        self.fan(&occipital, p(-0.3, 1.3, -0.8), 0.09, 2, s);
        self.collateral("Posterior communicating artery", &internal, &pca);
        aca
    }
}
