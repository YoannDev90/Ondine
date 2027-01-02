//! `ondine scenes` is what fills the wallpaper selector, so its listing and its
//! install step must agree with what `ondine activate` writes.
//!
//! The data dir comes from the environment, which is process-wide: the checks
//! share one test so they cannot race each other.

use ondine_cli::scenes::{
    install, installed, preview_path, render_preview, scenes_root, InstallOptions,
};
use std::path::PathBuf;

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("ondine-scenes-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::env::set_var("XDG_DATA_HOME", &root);
    root
}

#[test]
fn the_selector_offers_exactly_what_was_built() {
    if let Some(missing) = ondine_cli::toolchain::missing() {
        eprintln!("skipping: {missing} is missing");
        return;
    }

    let root = scratch("install");
    let options = InstallOptions {
        force: false,
        no_preview: true,
    };
    let first = install(&options).expect("install");
    let shipped = ondine_lang::presets::RECIPES.len();
    assert_eq!(first.built, shipped);
    assert_eq!(first.scenes.len(), shipped);
    assert!(first.scenes.iter().all(|scene| scene.preview.is_none()));

    // A second run rebuilds nothing, and every scene offered is a scene the
    // host can render and the daemon can evaluate.
    let second = install(&options).expect("second install");
    assert_eq!(second.built, 0);
    for scene in &second.scenes {
        assert!(
            scene.scene_dir.join("build/manifest.json").is_file(),
            "{} was not built",
            scene.name
        );
        assert!(
            scene.scene_dir.join("scene.ond").is_file(),
            "{} has no source for the daemon",
            scene.name
        );
    }

    // Installing leaves one of them activated, which is what the wallpaper
    // follows by default.
    let current = root.join("ondine/current");
    assert!(current.is_symlink(), "{} is not a link", current.display());

    // Half-built directories are hidden: the host would render nothing.
    let scenes = scenes_root().expect("scenes root");
    std::fs::create_dir_all(scenes.join("half")).expect("dirs");
    std::fs::write(scenes.join("half/scene.ond"), "scene \"half\" {}\n").expect("source");
    let listed = installed().expect("listing");
    assert_eq!(listed.len(), shipped);
    assert!(listed.iter().all(|scene| scene.name != "half"));
    assert!(preview_path(&scenes.join("cachy")).ends_with("preview.png"));

    // Rendering a thumbnail needs the source it was built from.
    let empty = scenes.join("empty");
    std::fs::create_dir_all(&empty).expect("dirs");
    let error = render_preview(&empty).expect_err("no source");
    assert!(error.contains("scene.ond"), "{error}");

    let _ = std::fs::remove_dir_all(&root);
}
