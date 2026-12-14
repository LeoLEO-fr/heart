use std::collections::VecDeque;
pub const HZ: f32 = 250.;
pub const HISTORY: usize = 8 * HZ as usize;

// Dimensionless lead-II-like trace. Positions are fractions of a beat.
pub fn ecg(phase: f32) -> f32 {
    let wave = |center: f32, width: f32| (-0.5 * ((phase - center) / width).powi(2)).exp();
    0.145 * wave(0.083, 0.024) - 0.165 * wave(0.208, 0.009) + 1.04 * wave(0.234, 0.009)
        - 0.31 * wave(0.26, 0.012)
        + 0.29 * wave(0.512, 0.054)
}
pub struct History {
    pub samples: VecDeque<f32>,
    remainder: f32,
}
impl History {
    pub fn new(hr: f32) -> Self {
        let samples = (0..HISTORY)
            .map(|i| ecg(((i as f32 - HISTORY as f32 + 1.) * hr / (60. * HZ)).rem_euclid(1.)))
            .collect();
        Self {
            samples,
            remainder: 0.,
        }
    }
    pub fn advance(&mut self, phase: f32, hr: f32, dt: f32) {
        self.remainder += dt;
        while self.remainder >= 1. / HZ {
            self.remainder -= 1. / HZ;
            self.samples.pop_front();
            self.samples
                .push_back(ecg((phase - self.remainder * hr / 60.).rem_euclid(1.)));
        }
    }
}
