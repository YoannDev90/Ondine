use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const SOURCE_COPY: &str = "scene.ond";

pub const MIN_RATE_HZ: f64 = 1.0;
pub const MAX_RATE_HZ: f64 = 90.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub socket_path: PathBuf,
    pub http_port: u16,
    pub rate_hz: f64,
    pub spin_hz: f64,
    pub scene_path: Option<PathBuf>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            socket_path: default_socket_path(),
            http_port: 7676,
            rate_hz: 30.0,
            spin_hz: 0.05,
            scene_path: None,
        }
    }
}

impl Config {
    /// Missing or unreadable files fall back to defaults so the daemon
    /// always starts; the caller logs the difference.
    pub fn load(path: &Path) -> Self {
        let mut config = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Config>(&text).ok())
            .unwrap_or_default();
        config.normalise();
        config
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(self).expect("config serialises");
        std::fs::write(path, text)
    }

    pub fn normalise(&mut self) {
        self.rate_hz = self.rate_hz.clamp(MIN_RATE_HZ, MAX_RATE_HZ);
    }

    pub fn interval(&self) -> std::time::Duration {
        std::time::Duration::from_secs_f64(1.0 / self.rate_hz)
    }
}

pub fn default_socket_path() -> PathBuf {
    let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    runtime_dir.join("ondine.sock")
}

pub fn default_config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    base.join("ondine/config.json")
}

/// The scene `ondine activate` published, which the daemon runs when no
/// config or `--scene` says otherwise. Mirrors the CLI's data dir rules.
pub fn activated_scene() -> Option<PathBuf> {
    let data = if let Some(value) = std::env::var_os("ONDINE_DATA_DIR") {
        PathBuf::from(value)
    } else if let Some(value) = std::env::var_os("XDG_DATA_HOME") {
        PathBuf::from(value).join("ondine")
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join(".local/share/ondine")
    };
    let path = data.join("current").join(SOURCE_COPY);
    path.is_file().then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activated_scene_follows_the_data_dir() {
        let root = std::env::temp_dir().join(format!("ondined-scene-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("current")).unwrap();
        std::env::set_var("ONDINE_DATA_DIR", &root);
        assert_eq!(activated_scene(), None, "nothing activated yet");

        std::fs::write(root.join("current").join(SOURCE_COPY), "scene \"x\" { }").unwrap();
        assert_eq!(
            activated_scene(),
            Some(root.join("current").join(SOURCE_COPY))
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
