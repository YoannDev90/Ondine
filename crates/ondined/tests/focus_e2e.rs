//! The whole focus chain: a D-Bus call from the KWin script reaches the daemon
//! and moves a channel in the frames it prints.

use ondined::focus::{BUS_NAME, INTERFACE, OBJECT_PATH};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .unwrap_or(0)
}

fn parse_frame(line: &str) -> Option<Vec<f64>> {
    let rest = line.split("\"v\":[").nth(1)?;
    let values: Vec<f64> = rest
        .trim_end_matches('}')
        .trim_end_matches(']')
        .split(',')
        .filter_map(|value| value.parse().ok())
        .collect();
    (values.len() == 6).then_some(values)
}

/// Frames until `enough` holds, or the deadline. The daemon's rate is its own
/// business: a loaded machine must take longer, not fail.
fn frames_until(
    child: &mut Child,
    enough: impl Fn(&[Vec<f64>]) -> bool,
    deadline: Duration,
) -> Vec<Vec<f64>> {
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
                frames.extend(parse_frame(&line));
                if enough(&frames) {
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

/// Calls `Focus` until the daemon owns its bus name; the call that succeeds is
/// the focus change the test is about.
fn focus_the_daemon(
    client: &zbus::blocking::Connection,
    deadline: Duration,
) -> zbus::blocking::Proxy<'_> {
    let started = Instant::now();
    loop {
        let proxy =
            zbus::blocking::Proxy::new(client, BUS_NAME, OBJECT_PATH, INTERFACE).expect("proxy");
        if proxy
            .call::<_, _, ()>("Focus", &("firefox", "Test"))
            .is_ok()
        {
            return proxy;
        }
        assert!(
            started.elapsed() < deadline,
            "the daemon never answered on {BUS_NAME}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_focus_change_reaches_the_frames() {
    if std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_none() {
        eprintln!("skipping: no session bus (run under dbus-run-session)");
        return;
    }

    let root = std::env::temp_dir().join(format!("ondined-focus-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();

    let scene = root.join("focus.ond");
    std::fs::write(
        &scene,
        r##"
scene "focus" {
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

on focus.changed > 0.5 { s.pulse(0.6, over: 0.4s) }
on pointer.active > 0.5 { s.glow(0.5, over: 0.4s) }
"##,
    )
    .unwrap();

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
        .args([
            "--config",
            config.to_str().unwrap(),
            "--scene",
            scene.to_str().unwrap(),
            "--print",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("daemon starts");

    let client = zbus::blocking::Connection::session().expect("client");
    let target = focus_the_daemon(&client, Duration::from_secs(20));
    // The desktop has focus, so the script reports where the pointer is.
    target
        .call::<_, _, ()>("Pointer", &(0.5, 0.5, true))
        .expect("Pointer call");

    // The pulse rises, then decays: wait for both instead of for a fixed time.
    let frames = frames_until(
        &mut child,
        |frames| {
            if frames.len() < 10 {
                return false;
            }
            let energies: Vec<f64> = frames.iter().map(|values| values[0]).collect();
            let peak = energies.iter().cloned().fold(f64::MIN, f64::max);
            let settled = energies
                .iter()
                .rposition(|energy| *energy > 0.15)
                .is_some_and(|last| energies[last..].iter().any(|energy| *energy < 0.05));
            peak > 0.15 && settled
        },
        Duration::from_secs(20),
    );
    let _ = child.kill();
    let _ = child.wait();

    assert!(!frames.is_empty(), "expected frames, got none");
    let channel =
        |index: usize| -> Vec<f64> { frames.iter().map(|values| values[index]).collect() };
    let energies = channel(0);
    let glows = channel(5);

    assert!(
        energies.len() >= 10,
        "expected frames, got {}",
        energies.len()
    );
    let peak = energies.iter().cloned().fold(f64::MIN, f64::max);
    assert!(
        peak > 0.15,
        "focus pulse never reached the frames: {energies:?}"
    );
    assert!(
        energies.iter().any(|energy| *energy < 0.05),
        "the pulse should decay back to rest: {energies:?}"
    );
    let glow = glows.iter().cloned().fold(f64::MIN, f64::max);
    assert!(
        glow > 0.15,
        "the pointer report never reached the glow channel: {glows:?}"
    );
    let _ = std::fs::remove_dir_all(&root);
}
