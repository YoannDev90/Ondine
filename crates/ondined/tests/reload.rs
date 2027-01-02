//! The install flow: the daemon starts before anything is activated, then
//! `ondine activate` publishes a scene and the daemon picks it up.

use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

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

/// Frames until the scene time passes `until`, or until `deadline`. Counting
/// frames after a fixed sleep made this test fail on a loaded runner, where the
/// daemon got 5 frames out in the time a laptop got 40.
fn frames_until(child: &mut Child, until: f64, deadline: Duration) -> Vec<(f64, f64)> {
    let stdout = child.stdout.take().expect("piped stdout");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });

    let started = Instant::now();
    let mut frames = Vec::new();
    loop {
        match rx.recv_timeout(Duration::from_millis(50)) {
            Ok(line) => {
                frames.extend(energies(&line));
                if frames.last().is_some_and(|(time, _)| *time > until) {
                    break;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if started.elapsed() > deadline {
            break;
        }
    }
    frames
}

/// The daemon prints nothing until it listens, so wait for the socket rather
/// than guessing how long startup takes.
fn wait_for_socket(path: &std::path::Path, deadline: Duration) {
    let started = Instant::now();
    while !path.exists() {
        assert!(
            started.elapsed() < deadline,
            "the daemon did not listen on {} within {deadline:?}",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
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

    wait_for_socket(&root.join("ondine.sock"), Duration::from_secs(20));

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

    let frames = frames_until(&mut child, 1.6, Duration::from_secs(20));
    let _ = child.kill();
    let mut diagnostics = String::new();
    if let Some(mut stderr) = child.stderr.take() {
        let _ = stderr.read_to_string(&mut diagnostics);
    }
    let _ = child.wait();

    assert!(
        frames.len() >= 4,
        "the daemon produced {} frames before the deadline: {frames:?}",
        frames.len()
    );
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
