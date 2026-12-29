use ondine_cli::preview::{find_qml, import_root, run_preview};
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
