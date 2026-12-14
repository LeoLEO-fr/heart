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
    remainder: f64,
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
    /// Sample forward within this tick. The carried fraction is measured in
    /// samples, and the starting phase already includes all previous rates.
    pub fn advance(&mut self, start_phase: f32, hr: f32, dt: f32) {
        let total = self.remainder + f64::from(dt * HZ);
        let cycles_per_sample = f64::from(hr) / f64::from(60. * HZ);
        for i in 1..=total.floor() as usize {
            let phase = f64::from(start_phase) + (i as f64 - self.remainder) * cycles_per_sample;
            self.samples.pop_front();
            self.samples.push_back(ecg(phase.fract() as f32));
        }
        self.remainder = total.fract();
    }
}
