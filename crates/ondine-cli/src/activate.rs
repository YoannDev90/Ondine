use crate::build::{build_scene, BuildError};
use std::fmt;
use std::path::{Path, PathBuf};

pub const CURRENT_LINK: &str = "current";

/// Copy of the activated source, read by `ondined`.
pub const SOURCE_COPY: &str = "scene.ond";

#[derive(Debug)]
pub struct Activation {
    pub scene_dir: PathBuf,
    pub build_dir: PathBuf,
    pub link: PathBuf,
    pub generation: u32,
}

#[derive(Debug)]
pub enum ActivateError {
    Build(BuildError),
    Io(std::io::Error),
    InvalidName(String),
    UnknownName { name: String, looked: Vec<PathBuf> },
}

impl fmt::Display for ActivateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ActivateError::Build(error) => write!(f, "{error}"),
            ActivateError::Io(error) => write!(f, "{error}"),
            ActivateError::InvalidName(name) => write!(
                f,
                "`{name}` is not a usable scene name: use letters, digits and dashes"
            ),
            ActivateError::UnknownName { name, looked } => {
                let dirs = looked
                    .iter()
                    .map(|dir| dir.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(
                    f,
                    "no scene named `{name}` (looked in {dirs}); `ondine scenes` lists the installed ones"
                )
            }
        }
    }
}

impl std::error::Error for ActivateError {}

impl From<std::io::Error> for ActivateError {
    fn from(error: std::io::Error) -> Self {
        ActivateError::Io(error)
    }
}

impl From<BuildError> for ActivateError {
    fn from(error: BuildError) -> Self {
        ActivateError::Build(error)
    }
}

/// `$ONDINE_DATA_DIR`, else `$XDG_DATA_HOME/ondine`, else `~/.local/share/ondine`.
pub fn data_dir() -> Result<PathBuf, ActivateError> {
    if let Some(value) = std::env::var_os("ONDINE_DATA_DIR") {
        return Ok(PathBuf::from(value));
    }
    if let Some(value) = std::env::var_os("XDG_DATA_HOME") {
        return Ok(PathBuf::from(value).join("ondine"));
    }
    let home = std::env::var_os("HOME")
        .ok_or_else(|| ActivateError::InvalidName("HOME is not set".to_string()))?;
    Ok(PathBuf::from(home).join(".local/share/ondine"))
}

fn slug(name: &str) -> Option<String> {
    let mut out = String::new();
    for character in name.chars() {
        let character = character.to_ascii_lowercase();
        if character.is_ascii_alphanumeric() {
            out.push(character);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    (!trimmed.is_empty()).then_some(trimmed)
}

fn scene_name(scene: &Path) -> Option<String> {
    scene
        .file_stem()
        .and_then(|stem| stem.to_str())
        .and_then(slug)
}

fn previous_generation(build_dir: &Path) -> u32 {
    let Ok(text) = std::fs::read_to_string(build_dir.join("manifest.json")) else {
        return 0;
    };
    let Some(rest) = text.split("\"generation\"").nth(1) else {
        return 0;
    };
    let digits: String = rest
        .trim_start_matches([':', ' ', '\n', '\t'])
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse::<u32>().map(|value| value + 1).unwrap_or(0)
}

/// Builds the scene into `<data>/scenes/<name>/build` and points `<data>/current`
/// at it, so the host follows one stable path while generations keep advancing.
/// The directories a bare name is looked up in: the sources this build knows
/// about, then the installed scenes.
pub fn name_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(root) = crate::preview::repo_root() {
        dirs.push(root.join("scenes"));
    }
    if let Some(paths) = std::env::var_os("XDG_DATA_DIRS") {
        for dir in std::env::split_paths(&paths) {
            dirs.push(dir.join("ondine/scenes"));
        }
    }
    dirs.push(PathBuf::from("/usr/share/ondine/scenes"));
    if let Ok(root) = data_dir() {
        dirs.push(root.join("scenes"));
    }
    dirs
}

/// `ondine activate cachy` rather than the path of a scene: a name is looked up
/// as `<dir>/<name>.ond` in the shipped sources, then as `<dir>/<name>/scene.ond`
/// in the installed ones.
pub fn resolve_name(name: &str) -> Option<PathBuf> {
    let name = slug(name)?;
    for dir in name_dirs() {
        let flat = dir.join(format!("{name}.ond"));
        if flat.is_file() {
            return Some(flat);
        }
        let installed = dir.join(&name).join(SOURCE_COPY);
        if installed.is_file() {
            return Some(installed);
        }
    }
    None
}

/// A word without a separator: something to look up rather than a path.
fn bare_name(path: &Path) -> Option<&str> {
    let text = path.to_str()?;
    if text.is_empty() || text.contains('/') {
        return None;
    }
    Some(text)
}

pub fn activate(scene: &Path, name: Option<&str>) -> Result<Activation, ActivateError> {
    // A bare name is looked up, so `ondine activate cachy` works as well as the
    // path of the scene; the name it was asked for wins over the file name, so
    // the installed copy `scenes/cachy/scene.ond` is not activated as `scene`.
    let (scene, named) = if scene.is_file() {
        (scene.to_path_buf(), None)
    } else if let Some(wanted) = bare_name(scene) {
        let found = resolve_name(wanted).ok_or_else(|| ActivateError::UnknownName {
            name: wanted.to_string(),
            looked: name_dirs(),
        })?;
        (found, Some(wanted.to_string()))
    } else {
        (scene.to_path_buf(), None)
    };
    let scene = scene.as_path();
    let name = name.map(str::to_string).or(named);

    let name = match name {
        Some(name) => slug(&name).ok_or_else(|| ActivateError::InvalidName(name.clone()))?,
        None => scene_name(scene)
            .ok_or_else(|| ActivateError::InvalidName(scene.display().to_string()))?,
    };

    let root = data_dir()?;
    let scene_dir = root.join("scenes").join(&name);
    let build_dir = scene_dir.join("build");
    std::fs::create_dir_all(&build_dir)?;

    let generation = previous_generation(&build_dir);
    build_scene(scene, &build_dir, generation)?;
    // The daemon compiles the rules from the source, so it must live next to
    // the build the wallpaper reads: `current/scene.ond` is the daemon's default.
    // Activating a scene that is already in place (`ondine scenes install` does
    // exactly that) must not copy a file onto itself: that truncates it.
    let copy = scene_dir.join(SOURCE_COPY);
    let in_place = scene.canonicalize().ok() == copy.canonicalize().ok();
    if !in_place {
        std::fs::copy(scene, &copy)?;
    }

    let link = root.join(CURRENT_LINK);
    let staged = root.join(format!(".{CURRENT_LINK}.new"));
    let _ = std::fs::remove_file(&staged);
    std::os::unix::fs::symlink(Path::new("scenes").join(&name), &staged)?;
    std::fs::rename(&staged, &link)?;

    Ok(Activation {
        scene_dir,
        build_dir,
        link,
        generation,
    })
}
