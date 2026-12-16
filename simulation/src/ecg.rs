use std::collections::VecDeque;

pub const HZ: f32 = 250.;
pub const HISTORY: usize = 8 * HZ as usize;

/// EXPERIMENT E-04 (experiment/creative-evolution): selectable ECG leads.
/// Lead II keeps the legacy dimensionless trace EXACTLY (bit-identical
/// arithmetic order), so default UI behavior is unchanged; leads I / III / V1
/// are creative educational derivations over the same five Gaussian
/// components. Non-diagnostic (the UI caption says so).
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Lead {
    #[default]
    II,
    I,
    III,
    V1,
}

impl Lead {
    pub const ALL: [Lead; 4] = [Lead::II, Lead::I, Lead::III, Lead::V1];

    pub fn name(self) -> &'static str {
        match self {
            Lead::II => "II",
            Lead::I => "I",
            Lead::III => "III",
            Lead::V1 => "V1",
        }
    }
}

fn wave(phase: f32, center: f32, width: f32) -> f32 {
    (-0.5 * ((phase - center) / width).powi(2)).exp()
}

// The five educational components of the legacy trace, shared by every lead:
// P atrial depolarization, Q, R, S (QRS complex), T ventricular repolarization.
const COMPONENTS: [(f32, f32); 5] = [
    (0.083, 0.024), // P
    (0.208, 0.009), // Q
    (0.234, 0.009), // R
    (0.26, 0.012),  // S
    (0.512, 0.054), // T
];

/// Per-lead coefficients over (P, Q, R, S, T).
/// Lead II = the legacy trace. Lead I = Einthoven II - III (exact by
/// construction). Lead III and V1 are creative educational choices.
fn coefficients(lead: Lead) -> [f32; 5] {
    match lead {
        Lead::II => [0.145, -0.165, 1.04, -0.31, 0.29],
        Lead::III => [0.05, -0.10, 0.60, -0.18, 0.12],
        Lead::I => [0.095, -0.065, 0.44, -0.13, 0.17],
        Lead::V1 => [0.08, -0.05, 0.35, -0.55, 0.10],
    }
}

/// Evaluate the ECG trace for a selectable lead. Positions are fractions of a
/// beat; amplitude is normalized (educational approximation, non-diagnostic).
pub fn ecg_lead(lead: Lead, phase: f32) -> f32 {
    let c = coefficients(lead);
    let mut acc = 0.;
    for i in 0..COMPONENTS.len() {
        acc += c[i] * wave(phase, COMPONENTS[i].0, COMPONENTS[i].1);
    }
    acc
}

/// Legacy entry point - Lead II, bit-identical to the pre-experiment trace.
pub fn ecg(phase: f32) -> f32 {
    ecg_lead(Lead::II, phase)
}

pub struct History {
    pub samples: VecDeque<f32>,
    remainder: f64,
}

impl History {
    pub fn new(hr: f32) -> Self {
        Self::new_with(Lead::II, hr)
    }

    /// EXPERIMENT E-04: fill the ring buffer for a selectable lead.
    pub fn new_with(lead: Lead, hr: f32) -> Self {
        let samples = (0..HISTORY)
            .map(|i| {
                ecg_lead(
                    lead,
                    ((i as f32 - HISTORY as f32 + 1.) * hr / (60. * HZ)).rem_euclid(1.),
                )
            })
            .collect();
        Self {
            samples,
            remainder: 0.,
        }
    }

    /// Sample forward within this tick. The carried fraction is measured in
    /// samples, and the starting phase already includes all previous rates.
    /// EXPERIMENT E-04: the lead parameter selects the waveform family.
    pub fn advance(&mut self, start_phase: f32, hr: f32, dt: f32, lead: Lead) {
        let total = self.remainder + f64::from(dt * HZ);
        let cycles_per_sample = f64::from(hr) / f64::from(60. * HZ);
        for i in 1..=total.floor() as usize {
            let phase = f64::from(start_phase) + (i as f64 - self.remainder) * cycles_per_sample;
            self.samples.pop_front();
            self.samples.push_back(ecg_lead(lead, phase.fract() as f32));
        }
        self.remainder = total.fract();
    }
}
