//! The whole focus chain: a D-Bus call from the KWin script reaches the daemon
//! and moves a channel in the frames it prints.

use ondined::focus::{BUS_NAME, INTERFACE, OBJECT_PATH};
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::Duration;

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .unwrap_or(0)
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

    // Let the daemon register its bus name and settle the idle energy at zero.
    std::thread::sleep(Duration::from_millis(900));

    let client = zbus::blocking::Connection::session().expect("client");
    let target =
        zbus::blocking::Proxy::new(&client, BUS_NAME, OBJECT_PATH, INTERFACE).expect("proxy");
    target
        .call::<_, _, ()>("Focus", &("firefox", "Test"))
        .expect("Focus call");
    // The desktop has focus, so the script reports where the pointer is.
    target
        .call::<_, _, ()>("Pointer", &(0.5, 0.5, true))
        .expect("Pointer call");

    std::thread::sleep(Duration::from_millis(700));
    let _ = child.kill();
    let mut output = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.read_to_string(&mut output);
    }
    let _ = child.wait();

    let frames: Vec<Vec<f64>> = output
        .lines()
        .filter_map(|line| line.split("\"v\":[").nth(1))
        .map(|rest| {
            rest.trim_end_matches('}')
                .trim_end_matches(']')
                .split(',')
                .filter_map(|value| value.parse::<f64>().ok())
                .collect::<Vec<f64>>()
        })
        .filter(|values| values.len() == 6)
        .collect();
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
