use ondine_cli::build::{build_scene, build_scene_with_qsb, BuildError};
use std::path::{Path, PathBuf};

const SCENE: &str = r##"
scene "swirl" {
  background: #0a0d12
  palette: [ #ffffff, #3ef0a0, #00c8a0, #00a0d0, #0a2a5a ]
  center: (0.62, 0.50)

  strands 72 as s {
    radius: -0.90 + i * 0.025
    sweep:  1.40 + noise(i) * 0.30
    reach:  0.20 + random(i) * 0.55
    width:  0.0035
    color:  palette[clamp(0.15 + i / 72, 0, 1)]
    dot:    1
  }
}

on cpu.load > 0.8 { s.tighten(0.02, over: 2s) }
"##;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ondine-build-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_scene(dir: &Path, source: &str) -> PathBuf {
    let path = dir.join("scene.ond");
    std::fs::write(&path, source).unwrap();
    path
}

#[test]
fn builds_artifacts_with_hash_names() {
    if let Some(missing) = ondine_cli::toolchain::missing() {
        eprintln!("skipping: {missing} is missing");
        return;
    }

    let dir = temp_dir("ok");
    let src = write_scene(&dir, SCENE);
    let out = dir.join("build");

    let artifacts = build_scene(&src, &out, 3).expect("build should succeed");

    for path in [
        &artifacts.frag_qsb,
        &artifacts.layer_qml,
        &artifacts.manifest_json,
    ] {
        assert!(path.exists(), "missing {}", path.display());
        assert!(
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .contains(&artifacts.hash),
            "artifact name lacks the hash: {}",
            path.display()
        );
    }
    let manifest = std::fs::read_to_string(&artifacts.manifest_json).unwrap();
    assert!(manifest.contains("\"generation\": 3"), "{manifest}");
    assert!(manifest.contains("field."), "{manifest}");
}

#[test]
fn qsb_missing_is_actionable() {
    let dir = temp_dir("noqsb");
    let src = write_scene(&dir, SCENE);
    let out = dir.join("build");

    let error = build_scene_with_qsb(&src, &out, 0, Some(Path::new("/nonexistent/qsb")))
        .expect_err("should fail without qsb");
    assert!(matches!(error, BuildError::QsbMissing), "got {error:?}");
    let rendered = error.to_string();
    assert!(rendered.contains("qt6-shadertools"), "{rendered}");
}

#[test]
fn lang_error_lists_positions() {
    let dir = temp_dir("bellang");
    let broken = SCENE.replace("on cpu.load > 0.8", "on magic.dust > 0.8");
    let src = write_scene(&dir, &broken);
    let out = dir.join("build");

    let error = build_scene(&src, &out, 0).expect_err("unknown signal");
    match &error {
        BuildError::Lang(errors) => assert!(!errors.is_empty()),
        other => panic!("expected language errors, got {other:?}"),
    }
    let rendered = error.to_string();
    assert!(rendered.contains("unknown signal"), "{rendered}");
    assert!(rendered.contains(':'), "no position in: {rendered}");
}

#[test]
fn no_partial_artifact_on_failure() {
    let dir = temp_dir("failingqsb");
    let src = write_scene(&dir, SCENE);
    let out = dir.join("build");

    let stub = dir.join("qsb-stub.sh");
    std::fs::write(
        &stub,
        "#!/bin/sh\n# args: --qt6 -o <out> <in>\necho junk > \"$3\"\nexit 1\n",
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();

    let error = build_scene_with_qsb(&src, &out, 0, Some(&stub)).expect_err("stub fails");
    assert!(
        matches!(error, BuildError::QsbFailed { .. }),
        "got {error:?}"
    );

    let leftovers: Vec<String> = std::fs::read_dir(&out)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .map(|entry| entry.file_name().to_string_lossy().to_string())
                .filter(|name| name.ends_with(".qsb") || name.ends_with(".qml"))
                .collect()
        })
        .unwrap_or_default();
    assert!(leftovers.is_empty(), "left behind: {leftovers:?}");
}

#[test]
fn writes_stable_manifest_pointer() {
    if let Some(missing) = ondine_cli::toolchain::missing() {
        eprintln!("skipping: {missing} is missing");
        return;
    }

    let dir = temp_dir("pointer");
    let src = write_scene(&dir, SCENE);
    let out = dir.join("build");

    let artifacts = build_scene(&src, &out, 4).expect("build should succeed");

    let pointer = out.join("manifest.json");
    assert!(
        pointer.exists(),
        "no stable pointer at {}",
        pointer.display()
    );
    assert_eq!(
        std::fs::read_to_string(&pointer).unwrap(),
        std::fs::read_to_string(&artifacts.manifest_json).unwrap()
    );
}

#[test]
fn failed_build_keeps_previous_pointer() {
    if let Some(missing) = ondine_cli::toolchain::missing() {
        eprintln!("skipping: {missing} is missing");
        return;
    }

    let dir = temp_dir("pointerkeep");
    let src = write_scene(&dir, SCENE);
    let out = dir.join("build");

    let good = build_scene(&src, &out, 1).expect("first build");
    let before = std::fs::read_to_string(out.join("manifest.json")).unwrap();
    assert!(before.contains("\"generation\": 1"), "{before}");

    let stub = dir.join("qsb-fail.sh");
    std::fs::write(&stub, "#!/bin/sh\nexit 1\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    build_scene_with_qsb(&src, &out, 2, Some(&stub)).expect_err("stub fails");

    let after = std::fs::read_to_string(out.join("manifest.json")).unwrap();
    assert_eq!(before, after, "failed build replaced the pointer");
    assert!(good.manifest_json.exists());
}
