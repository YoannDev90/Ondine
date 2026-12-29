use ondine_cli::preview::import_root;
use std::path::Path;

/// What the wallpaper host reads from disk, so a scene can be activated with one
/// command and picked up without restarting plasmashell.
pub const CURRENT_LINK: &str = "current";

#[test]
fn activate_publishes_the_scene_where_the_host_reads_it() {
    // One test, because activating depends on process-wide environment variables.
    if import_root().is_none() {
        eprintln!("skipping: qsb/qml toolchain missing");
        return;
    }

    let root = std::env::temp_dir().join(format!("ondine-activate-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::env::set_var("ONDINE_DATA_DIR", &root);

    let scene = root.join("swirl.ond");
    std::fs::write(
        &scene,
        r##"
scene "swirl" {
  background: #070b10
  palette: [ #d8fff4, #3ef0a0, #00c8a0, #00a0d0, #123a7a ]
  center: (0.60, 0.50)

  strands 8 as s {
    radius: -0.5 + i * 0.12
    sweep:  1.62
    reach:  0.3
    width:  0.004
    color:  palette[clamp(i / 8, 0, 1)]
    dot:    1
  }
}

on cpu.load > 0.8 { s.tighten(0.02, over: 2s) }
"##,
    )
    .unwrap();

    let first = ondine_cli::activate::activate(&scene, None).expect("first activation");
    let manifest = std::fs::read_to_string(root.join("current/build/manifest.json")).unwrap();
    assert!(manifest.contains("\"generation\": 0"), "{manifest}");
    assert_eq!(first.generation, 0);

    let copy = root.join("current/scene.ond");
    assert_eq!(
        std::fs::read_to_string(&copy).unwrap(),
        std::fs::read_to_string(&scene).unwrap(),
        "the daemon reads its scene from the activated copy"
    );

    let second = ondine_cli::activate::activate(&scene, None).expect("second activation");
    assert_eq!(second.generation, 1, "generation should advance");
    let manifest = std::fs::read_to_string(root.join("current/build/manifest.json")).unwrap();
    assert!(manifest.contains("\"generation\": 1"), "{manifest}");

    // A broken scene must not disturb what is already running.
    let broken = root.join("broken.ond");
    std::fs::write(&broken, "scene \"x\" { }").unwrap();
    ondine_cli::activate::activate(&broken, None).expect_err("broken scene must fail");
    let still = std::fs::read_to_string(root.join("current/build/manifest.json")).unwrap();
    assert!(
        still.contains("\"generation\": 1"),
        "activation was disturbed: {still}"
    );
    let target = std::fs::read_link(root.join("current")).unwrap();
    assert_eq!(target, Path::new("scenes").join("swirl"));

    // A bare name is looked up, so `ondine activate swirl` needs no path, and the
    // installed copy is not activated under the name of its file, `scene`.
    let by_name = ondine_cli::activate::activate(Path::new("swirl"), None).expect("by name");
    assert_eq!(by_name.scene_dir, root.join("scenes").join("swirl"));
    assert_eq!(by_name.generation, 2, "activating by name builds again");
    let target = std::fs::read_link(root.join("current")).unwrap();
    assert_eq!(target, Path::new("scenes").join("swirl"));

    // An unknown name says where it looked, instead of "No such file".
    let error = ondine_cli::activate::activate(Path::new("no-such-scene"), None)
        .expect_err("an unknown name must fail");
    let message = error.to_string();
    assert!(
        message.contains("no scene named `no-such-scene`"),
        "{message}"
    );
    assert!(message.contains("scenes"), "{message}");

    // The name lookup covers both layouts: the sources and the installed copy.
    let resolved = ondine_cli::activate::resolve_name("swirl").expect("swirl resolves");
    assert!(
        resolved.ends_with("swirl.ond") || resolved.ends_with("swirl/scene.ond"),
        "{}",
        resolved.display()
    );
}
