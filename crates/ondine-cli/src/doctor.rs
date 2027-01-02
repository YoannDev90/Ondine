//! `ondine doctor`: checks the pieces a Plasma session needs, in the order they
//! break, and says what to run when one is missing.

use crate::activate::data_dir;
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const WALLPAPER_ID: &str = "org.ondine.wallpaper";
pub const KWIN_ID: &str = "ondine-focus";

#[derive(Debug)]
pub struct Check {
    pub label: &'static str,
    pub detail: String,
    pub hint: Option<String>,
}

impl Check {
    fn ok(label: &'static str, detail: impl Into<String>) -> Self {
        Self {
            label,
            detail: detail.into(),
            hint: None,
        }
    }

    fn failed(label: &'static str, detail: impl Into<String>, hint: impl Into<String>) -> Self {
        Self {
            label,
            detail: detail.into(),
            hint: Some(hint.into()),
        }
    }

    pub fn is_ok(&self) -> bool {
        self.hint.is_none()
    }
}

/// Every directory Plasma reads wallpapers from, most specific first.
fn data_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(root) = std::env::var_os("ONDINE_WALLPAPER_ROOT") {
        dirs.push(PathBuf::from(root));
        return dirs;
    }
    if let Some(home) = std::env::var_os("XDG_DATA_HOME") {
        dirs.push(PathBuf::from(home));
    } else if let Some(home) = std::env::var_os("HOME") {
        dirs.push(PathBuf::from(home).join(".local/share"));
    }
    let system = std::env::var("XDG_DATA_DIRS")
        .unwrap_or_else(|_| "/usr/local/share:/usr/share".to_string());
    dirs.extend(
        system
            .split(':')
            .filter(|dir| !dir.is_empty())
            .map(PathBuf::from),
    );
    dirs
}

/// Every copy Plasma could load, most specific first. Plasma takes the first
/// one, so a per-user install keeps being used long after the package updated
/// the copy in /usr/share.
pub fn wallpaper_candidates() -> Vec<PathBuf> {
    data_dirs()
        .into_iter()
        .map(|dir| dir.join("plasma/wallpapers").join(WALLPAPER_ID))
        .filter(|dir| dir.is_dir())
        .collect()
}

pub fn wallpaper_dir() -> Option<PathBuf> {
    wallpaper_candidates().into_iter().next()
}

/// A wallpaper package Plasma accepts needs its metadata and its main script.
fn check_package(dir: &Path) -> Result<(), String> {
    let metadata = dir.join("metadata.json");
    let text = std::fs::read_to_string(&metadata)
        .map_err(|error| format!("{}: {error}", metadata.display()))?;
    let parsed: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| format!("{}: {error}", metadata.display()))?;
    if parsed
        .get("KPackageStructure")
        .and_then(|value| value.as_str())
        != Some("Plasma/Wallpaper")
    {
        return Err(format!(
            "{}: KPackageStructure must be Plasma/Wallpaper",
            metadata.display()
        ));
    }
    let id = parsed
        .get("KPlugin")
        .and_then(|plugin| plugin.get("Id"))
        .and_then(|value| value.as_str())
        .unwrap_or_default();
    if id != WALLPAPER_ID {
        return Err(format!(
            "{}: KPlugin.Id is `{id}`, expected `{WALLPAPER_ID}`",
            metadata.display()
        ));
    }
    let main = dir.join("contents/ui/main.qml");
    if !main.is_file() {
        return Err(format!("{} is missing", main.display()));
    }
    Ok(())
}

pub fn check_wallpaper() -> Check {
    check_wallpaper_in(&wallpaper_candidates())
}

fn check_wallpaper_in(dirs: &[PathBuf]) -> Check {
    let Some(dir) = dirs.first() else {
        return Check::failed(
            "wallpaper",
            format!(
                "{WALLPAPER_ID} not found in {}",
                data_dirs()
                    .iter()
                    .map(|dir| dir.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            "install the package: cd packaging && makepkg -si",
        );
    };
    match check_package(dir) {
        Ok(()) if dirs.len() == 1 => Check::ok("wallpaper", dir.display().to_string()),
        Ok(()) => {
            let shadowed = dirs[1..]
                .iter()
                .map(|dir| dir.display().to_string())
                .collect::<Vec<_>>()
                .join(", ");
            Check::failed(
                "wallpaper",
                format!(
                    "{} shadows {shadowed}; Plasma only reads the first one",
                    dir.display()
                ),
                format!(
                    "delete the per-user copy so updates show up: rm -rf {}",
                    dir.display()
                ),
            )
        }
        Err(message) => Check::failed(
            "wallpaper",
            message,
            "reinstall the package: cd packaging && makepkg -si",
        ),
    }
}

pub fn check_qml_module() -> Check {
    match crate::preview::import_root() {
        Some(root) => Check::ok("qml module", root.display().to_string()),
        None => Check::failed(
            "qml module",
            "org.ondine.bridge is not in any QML import path",
            "install the package, or build it: cmake -S . -B build-cpp && cmake --build build-cpp",
        ),
    }
}

/// `qsb` compiles the shader, so `ondine build` and `ondine activate` need it
/// before anything else can be missing.
pub fn check_shader_tool() -> Check {
    check_shader_tool_at(crate::build::find_qsb())
}

fn check_shader_tool_at(qsb: Option<PathBuf>) -> Check {
    match qsb {
        Some(path) => Check::ok("shader tool", path.display().to_string()),
        None => Check::failed(
            "shader tool",
            "qsb is not on PATH nor in /usr/lib/qt6/bin",
            "install qt6-shadertools, or point $QSB at the binary",
        ),
    }
}

pub fn check_kwin() -> Check {
    match crate::kwin::installed() {
        Some(path) => Check::ok("kwin script", path.display().to_string()),
        None => Check::failed(
            "kwin script",
            format!("{KWIN_ID} is not installed"),
            "ondine install-kwin, then enable \"Ondine focus\" in System Settings -> Window Management -> KWin Scripts",
        ),
    }
}

pub fn check_scene() -> Check {
    let scene = match data_dir() {
        Ok(root) => root.join("current"),
        Err(_) => {
            return Check::failed("scene", "no data directory", "ondine activate <scene.ond>")
        }
    };
    let source = scene.join("scene.ond");
    if !source.is_file() {
        return Check::failed(
            "scene",
            "nothing activated yet",
            "ondine activate scenes/swirl.ond",
        );
    }
    let target = std::fs::read_link(&scene).unwrap_or_else(|_| scene.clone());
    let detail = format!("{} -> {} (scene.ond)", scene.display(), target.display());
    Check::ok("scene", detail)
}

/// Talks to the daemon the way the wallpaper bridge does: connect and read a frame.
pub fn check_daemon() -> Check {
    let socket = crate::doctor::socket_path();
    let stream = match UnixStream::connect(&socket) {
        Ok(stream) => stream,
        Err(error) => {
            return Check::failed(
                "daemon",
                format!("{}: {error}", socket.display()),
                "systemctl --user enable --now ondined",
            );
        }
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1500)));
    let mut frame = [0u8; ondine_proto::FRAME_LEN];
    let mut stream = stream;
    match stream.read_exact(&mut frame) {
        Ok(()) => {}
        Err(error) => {
            return Check::failed(
                "daemon",
                format!(
                    "{} accepted the connection but sent no frame: {error}",
                    socket.display()
                ),
                "restart it: systemctl --user restart ondined",
            );
        }
    }
    match ondine_proto::decode_frame(&frame) {
        Some(frame) => {
            // No single channel has to move: a scene may only drive level or hue.
            let loudest = frame
                .values
                .iter()
                .fold(0.0_f32, |peak, value| peak.max(value.abs()));
            let detail = format!(
                "{} streaming, t={:.1}s, loudest channel {:.2}",
                socket.display(),
                frame.time,
                loudest
            );
            if loudest < 0.01 {
                Check::failed(
                    "daemon",
                    detail,
                    "the scene is silent: check ondine activate, then restart ondined",
                )
            } else {
                Check::ok("daemon", detail)
            }
        }
        None => Check::failed(
            "daemon",
            format!("{}: unreadable frame", socket.display()),
            "restart it: systemctl --user restart ondined",
        ),
    }
}

pub fn socket_path() -> PathBuf {
    if let Some(path) = std::env::var_os("ONDINE_SOCKET") {
        return PathBuf::from(path);
    }
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").unwrap_or_else(|| "/tmp".into());
    PathBuf::from(runtime).join("ondine.sock")
}

/// The offscreen renderer the preview and the thumbnails need. A Qt 5 `qml` on
/// PATH is the usual reason a scene cannot get a thumbnail.
pub fn check_renderer() -> Check {
    match crate::preview::find_qml() {
        Some(runner) => Check::ok(
            "renderer",
            format!("{}: {}", version(&runner), runner.display()),
        ),
        None => match crate::preview::find_qml_any() {
            Some(runner) => Check::failed(
                "renderer",
                format!("{}: {}, not Qt 6", runner.display(), version(&runner)),
                "install qt6-declarative, or set $QML to the Qt 6 runtime",
            ),
            None => Check::failed(
                "renderer",
                "no QML runtime found".to_string(),
                "install qt6-declarative (Arch: pacman -S qt6-declarative)",
            ),
        },
    }
}

fn version(runner: &Path) -> String {
    match crate::preview::qml_major(runner) {
        Some(major) => format!("Qt {major}"),
        None => "Qt version unknown".to_string(),
    }
}

pub fn run() -> Vec<Check> {
    vec![
        check_wallpaper(),
        check_qml_module(),
        check_shader_tool(),
        check_renderer(),
        check_kwin(),
        check_scene(),
        check_daemon(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_package_missing_its_main_script_is_reported() {
        let root = std::env::temp_dir().join(format!("ondine-doctor-{}", std::process::id()));
        let dir = root.join("plasma/wallpapers").join(WALLPAPER_ID);
        std::fs::create_dir_all(dir.join("contents/ui")).unwrap();
        std::fs::write(
            dir.join("metadata.json"),
            format!("{{\"KPackageStructure\":\"Plasma/Wallpaper\",\"KPlugin\":{{\"Id\":\"{WALLPAPER_ID}\"}}}}"),
        )
        .unwrap();
        assert!(check_package(&dir).is_err(), "no main.qml yet");

        std::fs::write(
            dir.join("contents/ui/main.qml"),
            "import QtQuick\nItem {}\n",
        )
        .unwrap();
        assert!(check_package(&dir).is_ok());

        std::fs::write(dir.join("metadata.json"), "{\"KPlugin\":{}}").unwrap();
        let error = check_package(&dir).expect_err("no structure");
        assert!(error.contains("KPackageStructure"), "{error}");
        let _ = std::fs::remove_dir_all(&root);
    }

    fn install_package(root: &Path) -> PathBuf {
        let dir = root.join("plasma/wallpapers").join(WALLPAPER_ID);
        std::fs::create_dir_all(dir.join("contents/ui")).unwrap();
        std::fs::write(
            dir.join("metadata.json"),
            format!("{{\"KPackageStructure\":\"Plasma/Wallpaper\",\"KPlugin\":{{\"Id\":\"{WALLPAPER_ID}\"}}}}"),
        )
        .unwrap();
        std::fs::write(
            dir.join("contents/ui/main.qml"),
            "import QtQuick\nItem {}\n",
        )
        .unwrap();
        dir
    }

    #[test]
    fn a_per_user_copy_that_shadows_the_package_is_reported() {
        let root = std::env::temp_dir().join(format!("ondine-shadow-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let user = install_package(&root.join("user"));
        let system = install_package(&root.join("system"));

        let alone = check_wallpaper_in(std::slice::from_ref(&system));
        assert!(alone.is_ok(), "{alone:?}");

        let shadowed = check_wallpaper_in(&[user.clone(), system.clone()]);
        assert!(!shadowed.is_ok(), "a shadowed package is worth a warning");
        assert!(shadowed.detail.contains("shadows"), "{shadowed:?}");
        assert!(
            shadowed.detail.contains(&system.display().to_string()),
            "the detail names what is hidden: {shadowed:?}"
        );
        assert!(
            shadowed
                .hint
                .as_deref()
                .unwrap_or_default()
                .contains("rm -rf"),
            "{shadowed:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_missing_shader_tool_names_the_package_that_ships_it() {
        let check = check_shader_tool_at(None);
        assert!(!check.is_ok(), "no qsb is a failure");
        let hint = check.hint.unwrap_or_default();
        assert!(hint.contains("qt6-shadertools"), "{hint}");

        let found = check_shader_tool_at(Some(PathBuf::from("/usr/lib/qt6/bin/qsb")));
        assert!(found.is_ok(), "{found:?}");
    }
}
