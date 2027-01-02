use ondine_lang::ast::CmpOp;
use ondine_lang::ir::{
    ActionKind, Channel, CompiledAction, CompiledRule, Program, SignalId, Target, Trigger,
};
use ondine_signals::{cpu_used_fraction, mem_used_fraction};
use ondine_vm::SignalValues;
use ondined::config::Config;
use ondined::ticker::Ticker;
use std::path::PathBuf;

fn temp_path(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ondined-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("config.json")
}

#[test]
fn loads_default_config_when_file_missing() {
    let path = temp_path("default");
    let _ = std::fs::remove_file(&path);
    let config = Config::load(&path);
    assert_eq!(config, Config::default());
    assert!((config.rate_hz - 30.0).abs() < 1e-9);
    assert_eq!(config.http_port, 7676);
}

#[test]
fn config_round_trips() {
    let path = temp_path("roundtrip");
    let config = Config {
        socket_path: PathBuf::from("/run/user/1000/ondine.sock"),
        http_port: 7000,
        rate_hz: 55.0,
        spin_hz: 0.03,
        scene_path: Some(PathBuf::from("/home/u/scene.ond")),
        idle_rate_hz: 2.0,
        audio: false,
    };
    config.save(&path).unwrap();
    assert_eq!(Config::load(&path), config);
}

#[test]
fn config_clamps_rate_to_documented_range() {
    let mut config = Config {
        rate_hz: 500.0,
        ..Config::default()
    };
    config.normalise();
    assert!((config.rate_hz - 90.0).abs() < 1e-9);
    config.rate_hz = 0.1;
    config.normalise();
    assert!((config.rate_hz - 1.0).abs() < 1e-9);
}

#[test]
fn cpu_sampler_computes_busy_fraction() {
    let a = "cpu  100 0 100 800 0 0 0 0 0 0\ncpu0 1 2 3 4 5 6 7 8 9 10\n";
    let b = "cpu  200 0 100 900 0 0 0 0 0 0\ncpu0 1 2 3 4 5 6 7 8 9 10\n";
    let used = cpu_used_fraction(a, b).expect("parses");
    assert!((used - 0.5).abs() < 1e-9, "{used}");
}

#[test]
fn memory_sampler_computes_used_fraction() {
    let meminfo =
        "MemTotal:       16000000 kB\nMemFree:         2000000 kB\nMemAvailable:    4000000 kB\n";
    let used = mem_used_fraction(meminfo).expect("parses");
    assert!((used - 0.75).abs() < 1e-9, "{used}");
}

fn hold_program(channel: Channel, value: f64) -> Program {
    Program {
        lets: Vec::new(),
        rules: vec![CompiledRule {
            trigger: Trigger::Value {
                value: ondine_lang::ir::Formula::Signal(SignalId::CpuLoad),
                condition: Some((CmpOp::Gt, 0.5)),
            },
            actions: vec![CompiledAction {
                target: Target::Strands,
                channel,
                kind: ActionKind::Hold(value.into()),
            }],
        }],
        palette_follow: None,
    }
}

#[test]
fn tick_publishes_frames_at_configured_rate() {
    let mut ticker = Ticker::new(hold_program(Channel::Energy, 0.75));
    ticker.set_rate_hz(30.0);

    let mut signals = SignalValues::default();
    signals.set(SignalId::CpuLoad, 1.0);

    let mut frames = Vec::new();
    for step in 0..90 {
        let now = step as f64 / 30.0;
        frames.push(ticker.tick(&signals, now));
    }

    assert_eq!(frames.len(), 90);
    assert!((ticker.rate_hz() - 30.0).abs() < 1e-9);
    for pair in frames.windows(2) {
        assert!(pair[1].time > pair[0].time, "time must advance");
    }
    assert_eq!(frames[89].values.len(), 6);
    assert!((frames[89].values[0] - 0.75).abs() < 1e-6);
    assert!((frames[89].time - 89.0 / 30.0).abs() < 1e-9);
}

#[test]
fn ticker_publishes_spin_phase() {
    let mut ticker = Ticker::new(Program::default());
    ticker.set_spin_hz(1.0);
    let signals = SignalValues::default();

    ticker.tick(&signals, 0.0);
    let frame = ticker.tick(&signals, 0.25);
    let expected = std::f32::consts::FRAC_PI_2;
    assert!(
        (frame.values[2] - expected).abs() < 1e-5,
        "phase channel should carry the spin: {:?}",
        frame.values
    );
}

#[test]
fn nobody_watching_means_fewer_frames() {
    let config = Config::default();
    let mut signals = SignalValues::default();
    assert_eq!(
        config.rate_for(&signals),
        config.rate_hz,
        "the user is here"
    );

    signals.set(SignalId::IdleSeconds, 0.2);
    assert_eq!(
        config.rate_for(&signals),
        config.rate_hz,
        "a short pause is not absence"
    );

    signals.set(SignalId::IdleSeconds, 0.5);
    assert_eq!(
        config.rate_for(&signals),
        config.idle_rate_hz,
        "ten minutes away"
    );

    signals.set(SignalId::IdleSeconds, 0.0);
    signals.set(SignalId::ScreenLocked, 1.0);
    assert_eq!(
        config.rate_for(&signals),
        config.idle_rate_hz,
        "a locked screen"
    );
    assert!(config.idle_rate_hz < config.rate_hz);
}

#[test]
fn an_old_config_file_still_loads() {
    // `idle_rate_hz` arrived later: a config written before it must not fail.
    let path = temp_path("old");
    std::fs::write(
        &path,
        r#"{"socket_path":"/tmp/x.sock","http_port":7676,"rate_hz":30.0,"spin_hz":0.05,"scene_path":null}"#,
    )
    .unwrap();
    let config = Config::load(&path);
    assert_eq!(config.idle_rate_hz, 2.0);
}
