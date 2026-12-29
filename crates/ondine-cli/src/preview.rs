use crate::build::{build_scene, BuildError};
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Renders a scene offscreen into numbered PNG frames and, optionally, an MP4.
pub struct PreviewReport {
    pub frames_written: u32,
    pub first_png: PathBuf,
    pub mp4: Option<PathBuf>,
}

#[derive(Debug)]
pub enum PreviewError {
    Build(BuildError),
    QmlMissing,
    QmlTooOld { path: PathBuf, version: Option<u32> },
    ImportRootMissing,
    InvalidRequest(String),
    Failed { status: i32, stderr: String },
    NoFrames(PathBuf),
    Ffmpeg(String),
    Io(std::io::Error),
}

impl fmt::Display for PreviewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PreviewError::Build(error) => write!(f, "{error}"),
            PreviewError::QmlMissing => write!(
                f,
                "qml not found: install qt6-declarative (Arch: pacman -S qt6-declarative) or set $QML"
            ),
            PreviewError::QmlTooOld { path, version } => write!(
                f,
                "the QML runtime at {} is Qt {}, and the preview needs Qt 6: install \
                 qt6-declarative, or set $QML to the Qt 6 runtime",
                path.display(),
                version
                    .map(|major| major.to_string())
                    .unwrap_or_else(|| "5".to_string())
            ),
            PreviewError::ImportRootMissing => write!(
                f,
                "the org.ondine.bridge QML module was not found: build it with cmake, \
                 install it, or set $ONDINE_QML_IMPORT_ROOT"
            ),
            PreviewError::InvalidRequest(message) => write!(f, "{message}"),
            PreviewError::Failed { status, stderr } => {
                write!(f, "offscreen render failed with status {status}: {stderr}")
            }
            PreviewError::NoFrames(directory) => {
                write!(f, "the renderer wrote no frames to {}", directory.display())
            }
            PreviewError::Ffmpeg(message) => write!(f, "ffmpeg failed: {message}"),
            PreviewError::Io(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for PreviewError {}

impl From<std::io::Error> for PreviewError {
    fn from(error: std::io::Error) -> Self {
        PreviewError::Io(error)
    }
}

impl From<BuildError> for PreviewError {
    fn from(error: BuildError) -> Self {
        PreviewError::Build(error)
    }
}

const PREVIEW_TEMPLATE: &str = include_str!("../../../qml/preview/preview.qml");
const MAX_FRAMES: u32 = 999;

/// The Qt major version a runner reports. `--version` is the cheap probe; a
/// runner that does not answer it is treated as usable, and a wrong guess is
/// caught again when the render fails.
pub fn qml_major(runner: &Path) -> Option<u32> {
    let output = Command::new(runner).arg("--version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = format!(
        "{} {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    text.split_whitespace().find_map(|word| {
        let major = word.split('.').next()?.trim_start_matches('v');
        major
            .parse::<u32>()
            .ok()
            .filter(|major| (2..=9).contains(major))
    })
}

/// The first candidate that is not Qt 5. Both are usually installed: `qml` on
/// PATH is the Qt 5 one on Arch and Debian, and it rejects the versionless
/// imports a Qt 6 scene needs ("Library import requires a version").
pub fn choose_qml(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates
        .iter()
        .find(|candidate| matches!(qml_major(candidate), None | Some(6..)))
        .cloned()
}

/// Runners in the order they are trusted: Qt 6 names first, the generic `qml`
/// last, because on a machine with both toolkits it is the old one.
fn qml_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    fn on_path(candidates: &mut Vec<PathBuf>, name: &str) {
        if let Some(paths) = std::env::var_os("PATH") {
            for dir in std::env::split_paths(&paths) {
                candidates.push(dir.join(name));
            }
        }
    }
    on_path(&mut candidates, "qml6");
    candidates.extend([
        PathBuf::from("/usr/lib/qt6/bin/qml"),
        PathBuf::from("/usr/bin/qml6"),
    ]);
    // `qml` is not shipped by every distribution, so the runner built from
    // `tools/qmlrun` is accepted too.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("qmlrun"));
        }
    }
    if let Some(root) = repo_root() {
        candidates.push(root.join("build-cpp/bin/qmlrun"));
    }
    on_path(&mut candidates, "qml");
    candidates.extend([
        PathBuf::from("/usr/bin/qml"),
        PathBuf::from("/usr/lib/qt5/bin/qml"),
    ]);
    candidates
}

pub fn find_qml() -> Option<PathBuf> {
    // `$QML` wins as it is: a user who points at a specific runtime is not
    // second-guessed, and a stale value must not hide a working runner.
    if let Some(value) = std::env::var_os("QML") {
        let candidate = PathBuf::from(value);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    let existing: Vec<PathBuf> = qml_candidates()
        .into_iter()
        .filter(|candidate| candidate.is_file())
        .collect();
    choose_qml(&existing)
}

/// Any runner, Qt 5 included: the error message needs to name what was found.
pub fn find_qml_any() -> Option<PathBuf> {
    if let Some(value) = std::env::var_os("QML") {
        let candidate = PathBuf::from(value);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    qml_candidates()
        .into_iter()
        .find(|candidate| candidate.is_file())
}

/// The repository root when the binary runs from a cargo target directory,
/// so development builds find `build-cpp/` without baking a path in.
pub fn repo_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let mut dir = exe.parent()?;
    // Test binaries live in target/<profile>/deps, so walk up to the workspace.
    loop {
        if dir.join("Cargo.toml").is_file() && dir.join("crates").is_dir() {
            return Some(dir.to_path_buf());
        }
        dir = dir.parent()?;
    }
}

/// Directory that contains `org/ondine/bridge/qmldir`.
pub fn import_root() -> Option<PathBuf> {
    let candidates = std::env::var_os("ONDINE_QML_IMPORT_ROOT")
        .map(PathBuf::from)
        .into_iter()
        .chain(repo_root().map(|root| root.join("build-cpp/src/plugin")))
        .chain([
            PathBuf::from("/usr/lib/x86_64-linux-gnu/qt6/qml"),
            PathBuf::from("/usr/lib/qt6/qml"),
            PathBuf::from("/usr/lib64/qt6/qml"),
        ]);
    candidates
        .into_iter()
        .map(|root| root.canonicalize().unwrap_or(root))
        .find(|root| root.join("org/ondine/bridge/qmldir").is_file())
}

fn xvfb() -> Option<PathBuf> {
    if let Some(value) = std::env::var_os("XVFB_RUN") {
        let candidate = PathBuf::from(value);
        return candidate.is_file().then_some(candidate);
    }
    let paths = std::env::var_os("PATH")?;
    std::env::split_paths(&paths)
        .map(|dir| dir.join("xvfb-run"))
        .find(|candidate| candidate.is_file())
}

pub fn run_preview(
    scene: &Path,
    out_dir: &Path,
    frames: u32,
    fps: u32,
    size: (u32, u32),
    to_mp4: bool,
) -> Result<PreviewReport, PreviewError> {
    if frames == 0 {
        return Err(PreviewError::InvalidRequest(
            "at least one frame is required".to_string(),
        ));
    }
    if frames > MAX_FRAMES {
        return Err(PreviewError::InvalidRequest(format!(
            "at most {MAX_FRAMES} frames can be rendered (frame names use three digits)"
        )));
    }
    if fps == 0 {
        return Err(PreviewError::InvalidRequest(
            "fps must be at least 1".to_string(),
        ));
    }
    if size.0 < 16 || size.1 < 16 {
        return Err(PreviewError::InvalidRequest(format!(
            "size {}x{} is too small, use at least 16x16",
            size.0, size.1
        )));
    }

    let qml = match find_qml() {
        Some(qml) => qml,
        None => {
            return Err(match find_qml_any() {
                Some(path) => PreviewError::QmlTooOld {
                    version: qml_major(&path),
                    path,
                },
                None => PreviewError::QmlMissing,
            })
        }
    };
    let root = import_root().ok_or(PreviewError::ImportRootMissing)?;

    // The scene directory is handed to QML as a `file://` URL, so it must be
    // absolute before it is substituted.
    let out_dir = absolute(out_dir)?;
    let build_dir = out_dir.join("build");
    build_scene(scene, &build_dir, 0)?;
    remove_stale_frames(&out_dir)?;

    let rendered = out_dir.join("preview.qml");
    let source = PREVIEW_TEMPLATE
        .replace("__SCENE_DIR__", &build_dir.display().to_string())
        .replace("__OUT_DIR__", &out_dir.display().to_string())
        .replace("__FRAMES__", &frames.to_string())
        .replace("__FPS__", &fps.to_string())
        .replace("__WIDTH__", &size.0.to_string())
        .replace("__HEIGHT__", &size.1.to_string());
    std::fs::write(&rendered, source)?;

    let mut command = match xvfb() {
        Some(xvfb) => {
            let mut command = Command::new(xvfb);
            command.arg("-a").arg(&qml);
            command
        }
        None => Command::new(&qml),
    };
    let output = command.arg("-I").arg(&root).arg(&rendered).output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        // Qt 5 says exactly this about a versionless import, and the version
        // probe may have missed an unusual runner: name the real problem.
        if stderr.contains("requires a version") {
            return Err(PreviewError::QmlTooOld {
                version: qml_major(&qml),
                path: qml.clone(),
            });
        }
        return Err(PreviewError::Failed {
            status: output.status.code().unwrap_or(-1),
            stderr,
        });
    }

    let written = count_frames(&out_dir)?;
    if written != frames {
        return Err(PreviewError::NoFrames(out_dir));
    }

    let first_png = out_dir.join("frame-000.png");
    let mp4 = if to_mp4 {
        Some(encode_mp4(&out_dir, fps)?)
    } else {
        None
    };

    Ok(PreviewReport {
        frames_written: written,
        first_png,
        mp4,
    })
}

fn absolute(path: &Path) -> Result<PathBuf, std::io::Error> {
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    std::fs::create_dir_all(&joined)?;
    joined.canonicalize()
}

fn frame_path(out_dir: &Path, index: u32) -> PathBuf {
    out_dir.join(format!("frame-{index:03}.png"))
}

fn remove_stale_frames(out_dir: &Path) -> Result<(), std::io::Error> {
    let Ok(entries) = std::fs::read_dir(out_dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("frame-") && name.ends_with(".png") {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    Ok(())
}

fn count_frames(out_dir: &Path) -> Result<u32, std::io::Error> {
    let mut count = 0;
    while frame_path(out_dir, count).is_file() {
        count += 1;
    }
    Ok(count)
}

fn encode_mp4(out_dir: &Path, fps: u32) -> Result<PathBuf, PreviewError> {
    let output = out_dir.join("preview.mp4");
    let pattern = out_dir.join("frame-%03d.png");
    let result = Command::new("ffmpeg")
        .arg("-y")
        .arg("-loglevel")
        .arg("error")
        .arg("-framerate")
        .arg(fps.to_string())
        .arg("-i")
        .arg(&pattern)
        .arg("-pix_fmt")
        .arg("yuv420p")
        .arg("-movflags")
        .arg("+faststart")
        .arg(&output)
        .output();

    match result {
        Ok(output) if output.status.success() => Ok(output_path(&output, out_dir)),
        Ok(output) => Err(PreviewError::Ffmpeg(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Err(PreviewError::Ffmpeg(
            "ffmpeg not found: install it (Arch: pacman -S ffmpeg)".to_string(),
        )),
        Err(error) => Err(PreviewError::Io(error)),
    }
}

fn output_path(_output: &std::process::Output, out_dir: &Path) -> PathBuf {
    out_dir.join("preview.mp4")
}
