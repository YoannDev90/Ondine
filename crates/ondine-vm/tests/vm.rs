use ondine_lang::ir::{
    ActionKind, Channel, CompiledAction, CompiledRule, Ease, Program, SignalId, Target, Trigger,
};
use ondine_vm::{SignalValues, Vm};

fn pulse(value: f64, decay_s: f64, ease: Ease) -> CompiledAction {
    CompiledAction {
        target: Target::Strands,
        channel: Channel::Energy,
        kind: ActionKind::Push {
            value: value.into(),
            decay_s,
            ease,
        },
    }
}

fn rule(source: SignalId, threshold: Option<f64>, actions: Vec<CompiledAction>) -> CompiledRule {
    CompiledRule {
        trigger: Trigger::Value {
            value: ondine_lang::ir::Formula::Signal(source),
            condition: threshold.map(|t| (ondine_lang::ast::CmpOp::Gt, t)),
        },
        actions,
    }
}

fn program(rules: Vec<CompiledRule>) -> Program {
    Program {
        lets: Vec::new(),
        rules,
        palette_follow: None,
    }
}

fn signals(cpu: f64, ram: f64) -> SignalValues {
    let mut values = SignalValues::default();
    values.set(SignalId::CpuLoad, cpu);
    values.set(SignalId::RamUsed, ram);
    values
}

#[test]
fn pulse_rises_and_decays() {
    let mut vm = Vm::new(program(vec![rule(
        SignalId::CpuLoad,
        Some(0.5),
        vec![pulse(0.15, 0.5, Ease::Linear)],
    )]));
    let high = signals(1.0, 0.0);

    vm.step(&high, 0.0);
    assert!(
        (vm.snapshot()[0] - 0.15).abs() < 1e-9,
        "{:?}",
        vm.snapshot()
    );

    vm.step(&high, 0.25);
    assert!(
        (vm.snapshot()[0] - 0.075).abs() < 1e-9,
        "{:?}",
        vm.snapshot()
    );

    vm.step(&high, 0.5);
    assert!(vm.snapshot()[0].abs() < 1e-9, "{:?}", vm.snapshot());

    vm.step(&high, 0.6);
    assert!(vm.snapshot()[0].abs() < 1e-9, "{:?}", vm.snapshot());
}

#[test]
fn threshold_gates_trigger() {
    let mut vm = Vm::new(program(vec![rule(
        SignalId::CpuLoad,
        Some(0.5),
        vec![pulse(1.0, 1.0, Ease::Linear)],
    )]));
    vm.step(&signals(0.2, 0.0), 0.0);
    vm.step(&signals(0.4, 0.0), 0.1);
    assert_eq!(vm.snapshot()[0], 0.0);
}

#[test]
fn does_not_retrigger_while_high() {
    let mut vm = Vm::new(program(vec![rule(
        SignalId::CpuLoad,
        Some(0.5),
        vec![pulse(0.15, 0.5, Ease::Linear)],
    )]));

    vm.step(&signals(1.0, 0.0), 0.0);
    vm.step(&signals(1.0, 0.0), 0.4);
    let decaying = vm.snapshot()[0];
    assert!(
        decaying > 0.0 && decaying < 0.05,
        "kept decaying: {decaying}"
    );

    vm.step(&signals(0.0, 0.0), 0.45);
    vm.step(&signals(1.0, 0.0), 0.5);
    assert!(
        (vm.snapshot()[0] - 0.15).abs() < 1e-9,
        "{:?}",
        vm.snapshot()
    );
}

#[test]
fn hold_overrides_pulse() {
    let mut vm = Vm::new(program(vec![
        rule(
            SignalId::CpuLoad,
            Some(0.5),
            vec![pulse(0.15, 5.0, Ease::Linear)],
        ),
        rule(
            SignalId::RamUsed,
            Some(0.5),
            vec![CompiledAction {
                target: Target::Strands,
                channel: Channel::Energy,
                kind: ActionKind::Hold(0.6.into()),
            }],
        ),
    ]));

    vm.step(&signals(1.0, 0.0), 0.0);
    assert!((vm.snapshot()[0] - 0.15).abs() < 1e-9);

    vm.step(&signals(1.0, 1.0), 0.1);
    assert!((vm.snapshot()[0] - 0.6).abs() < 1e-9);

    vm.step(&signals(1.0, 1.0), 0.2);
    assert!((vm.snapshot()[0] - 0.6).abs() < 1e-9);
}

#[test]
fn release_clears_channel() {
    let mut vm = Vm::new(program(vec![
        rule(
            SignalId::CpuLoad,
            Some(0.5),
            vec![CompiledAction {
                target: Target::Strands,
                channel: Channel::Energy,
                kind: ActionKind::Hold(0.6.into()),
            }],
        ),
        rule(
            SignalId::RamUsed,
            Some(0.5),
            vec![CompiledAction {
                target: Target::Strands,
                channel: Channel::Energy,
                kind: ActionKind::Release,
            }],
        ),
    ]));

    vm.step(&signals(1.0, 0.0), 0.0);
    assert!((vm.snapshot()[0] - 0.6).abs() < 1e-9);
    vm.step(&signals(1.0, 1.0), 0.1);
    assert_eq!(vm.snapshot()[0], 0.0);
}

#[test]
fn snapshot_has_six_channels() {
    let vm = Vm::new(Program::default());
    assert_eq!(vm.snapshot().len(), 6);
    assert_eq!(vm.snapshot(), [0.0; 6]);
}

#[test]
fn spread_channel_is_independent() {
    let mut vm = Vm::new(program(vec![CompiledRule {
        trigger: Trigger::Value {
            value: ondine_lang::ir::Formula::Signal(SignalId::CpuLoad),
            condition: Some((ondine_lang::ast::CmpOp::Gt, 0.5)),
        },
        actions: vec![CompiledAction {
            target: Target::Strands,
            channel: Channel::Spread,
            kind: ActionKind::Push {
                value: 0.3.into(),
                decay_s: 1.0,
                ease: Ease::Linear,
            },
        }],
    }]));

    vm.step(&signals(1.0, 0.0), 0.0);
    let snapshot = vm.snapshot();
    assert!((snapshot[3] - 0.3).abs() < 1e-9, "{snapshot:?}");
    assert_eq!(snapshot[0], 0.0);
}

#[test]
fn phase_advances_with_spin() {
    let mut vm = Vm::new(Program::default());
    vm.set_spin(1.0);
    let start = vm.phase();
    vm.step(&signals(0.0, 0.0), 0.25);
    let delta = (vm.phase() - start).abs();
    assert!(
        (delta - std::f64::consts::FRAC_PI_2).abs() < 1e-6,
        "{delta}"
    );
}

#[test]
fn a_live_value_follows_the_signal_it_names() {
    // `hold(weather.wind * 2)` has to move with the wind, not freeze at the
    // value it happened to have when the rule fired.
    let program = Program {
        lets: vec![(
            "gust".to_string(),
            ondine_lang::ir::Formula::Binary(
                ondine_lang::ast::Op::Mul,
                Box::new(ondine_lang::ir::Formula::Signal(SignalId::WeatherWind)),
                Box::new(ondine_lang::ir::Formula::Lit(2.0)),
            ),
        )],
        rules: vec![CompiledRule {
            trigger: Trigger::Value {
                value: ondine_lang::ir::Formula::Signal(SignalId::CpuLoad),
                condition: Some((ondine_lang::ast::CmpOp::Gt, 0.5)),
            },
            actions: vec![CompiledAction {
                target: Target::Strands,
                channel: Channel::Reach,
                kind: ActionKind::Hold(ondine_lang::ir::Value::Formula(
                    ondine_lang::ir::Formula::Let("gust".to_string()),
                )),
            }],
        }],
        palette_follow: None,
    };
    let mut vm = Vm::new(program);
    let mut signals = SignalValues::default();
    signals.set(SignalId::CpuLoad, 1.0);
    signals.set(SignalId::WeatherWind, 0.25);
    vm.step(&signals, 0.0);
    assert!((vm.snapshot()[Channel::Reach.index()] - 0.5).abs() < 1e-9);

    signals.set(SignalId::WeatherWind, 0.5);
    vm.step(&signals, 0.1);
    assert!((vm.snapshot()[Channel::Reach.index()] - 1.0).abs() < 1e-9);
}

#[test]
fn every_fires_on_its_period_and_only_once_per_period() {
    let mut pulses = 0;
    let program = Program {
        lets: Vec::new(),
        rules: vec![CompiledRule {
            trigger: Trigger::Every { period_s: 2.0 },
            actions: vec![pulse(0.5, 0.5, Ease::Linear)],
        }],
        palette_follow: None,
    };
    let mut vm = Vm::new(program);
    let signals = SignalValues::default();
    let mut last = 0.0;
    for step in 0..120 {
        let now = step as f64 * (1.0 / 30.0);
        vm.step(&signals, now);
        let energy = vm.snapshot()[Channel::Energy.index()];
        if energy > 0.0 && last == 0.0 {
            pulses += 1;
        }
        last = energy;
    }
    // Four seconds of clock at a two second period: the first fire, then one
    // at 2 s. Every rule fires as soon as it can, so a scene is alive at once.
    assert_eq!(pulses, 2, "fired {pulses} times in 4 s");
}

const LET_SCENE: &str = r##"
scene "t" {
  background: #0a0d12
  palette: [ #ffffff, #00c8a0 ]
  center: (0.5, 0.5)
  strands 4 as s {
    radius: 0.06
    sweep: 1.0
    reach: 0.3
    width: 0.004
    color: palette[0.5]
  }
}
let heat = cpu.load * 0.5 + audio.bass * 0.5
on heat > 0.4 { s.pulse(0.5, over: 2s) }
"##;

#[test]
fn a_let_threshold_fires_on_its_own_edge() {
    let program = ondine_lang::check(&ondine_lang::parse(LET_SCENE).expect("parses"))
        .expect("checks")
        .program;
    let mut vm = Vm::new(program);

    vm.step(&signals(0.0, 0.0), 0.0);
    assert_eq!(vm.snapshot()[Channel::Energy.index()], 0.0);

    vm.step(&signals(1.0, 0.0), 0.1);
    let fired = vm.snapshot()[Channel::Energy.index()];
    assert!(fired > 0.0, "the let crossed its threshold, energy={fired}");

    vm.step(&signals(1.0, 0.0), 1.0);
    let held = vm.snapshot()[Channel::Energy.index()];
    assert!(held < fired, "a rising edge fires once: {held} vs {fired}");

    vm.step(&signals(0.0, 0.0), 1.1);
    vm.step(&signals(1.0, 0.0), 1.2);
    let again = vm.snapshot()[Channel::Energy.index()];
    assert!(again > 0.0, "a second edge fires again, energy={again}");
}

fn palette_program() -> Program {
    let mut program = program(Vec::new());
    program.lets.push((
        "mood".to_string(),
        ondine_lang::ir::Formula::Binary(
            ondine_lang::ast::Op::Mul,
            Box::new(ondine_lang::ir::Formula::Signal(SignalId::CpuLoad)),
            Box::new(ondine_lang::ir::Formula::Lit(0.5)),
        ),
    ));
    program.palette_follow = Some(ondine_lang::ir::Formula::Let("mood".to_string()));
    program
}

#[test]
fn a_following_palette_reads_its_value_every_tick() {
    let mut vm = Vm::new(palette_program());
    vm.step(&signals(0.8, 0.0), 0.0);
    assert!((vm.palette() - 0.4).abs() < 1e-9);
    vm.step(&signals(0.2, 0.0), 0.1);
    assert!((vm.palette() - 0.1).abs() < 1e-9);
}

#[test]
fn a_palette_with_nothing_to_follow_stays_in_the_middle() {
    let mut vm = Vm::new(program(Vec::new()));
    vm.step(&signals(1.0, 1.0), 0.0);
    assert_eq!(vm.palette(), 0.5);
}
