use crate::preferences;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Realism {
    Low,
    Medium,
    High,
}
impl Realism {
    pub const ALL: [Self; 3] = [Self::Low, Self::Medium, Self::High];
    pub fn name(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
        }
    }
    fn choose(saved: &str, software: bool, threads: usize) -> Self {
        Self::ALL
            .into_iter()
            .find(|l| l.name() == saved.trim())
            .unwrap_or(if software || threads <= 2 {
                Self::Low
            } else if threads <= 4 {
                Self::Medium
            } else {
                Self::High
            })
    }
    pub fn load(software: bool) -> Self {
        let saved = preferences::load("realism");
        // Avoid decoding both full-resolution maps and dense geometry on first launch.
        if cfg!(target_arch = "wasm32") {
            // Start with the embedded textured mesh. High downloads extra geometry.
            return Self::ALL
                .into_iter()
                .find(|level| level.name() == saved.trim())
                .unwrap_or(Self::Medium);
        }
        if cfg!(target_os = "ios") && saved.is_empty() && !software {
            return Self::Medium;
        }
        Self::choose(
            &saved,
            software,
            std::thread::available_parallelism().map_or(4, usize::from),
        )
    }
    pub fn save(self) -> std::io::Result<()> {
        preferences::save("realism", self.name())
    }
}

#[test]
fn startup_level() {
    use Realism::*;
    assert_eq!(Realism::choose("", true, 16), Low);
    assert_eq!(Realism::choose("", false, 2), Low);
    assert_eq!(Realism::choose("", false, 4), Medium);
    assert_eq!(Realism::choose("invalid", false, 8), High);
    for level in Realism::ALL {
        assert_eq!(Realism::choose(level.name(), true, 1), level);
    }
}

#[test]
fn saved_quality_overrides_hardware_default() {
    Realism::High.save().unwrap();
    assert_eq!(Realism::load(true), Realism::High);
    Realism::Low.save().unwrap();
    assert_eq!(Realism::load(false), Realism::Low);
}
