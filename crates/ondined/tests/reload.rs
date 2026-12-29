//! The install flow: the daemon starts before anything is activated, then
//! `ondine activate` publishes a scene and the daemon picks it up.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::Duration;

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .unwrap_or(0)
}

fn energies(output: &str) -> Vec<(f64, f64)> {
    output
        .lines()
        .filter_map(|line| {
            let time = line
                .split("\"t\":")
                .nth(1)?
                .split(',')
                .next()?
                .parse()
                .ok()?;
            let energy = line
                .split("\"v\":[")
                .nth(1)?
                .split(',')
                .next()?
                .parse()
                .ok()?;
            Some((time, energy))
        })
        .collect()
}

#[test]
fn a_scene_activated_later_is_picked_up() {
    let root = std::env::temp_dir().join(format!("ondined-reload-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();

    let config = root.join("config.json");
    std::fs::write(
        &config,
        format!(
            "{{\"socket_path\":\"{}\",\"http_port\":{},\"rate_hz\":20.0,\"spin_hz\":0.03,\"scene_path\":null}}",
            root.join("ondine.sock").display(),
            free_port()
        ),
    )
    .unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_ondined"))
        .args(["--config", config.to_str().unwrap(), "--print"])
        .env("ONDINE_DATA_DIR", root.join("data"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("daemon starts");

    std::thread::sleep(Duration::from_millis(700));

    // What `ondine activate` leaves behind.
    let current = root.join("data").join("current");
    std::fs::create_dir_all(&current).unwrap();
    std::fs::write(
        current.join("scene.ond"),
        r##"
scene "later" {
  background: #000000
  palette: [ #ffffff ]
  center: (0.5, 0.5)
  strands 4 as s {
    radius: -0.5 + i * 0.3
    sweep: 1.6
    reach: 0.3
    width: 0.004
    color: palette[0]
  }
}

on ram.used > 0.01 { s.pulse(0.6, over: 30s) }
"##,
    )
    .unwrap();

    std::thread::sleep(Duration::from_millis(1800));
    let _ = child.kill();
    let mut output = String::new();
    let mut diagnostics = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.read_to_string(&mut output);
    }
    if let Some(mut stderr) = child.stderr.take() {
        let _ = stderr.read_to_string(&mut diagnostics);
    }
    let _ = child.wait();

    let frames = energies(&output);
    assert!(frames.len() >= 20, "expected frames, got {}", frames.len());
    let before: Vec<f64> = frames
        .iter()
        .filter(|(time, _)| *time < 0.6)
        .map(|(_, energy)| *energy)
        .collect();
    let after: Vec<f64> = frames
        .iter()
        .filter(|(time, _)| *time > 1.6)
        .map(|(_, energy)| *energy)
        .collect();
    assert!(
        before.iter().all(|energy| *energy < 0.05),
        "nothing should move before activation: {before:?}"
    );
    let peak = after.iter().cloned().fold(f64::MIN, f64::max);
    assert!(
        peak > 0.15,
        "the activated scene never ran: {after:?}\ndaemon said: {diagnostics}"
    );
    let _ = std::fs::remove_dir_all(&root);
}
