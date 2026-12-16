pub mod blood;
mod ecg;
mod heart;
pub mod parallel;
pub use blood::Cell;
pub use ecg::*;
pub use heart::*;

#[derive(Clone, Copy)]
pub struct Params {
    pub hr: f32,
    pub sv: f32,
    pub diameter: f32,
    pub speed: f32,
    pub systolic_ref: f32,
    pub diastolic_ref: f32,
}
impl Default for Params {
    fn default() -> Self {
        Self {
            hr: 72.,
            sv: 70.,
            diameter: 1.,
            speed: 1.,
            systolic_ref: 120.,
            diastolic_ref: 80.,
        }
    }
}
impl Params {
    pub fn output(self) -> f32 {
        self.hr * self.sv / 1000.
    }
    pub fn velocity(self) -> f32 {
        self.output() * 1000. / 60. / (std::f32::consts::PI * (1.18 * self.diameter).powi(2))
    }
    pub fn pressure(self) -> (f32, f32) {
        // Reference resistance split between fixed and adjustable vessels.
        let resistance = 0.85 + 0.15 / self.diameter.powi(4);
        let mean =
            (self.systolic_ref + 2. * self.diastolic_ref) / 3. * self.output() / 5.04 * resistance;
        let pp = (self.systolic_ref - self.diastolic_ref) * self.sv / 70.;
        (mean + 2. * pp / 3., mean - pp / 3.)
    }
}
pub struct Sim {
    pub params: Params,
    pub beat: Beat,
    pub history: History,
    /// EXPERIMENT E-04: selectable ECG lead (default II = legacy trace).
    pub ecg_lead: Lead,
    pub paused: bool,
    travel: f64,
    steady: f64,
}
impl Default for Sim {
    fn default() -> Self {
        let params = Params::default();
        Self {
            params,
            beat: Beat { phase: 0. },
            history: History::new(params.hr),
            ecg_lead: Lead::default(),
            paused: false,
            travel: 0.,
            steady: 0.,
        }
    }
}
impl Sim {
    pub fn microscopic_distance(&self, p: &anatomy::Part) -> f64 {
        let (speed, transmission) = blood::profile(p);
        (self.steady + f64::from(transmission) * (self.travel - self.steady)) * f64::from(speed)
            / 29.
    }
    pub fn tick(&mut self, elapsed: f32) -> [f32; 4] {
        let p = self.params;
        let dt = if self.paused {
            0.
        } else {
            elapsed.min(0.1) * p.speed
        };
        self.history
            .advance(self.beat.phase, p.hr, dt, self.ecg_lead);
        self.beat.phase = (self.beat.phase + dt * p.hr / 60.).fract();
        let [_, _, out, inlet] = self.beat.motion(p.sv);
        let press = p.pressure();
        let amplitude = ((press.0 - press.1) / (press.0 + 2. * press.1) * 3.).clamp(0., 0.9);
        let pulse = 1. + amplitude * (out / 0.30 - 1.);
        let travel = dt * p.output() / 5.04 / p.diameter.powi(2);
        self.travel += f64::from(travel) * f64::from(pulse) * 4.;
        self.steady += f64::from(travel) * 4.;
        tracing::trace!(
            dt,
            phase = self.beat.phase,
            travel,
            pulse,
            paused = self.paused,
            "sim tick"
        );
        [travel, pulse, out / 0.30, inlet / 0.535]
    }
}

#[test]
fn subframe_motion_survives_long_sessions() {
    let a = anatomy::Atlas::build();
    let p = &a.parts[anatomy::AORTA];
    let mut long = Sim {
        travel: 1e8,
        steady: 1e8,
        ..Sim::default()
    };
    let mut fresh = Sim::default();
    let start = long.microscopic_distance(p);
    long.tick(1. / 60.);
    fresh.tick(1. / 60.);
    assert!((long.microscopic_distance(p) - start - fresh.microscopic_distance(p)).abs() < 1e-7);
    long.paused = true;
    let frozen = long.microscopic_distance(p);
    long.tick(0.1);
    assert_eq!(long.microscopic_distance(p), frozen);
}
