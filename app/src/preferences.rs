use std::{env, fs, io, path::PathBuf};

fn directory() -> io::Result<PathBuf> {
    if cfg!(test) {
        return Ok(env::temp_dir().join(format!("pulse-atlas-test-{}", std::process::id())));
    }
    let home = || env::var_os("HOME").map(PathBuf::from);
    let root = if cfg!(target_vendor = "apple") {
        home().map(|p| p.join("Library/Application Support"))
    } else if cfg!(windows) {
        env::var_os("APPDATA").map(PathBuf::from)
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| home().map(|p| p.join(".config")))
    };
    root.map(|p| p.join("pulse-atlas"))
        .ok_or_else(|| io::Error::other("Missing config directory"))
}

pub fn load(key: &str) -> String {
    directory()
        .and_then(|dir| fs::read_to_string(dir.join(key)))
        .unwrap_or_default()
}

pub fn save(key: &str, value: &str) -> io::Result<()> {
    let dir = directory()?;
    fs::create_dir_all(&dir)?;
    fs::write(dir.join(key), value)
}
