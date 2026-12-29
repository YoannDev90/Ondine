use ondine_cli::preview::{choose_qml, find_qml, import_root, qml_major, run_preview};
use std::path::{Path, PathBuf};

const SCENE: &str = r##"
scene "swirl" {
  background: #070b10
  palette: [ #d8fff4, #3ef0a0, #00c8a0, #00a0d0, #123a7a ]
  center: (0.62, 0.50)

  strands 24 as s {
    radius: -0.80 + i * 0.07
    sweep:  1.62 + noise(i) * 0.28
    reach:  0.20 + random(i) * 0.55
    width:  0.0035
    color:  palette[clamp(0.15 + i / 24, 0, 1)]
    dot:    1
  }
}

on cpu.load > 0.8 { s.tighten(0.02, over: 2s) }
"##;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ondine-preview-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_scene(dir: &Path) -> PathBuf {
    let path = dir.join("scene.ond");
    std::fs::write(&path, SCENE).unwrap();
    path
}

fn have_tool(name: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths).any(|dir| dir.join(name).is_file())
}

fn tooling_ready() -> bool {
    if find_qml().is_none() {
        eprintln!("skipping: no qml runtime");
        return false;
    }
    if import_root().is_none() {
        eprintln!("skipping: no QML import root with org.ondine.bridge");
        return false;
    }
    if !have_tool("xvfb-run") {
        eprintln!("skipping: xvfb-run missing");
        return false;
    }
    true
}

/// A stand-in runner that only answers `--version`.
fn write_runner(dir: &Path, name: &str, version: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join(name);
    let body = if version.is_empty() {
        "#!/bin/sh\nexit 2\n".to_string()
    } else {
        format!("#!/bin/sh\n[ \"$1\" = --version ] && echo \"QML runtime tool {version}\"\n")
    };
    std::fs::write(&path, body).unwrap();
    let mut permissions = std::fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&path, permissions).unwrap();
    path
}

#[test]
fn a_qt5_runner_is_skipped_in_favour_of_a_qt6_one() {
    let dir = temp_dir("runners");
    let qt5 = write_runner(&dir, "qml", "5.15.17");
    let qt6 = write_runner(&dir, "qml6", "6.8.2");
    let quiet = write_runner(&dir, "qmlrun", "");

    assert_eq!(qml_major(&qt5), Some(5));
    assert_eq!(qml_major(&qt6), Some(6));
    assert_eq!(
        qml_major(&quiet),
        None,
        "a runner without --version is not guessed at"
    );

    // Both installed is the common case, and the Qt 5 one must not win.
    assert_eq!(choose_qml(&[qt5.clone(), qt6.clone()]), Some(qt6.clone()));
    assert_eq!(choose_qml(&[qt6.clone(), qt5.clone()]), Some(qt6));
    assert_eq!(choose_qml(&[qt5]), None, "Qt 5 alone is not a choice");
    // An unknown runner is better than none: qmlrun is ours and speaks Qt 6.
    assert_eq!(
        choose_qml(&[quiet.clone(), write_runner(&dir, "old", "5.9.1")]),
        Some(quiet)
    );
}

fn png_size(path: &Path) -> (u32, u32) {
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(
        &bytes[..8],
        b"\x89PNG\r\n\x1a\n",
        "not a PNG: {}",
        path.display()
    );
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    (width, height)
}

#[test]
fn preview_writes_requested_frame_count() {
    if !tooling_ready() {
        return;
    }
    let dir = temp_dir("count");
    let scene = write_scene(&dir);
    let out = dir.join("frames");

    let report = run_preview(&scene, &out, 3, 10, (160, 90), false).expect("preview should run");

    assert_eq!(report.frames_written, 3);
    for index in 0..3 {
        let frame = out.join(format!("frame-{index:03}.png"));
        assert!(frame.is_file(), "missing {}", frame.display());
        assert_eq!(png_size(&frame), (160, 90));
    }
    assert_eq!(report.first_png, out.join("frame-000.png"));
    assert!(report.mp4.is_none());
}

#[test]
fn preview_frames_differ() {
    if !tooling_ready() {
        return;
    }
    let dir = temp_dir("differ");
    let scene = write_scene(&dir);
    let out = dir.join("frames");

    run_preview(&scene, &out, 3, 10, (160, 90), false).expect("preview should run");

    let first = std::fs::read(out.join("frame-000.png")).unwrap();
    let last = std::fs::read(out.join("frame-002.png")).unwrap();
    assert_ne!(first, last, "frames are identical");
}

#[test]
fn preview_mp4_created_when_ffmpeg_present() {
    if !have_tool("ffmpeg") {
        eprintln!("skipping: ffmpeg missing");
        return;
    }
    if !tooling_ready() {
        return;
    }
    let dir = temp_dir("mp4");
    let scene = write_scene(&dir);
    let out = dir.join("frames");

    let report = run_preview(&scene, &out, 3, 5, (160, 90), true).expect("preview should run");

    let mp4 = report.mp4.expect("no mp4 in the report");
    assert!(mp4.is_file(), "missing {}", mp4.display());
    assert!(std::fs::metadata(&mp4).unwrap().len() > 0);
}

#[test]
fn preview_accepts_a_relative_output_directory() {
    if !tooling_ready() {
        return;
    }
    let dir = temp_dir("relative");
    write_scene(&dir);

    let output = std::process::Command::new(env!("CARGO_BIN_EXE_ondine"))
        .current_dir(&dir)
        .args([
            "preview",
            "scene.ond",
            "--frames",
            "2",
            "--fps",
            "10",
            "--size",
            "160x90",
            "--out",
            "frames",
        ])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "relative out dir failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    assert!(dir.join("frames/frame-001.png").is_file());
}
