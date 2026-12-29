//! `ondine scenes`: the shipped scenes, installed into the data directory with a
//! thumbnail so the wallpaper selector has something to show.

use crate::activate::{activate, data_dir};
use crate::preview::run_preview;
use ondine_lang::presets::{Composition, RECIPES};
use std::path::{Path, PathBuf};

/// Thumbnails are 16:9 and small: the selector shows them a few centimetres
/// wide, and the whole set travels in the source tree.
pub const PREVIEW_SIZE: (u32, u32) = (480, 270);
/// Name of the thumbnail inside a scene directory.
pub const PREVIEW_NAME: &str = "preview.png";

#[derive(Debug, Clone)]
pub struct InstalledScene {
    pub name: String,
    pub scene_dir: PathBuf,
    pub preview: Option<PathBuf>,
}

/// `<data>/ondine/scenes`, where `ondine activate` and this module both write.
pub fn scenes_root() -> Result<PathBuf, String> {
    Ok(data_dir()
        .map_err(|error| error.to_string())?
        .join("scenes"))
}

pub fn preview_path(scene_dir: &Path) -> PathBuf {
    scene_dir.join(PREVIEW_NAME)
}

/// Every scene directory under the data dir, in name order, with the thumbnail
/// when one was rendered.
pub fn installed() -> Result<Vec<InstalledScene>, String> {
    let root = scenes_root()?;
    let entries = match std::fs::read_dir(&root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", root.display())),
    };
    let mut scenes = Vec::new();
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        // The selector loads `build/manifest.json`; a directory without one
        // would be a tile that renders nothing.
        if !path.join("build/manifest.json").is_file() {
            continue;
        }
        let preview = preview_path(&path);
        scenes.push(InstalledScene {
            name: name.to_string(),
            scene_dir: path,
            preview: preview.is_file().then_some(preview),
        });
    }
    scenes.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(scenes)
}

pub struct InstallOptions {
    /// Rebuild and re-render scenes that are already installed.
    pub force: bool,
    /// Skip the offscreen render, which needs a QML runtime.
    pub no_preview: bool,
}

pub struct Installed {
    pub scenes: Vec<InstalledScene>,
    pub built: usize,
    pub previews: usize,
    /// Thumbnails that could not be rendered, with the reason. A scene without
    /// one still works: the selector draws a name-only tile.
    pub preview_failures: Vec<String>,
}

/// Builds every shipped scene into the data dir, so the wallpaper selector can
/// offer all of them, and renders the thumbnail each tile shows.
pub fn install(options: &InstallOptions) -> Result<Installed, String> {
    let root = scenes_root()?;
    std::fs::create_dir_all(&root).map_err(|error| format!("{}: {error}", root.display()))?;

    let mut built = 0;
    let mut previews = 0;
    let mut preview_failures = Vec::new();
    for recipe in RECIPES {
        let target = root.join(recipe.name).join("scene.ond");
        let needs_build = options.force || !target.is_file();
        if needs_build {
            let source = ondine_lang::presets::compose(&Composition::from(recipe))?;
            std::fs::create_dir_all(target.parent().expect("scene dir"))
                .map_err(|error| format!("{}: {error}", target.display()))?;
            std::fs::write(&target, source)
                .map_err(|error| format!("{}: {error}", target.display()))?;
            activate(&target, Some(recipe.name)).map_err(|error| error.to_string())?;
            built += 1;
        }
        // A thumbnail is what the selector shows, so it is rendered unless the
        // user asked not to or the scene already has one.
        let scene_dir = root.join(recipe.name);
        if !options.no_preview && (options.force || !preview_path(&scene_dir).is_file()) {
            // One unusable renderer must not cost the user the scenes
            // themselves, so a failure is reported and the loop goes on.
            match render_preview(&scene_dir) {
                Ok(_) => previews += 1,
                Err(error) => preview_failures.push(format!("{}: {error}", recipe.name)),
            }
        }
    }
    Ok(Installed {
        scenes: installed()?,
        built,
        previews,
        preview_failures,
    })
}

/// Renders `<scene_dir>/preview.png` from the scene the directory was built
/// from: one frame of the offscreen renderer, which is the same code path the
/// wallpaper uses.
pub fn render_preview(scene_dir: &Path) -> Result<PathBuf, String> {
    let source = scene_dir.join(crate::activate::SOURCE_COPY);
    if !source.is_file() {
        return Err(format!(
            "{}: no scene.ond in this directory",
            scene_dir.display()
        ));
    }
    let work = scene_dir.join(".preview");
    let _ = std::fs::remove_dir_all(&work);
    let report = run_preview(&source, &work, 1, 30, PREVIEW_SIZE, false)
        .map_err(|error| error.to_string())?;
    let target = preview_path(scene_dir);
    std::fs::copy(&report.first_png, &target)
        .map_err(|error| format!("{}: {error}", target.display()))?;
    let _ = std::fs::remove_dir_all(&work);
    Ok(target)
}
