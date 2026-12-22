//! Settings. Portable mode keeps them in `imgv-data/` beside the program when a file named
//! `portable` (or `imgv.portable`) lies beside it, or with `--portable`.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    Light,
    Dark,
    System,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Wheel {
    Zoom,
    Navigate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SmallMedia {
    ActualSize,
    Fit,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub theme: Theme,
    pub confirm_delete: bool,
    pub wheel: Wheel,
    pub small_media: SmallMedia,
    pub filmstrip: bool,
    pub slideshow_transitions: bool,
    pub slideshow_loop: bool,
    pub favourites: Vec<String>,
    pub jpeg_quality: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: Theme::System,
            confirm_delete: true,
            wheel: Wheel::Zoom,
            small_media: SmallMedia::ActualSize,
            filmstrip: false,
            slideshow_transitions: true,
            slideshow_loop: true,
            favourites: vec![],
            jpeg_quality: 90,
        }
    }
}

static PORTABLE_FLAG: OnceLock<bool> = OnceLock::new();

pub fn set_portable_flag(on: bool) {
    let _ = PORTABLE_FLAG.set(on);
}

pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn is_portable() -> bool {
    *PORTABLE_FLAG.get().unwrap_or(&false)
        || exe_dir().join("portable").exists()
        || exe_dir().join("imgv.portable").exists()
}

pub fn data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("IMGV_DATA") {
        return PathBuf::from(d);
    }
    if is_portable() {
        return exe_dir().join("imgv-data");
    }
    let home = || {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    };
    if cfg!(windows) {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(home)
            .join("IMGV")
    } else if cfg!(target_os = "macos") {
        home().join("Library/Application Support/IMGV")
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home().join(".config"))
            .join("imgv")
    }
}

fn file() -> PathBuf {
    data_dir().join("settings.json")
}

impl Settings {
    pub fn load() -> Settings {
        std::fs::read_to_string(file())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    /// Write to a temp file then move it, so a crash never leaves half a file.
    pub fn save(&self) -> Result<(), String> {
        let f = file();
        std::fs::create_dir_all(f.parent().unwrap()).map_err(|e| e.to_string())?;
        let tmp = f.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self).unwrap())
            .map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &f).map_err(|e| e.to_string())
    }

    pub fn is_favourite(&self, p: &std::path::Path) -> bool {
        self.favourites.iter().any(|f| std::path::Path::new(f) == p)
    }

    pub fn toggle_favourite(&mut self, p: &std::path::Path) {
        let s = p.display().to_string();
        if let Some(i) = self.favourites.iter().position(|f| *f == s) {
            self.favourites.remove(i);
        } else {
            self.favourites.push(s);
        }
    }
}
