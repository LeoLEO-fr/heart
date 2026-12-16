//! EXPERIMENT E-04 tests: selectable ECG leads (headless, no Vulkan).
//! Lead II must stay bit-identical to the legacy trace (backward compatibility);
//! the derived leads satisfy the educational invariants below.

use simulation::{History, Lead, Sim, ecg, ecg_lead};

#[test]
fn lead_ii_is_bit_identical_to_legacy_trace() {
    for i in 0..4000 {
        let phase = i as f32 / 4000.;
        assert_eq!(
            ecg_lead(Lead::II, phase).to_bits(),
            ecg(phase).to_bits(),
            "phase {phase}"
        );
    }
}

#[test]
fn einthoven_i_plus_iii_equals_ii() {
    for i in 0..4000 {
        let phase = i as f32 / 4000.;
        let sum = ecg_lead(Lead::I, phase) + ecg_lead(Lead::III, phase);
        assert!(
            (sum - ecg_lead(Lead::II, phase)).abs() < 1e-6,
            "phase {phase}: I + III != II"
        );
    }
}

#[test]
fn all_leads_share_the_r_peak_center() {
    // The R component (center 0.234) dominates every lead's QRS complex.
    for lead in Lead::ALL {
        let mut best = 0usize;
        let mut best_val = f32::MIN;
        for i in 0..4000 {
            let phase = i as f32 / 4000.;
            let v = ecg_lead(lead, phase);
            if v > best_val {
                best_val = v;
                best = i;
            }
        }
        let peak = best as f32 / 4000.;
        assert!(
            (peak - 0.234).abs() < 0.02,
            "{lead:?}: R peak at {peak}, expected ~0.234"
        );
    }
}

#[test]
fn leads_are_distinct_waveforms() {
    let phase = 0.234;
    let ii = ecg_lead(Lead::II, phase);
    assert!((ecg_lead(Lead::I, phase) - ii).abs() > 0.1);
    assert!((ecg_lead(Lead::III, phase) - ii).abs() > 0.1);
    assert!((ecg_lead(Lead::V1, phase) - ii).abs() > 0.1);
}

#[test]
fn amplitudes_stay_bounded() {
    for lead in Lead::ALL {
        for i in 0..4000 {
            let v = ecg_lead(lead, i as f32 / 4000.);
            assert!(v.abs() <= 1.5, "{lead:?} unbounded at phase {i}");
        }
    }
}

#[test]
fn history_default_is_lead_two() {
    let a = History::new(72.);
    let b = History::new_with(Lead::II, 72.);
    assert_eq!(a.samples, b.samples); // bit-identical fill
}

#[test]
fn history_per_lead_differs() {
    let ii = History::new_with(Lead::II, 72.);
    let v1 = History::new_with(Lead::V1, 72.);
    assert_ne!(ii.samples, v1.samples);
}

#[test]
fn history_advance_is_deterministic_per_lead() {
    let mut a = History::new_with(Lead::V1, 72.);
    let mut b = History::new_with(Lead::V1, 72.);
    for _ in 0..50 {
        a.advance(0.1, 72., 1. / 60., Lead::V1);
        b.advance(0.1, 72., 1. / 60., Lead::V1);
    }
    assert_eq!(a.samples, b.samples);
}

#[test]
fn sim_default_lead_and_tick() {
    let mut sim = Sim::default();
    assert_eq!(sim.ecg_lead, Lead::II);
    let flow = sim.tick(1. / 60.);
    assert!(flow.iter().all(|f| f.is_finite()));
    sim.ecg_lead = Lead::V1;
    let flow2 = sim.tick(1. / 60.);
    assert!(flow2.iter().all(|f| f.is_finite()));
}
