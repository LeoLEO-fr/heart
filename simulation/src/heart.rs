#[derive(Clone, Copy)]
pub struct Beat {
    pub phase: f32,
}
impl Beat {
    pub fn name(self) -> &'static str {
        match self.phase {
            x if x < 0.09 => "Ventricular filling",
            x if x < 0.23 => "Atrial systole",
            x if x < 0.29 => "Isovolumetric contraction",
            x if x < 0.60 => "Ventricular ejection",
            x if x < 0.67 => "Isovolumetric relaxation",
            _ => "Ventricular filling",
        }
    }
    pub fn motion(self, sv: f32) -> [f32; 4] {
        let smooth = |a: f32, b: f32| {
            let t = ((self.phase - a) / (b - a)).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let atrial = smooth(0.09, 0.23) - smooth(0.23, 0.41);
        let ventricular = smooth(0.23, 0.56) - smooth(0.60, 0.8);
        let out = smooth(0.28, 0.31) - smooth(0.58, 0.61);
        let inlet = 1. - smooth(0.20, 0.23) + smooth(0.66, 0.70);
        [
            atrial * 0.105,
            ventricular * (1. - (1. - sv / (sv + 55.)).cbrt()) * 0.72,
            out,
            inlet,
        ]
    }
}
