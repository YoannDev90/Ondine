use ondine_signals::{
    battery_from, cpu_used_fraction, day_fraction, disk_used_fraction, mem_used_fraction,
    net_rates, normalise_rate, parse_wpctl_volume, playing_from_statuses, read_battery,
    read_gpu_load, read_temperature, temp_fraction,
};

#[test]
fn cpu_fraction_uses_the_delta() {
    let previous = "cpu  100 0 100 800 0 0 0 0 0 0\ncpu0 1 2 3 4\n";
    let current = "cpu  150 0 150 900 0 0 0 0 0 0\ncpu0 1 2 3 4\n";
    assert_eq!(cpu_used_fraction(previous, current), Some(0.5));
}

#[test]
fn cpu_fraction_needs_two_different_samples() {
    let text = "cpu  100 0 100 800 0 0 0 0 0 0\n";
    assert_eq!(cpu_used_fraction(text, text), None);
    assert_eq!(cpu_used_fraction("nonsense", text), None);
}

#[test]
fn memory_fraction() {
    let text = "MemTotal:       1000 kB\nMemAvailable:    250 kB\n";
    assert_eq!(mem_used_fraction(text), Some(0.75));
}

#[test]
fn network_rates_skip_loopback() {
    let previous = "  lo: 10 0 0 0 0 0 0 0 10 0 0 0\n  eth0: 1000 0 0 0 0 0 0 0 2000 0 0 0\n";
    let current = "  lo: 900 0 0 0 0 0 0 0 900 0 0 0\n  eth0: 3000 0 0 0 0 0 0 0 2500 0 0 0\n";
    let (rx, tx) = net_rates(previous, current, 2.0).expect("rates");
    assert_eq!(rx, 1000.0);
    assert_eq!(tx, 250.0);
}

#[test]
fn network_rates_reject_a_counter_reset() {
    let previous = "  eth0: 500 0 0 0 0 0 0 0 500 0 0 0\n";
    let current = "  eth0: 10 0 0 0 0 0 0 0 10 0 0 0\n";
    assert_eq!(net_rates(previous, current, 1.0), None);
}

#[test]
fn rates_are_normalised_and_clamped() {
    assert_eq!(normalise_rate(0.0), 0.0);
    assert_eq!(normalise_rate(6_250_000.0), 0.5);
    assert_eq!(normalise_rate(1e12), 1.0);
    assert_eq!(normalise_rate(-5.0), 0.0);
}

#[test]
fn temperature_maps_cold_to_hot() {
    assert_eq!(temp_fraction(20_000.0), 0.0);
    assert_eq!(temp_fraction(60_000.0), 0.5);
    assert_eq!(temp_fraction(100_000.0), 1.0);
    assert_eq!(temp_fraction(5_000.0), 0.0);
    assert_eq!(temp_fraction(150_000.0), 1.0);
}

#[test]
fn battery_level_and_status() {
    assert_eq!(battery_from("87", "Charging"), Some((0.87, 1.0)));
    assert_eq!(battery_from("12", "Discharging"), Some((0.12, 0.0)));
    assert_eq!(battery_from("12", "Full"), Some((0.12, 1.0)));
    assert_eq!(battery_from("nope", "Charging"), None);
}

#[test]
fn disk_fraction() {
    assert_eq!(disk_used_fraction(1000, 250), Some(0.75));
    assert_eq!(disk_used_fraction(0, 0), None);
}

#[test]
fn wpctl_volume_parses_mute() {
    assert_eq!(parse_wpctl_volume("Volume: 0.65\n"), Some(0.65));
    assert_eq!(parse_wpctl_volume("Volume: 0.65 [MUTED]\n"), Some(0.0));
    assert_eq!(parse_wpctl_volume("not volume"), None);
}

#[test]
fn day_fraction_wraps_at_midnight() {
    assert_eq!(day_fraction(0.0), 0.0);
    assert_eq!(day_fraction(43_200.0), 0.5);
    assert_eq!(day_fraction(86_400.0), 0.0);
    assert!((day_fraction(90_000.0) - (90_000.0 / 86_400.0 - 1.0)).abs() < 1e-12);
    assert_eq!(day_fraction(-1.0), 0.0 + (86_399.0 / 86_400.0) % 1.0);
}

fn scratch(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("ondine-signals-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn reads_the_hottest_hwmon_sensor() {
    let root = scratch("hwmon");
    let first = root.join("hwmon0");
    let second = root.join("hwmon1");
    std::fs::create_dir_all(&first).unwrap();
    std::fs::create_dir_all(&second).unwrap();
    std::fs::write(first.join("temp1_input"), "45000\n").unwrap();
    std::fs::write(second.join("temp2_input"), "85000\n").unwrap();
    std::fs::write(second.join("temp2_label"), "Package id 0\n").unwrap();
    assert_eq!(read_temperature(&root), Some(temp_fraction(85_000.0)));
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn missing_sources_yield_nothing() {
    let root = scratch("empty");
    assert_eq!(read_temperature(&root), None);
    assert_eq!(read_battery(&root), None);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn reads_a_battery() {
    let root = scratch("bat");
    let battery = root.join("BAT0");
    std::fs::create_dir_all(&battery).unwrap();
    std::fs::write(battery.join("capacity"), "64\n").unwrap();
    std::fs::write(battery.join("status"), "Charging\n").unwrap();
    assert_eq!(read_battery(&root), Some((0.64, 1.0)));
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn gpu_load_reads_the_busiest_card() {
    let root = scratch("drm");
    for (card, value) in [("card0", "12"), ("card1", "80"), ("card1-DP-1", "99")] {
        let device = root.join(card).join("device");
        std::fs::create_dir_all(&device).unwrap();
        if !card.contains('-') {
            std::fs::write(device.join("gpu_busy_percent"), format!("{value}\n")).unwrap();
        }
    }
    assert_eq!(read_gpu_load(&root), Some(0.80));
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn gpu_load_is_absent_without_a_counter() {
    let root = scratch("nogpu");
    std::fs::create_dir_all(root.join("card0").join("device")).unwrap();
    assert_eq!(read_gpu_load(&root), None);
    assert_eq!(read_gpu_load(&root.join("missing")), None);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn any_playing_player_lights_the_signal() {
    assert_eq!(playing_from_statuses(["Paused", "Playing"]), 1.0);
    assert_eq!(playing_from_statuses(["Paused", "Stopped"]), 0.0);
    assert_eq!(playing_from_statuses(Vec::<&str>::new()), 0.0);
}
