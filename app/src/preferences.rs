use std::io;
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
use std::{env, fs, path::PathBuf};

#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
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

#[cfg(target_arch = "wasm32")]
fn storage() -> io::Result<web_sys::Storage> {
    web_sys::window()
        .and_then(|window| window.local_storage().ok().flatten())
        .ok_or_else(|| io::Error::other("Browser storage unavailable"))
}

pub fn load(key: &str) -> String {
    #[cfg(target_arch = "wasm32")]
    {
        storage()
            .ok()
            .and_then(|s| s.get_item(&format!("pulse-atlas.{key}")).ok().flatten())
            .unwrap_or_default()
    }
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    {
        directory()
            .and_then(|dir| fs::read_to_string(dir.join(key)))
            .unwrap_or_default()
    }
    // Android has no HOME/APPDATA/XDG_CONFIG_HOME; persistence is a silent
    // no-op for the debug APK (app-data-dir JNI is a follow-up phase).
    #[cfg(target_os = "android")]
    {
        let _ = key;
        String::new()
    }
}

pub fn save(key: &str, value: &str) -> io::Result<()> {
    #[cfg(target_arch = "wasm32")]
    {
        storage()?
            .set_item(&format!("pulse-atlas.{key}"), value)
            .map_err(|_| io::Error::other("Browser storage write failed"))
    }
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    {
        let dir = directory()?;
        fs::create_dir_all(&dir)?;
        fs::write(dir.join(key), value)
    }
    // Silent no-op on Android (see load()); the UI still reports success.
    #[cfg(target_os = "android")]
    {
        let _ = (key, value);
        Ok(())
    }
}
