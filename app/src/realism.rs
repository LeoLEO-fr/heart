use std::{env, fs, path::PathBuf};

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
    fn path() -> Option<PathBuf> {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
            .map(|p| p.join("pulse-atlas/realism"))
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
        let saved = Self::path()
            .and_then(|p| fs::read_to_string(p).ok())
            .unwrap_or_default();
        Self::choose(
            &saved,
            software,
            std::thread::available_parallelism().map_or(4, usize::from),
        )
    }
    pub fn save(self) -> std::io::Result<()> {
        let p = Self::path().ok_or_else(|| std::io::Error::other("Missing config directory"))?;
        fs::create_dir_all(p.parent().unwrap())?;
        fs::write(p, self.name())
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
