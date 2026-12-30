//! What the desktop is doing with itself: how long the user has been away, and
//! whether the screen is locked.
//!
//! Both answers live behind D-Bus, and Ondine talks to D-Bus the same way it
//! talks to `wpctl`: one short-lived child, cached, `None` when the service is
//! not there. A missing answer leaves the signal at zero, which reads as "the
//! user is here", so a scene never dims because a tool was not installed.

use std::path::Path;
use std::process::Command;

/// Seconds of idleness after which `idle.seconds` saturates. Half an hour is
/// long enough to cover any wallpaper's idea of "nobody is here".
pub const IDLE_FULL_SECONDS: f64 = 1800.0;

fn busctl(args: &[&str]) -> Option<String> {
    let output = Command::new("busctl").args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn gdbus(dest: &str, path: &str, method: &str) -> Option<String> {
    let output = Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            dest,
            "--object-path",
            path,
            "--method",
            method,
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Seconds since the last input, from the screensaver, which is the only
/// service that measures it. `None` when neither `busctl` nor `gdbus` can ask.
pub fn read_idle_seconds() -> Option<f64> {
    const DEST: &str = "org.kde.screensaver";
    const PATH: &str = "/ScreenSaver";
    const METHOD: &str = "org.freedesktop.ScreenSaver.GetSessionIdleTime";

    if let Some(text) = busctl(&["--user", "call", DEST, PATH, METHOD]) {
        if let Some(ms) = parse_uint(&text) {
            return Some(ms / 1000.0);
        }
    }
    let text = gdbus(DEST, PATH, METHOD)?;
    parse_uint(&text).map(|ms| ms / 1000.0)
}

/// Whether the session is locked. logind knows it; the screensaver can also be
/// asked directly, which covers a desktop without logind.
pub fn read_locked() -> Option<bool> {
    if let Some(text) = busctl(&[
        "--user",
        "get-property",
        "org.freedesktop.login1",
        "/org/freedesktop/login1/session/auto",
        "org.freedesktop.login1.Session",
        "LockedHint",
    ]) {
        if let Some(locked) = parse_bool(&text) {
            return Some(locked);
        }
    }
    let text = busctl(&[
        "--user",
        "call",
        "org.kde.screensaver",
        "/ScreenSaver",
        "org.freedesktop.ScreenSaver.GetActive",
    ])?;
    parse_bool(&text)
}

/// True while the machine is running on its battery, which is the moment a
/// wallpaper should stop asking the GPU for forty frames a second.
pub fn read_on_battery(supply: &Path) -> Option<bool> {
    let entries = std::fs::read_dir(supply).ok()?;
    let mut has_battery = false;
    let mut ac_online = None;
    for entry in entries.flatten() {
        let path = entry.path();
        let kind = std::fs::read_to_string(path.join("type")).unwrap_or_default();
        let kind = kind.trim();
        if kind == "Battery" {
            has_battery = true;
        } else if kind == "Mains" || kind == "AC" {
            ac_online = std::fs::read_to_string(path.join("online"))
                .ok()
                .and_then(|text| text.trim().parse::<u32>().ok())
                .map(|value| value > 0);
        }
    }
    if !has_battery {
        return Some(false);
    }
    ac_online.map(|online| !online)
}

/// `busctl` prints `u 12345` and `gdbus` prints `(uint32 12345,)`; both end in
/// the number.
fn parse_uint(text: &str) -> Option<f64> {
    let digits: String = text
        .chars()
        .rev()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect::<Vec<char>>()
        .into_iter()
        .rev()
        .collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}

/// `busctl` prints `b true`, `gdbus` prints `(true,)`.
fn parse_bool(text: &str) -> Option<bool> {
    let text = text.trim();
    if text.contains("true") {
        Some(true)
    } else if text.contains("false") {
        Some(false)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busctl_and_gdbus_answers_both_parse() {
        assert_eq!(parse_uint("u 42000"), Some(42000.0));
        assert_eq!(parse_uint("(uint32 1500,)"), Some(1500.0));
        assert_eq!(parse_uint("no number here"), None);
        assert_eq!(parse_bool("b true\n"), Some(true));
        assert_eq!(parse_bool("(false,)\n"), Some(false));
        assert_eq!(parse_bool("s nope"), None);
    }

    #[test]
    fn a_machine_without_a_battery_is_never_on_battery() {
        let root = std::env::temp_dir().join(format!("ondine-supply-{}", std::process::id()));
        let ac = root.join("AC");
        std::fs::create_dir_all(&ac).expect("mkdir");
        std::fs::write(ac.join("type"), "Mains\n").expect("type");
        std::fs::write(ac.join("online"), "1\n").expect("online");
        assert_eq!(read_on_battery(&root), Some(false));

        let battery = root.join("BAT0");
        std::fs::create_dir_all(&battery).expect("mkdir");
        std::fs::write(battery.join("type"), "Battery\n").expect("type");
        assert_eq!(
            read_on_battery(&root),
            Some(false),
            "a battery with the mains online is charging, not draining"
        );

        std::fs::write(ac.join("online"), "0\n").expect("online");
        assert_eq!(read_on_battery(&root), Some(true));
        let _ = std::fs::remove_dir_all(&root);
    }
}
