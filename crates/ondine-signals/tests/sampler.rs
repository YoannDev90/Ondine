use ondine_lang::ir::SignalId;
use ondine_signals::Sampler;

#[test]
fn poll_reads_the_real_machine() {
    let mut sampler = Sampler::new();
    sampler.poll(None);
    // Burn CPU for a moment so the /proc/stat delta cannot be all idle ticks.
    let until = std::time::Instant::now() + std::time::Duration::from_millis(200);
    let mut spin = 0_u64;
    while std::time::Instant::now() < until {
        spin = spin.wrapping_add(1);
        std::hint::black_box(spin);
    }
    let values = sampler.poll(None);

    for signal in SignalId::ALL {
        let value = values.get(signal);
        assert!(
            (0.0..=1.0).contains(&value),
            "{} is {value}, outside 0..1",
            signal.name()
        );
    }
    assert!(values.get(SignalId::RamUsed) > 0.0, "no memory in use");
    assert!(values.get(SignalId::DiskUsed) > 0.0, "no disk in use");
    assert!(
        values.get(SignalId::CpuLoad) > 0.0,
        "cpu idle while polling"
    );
    assert!(
        values.get(SignalId::TimeDay) > 0.0,
        "time.day must not be midnight in this run"
    );
}

#[test]
fn every_signal_has_a_description_and_unique_name() {
    let mut names: Vec<&str> = SignalId::ALL.iter().map(|signal| signal.name()).collect();
    names.sort_unstable();
    let count = names.len();
    names.dedup();
    assert_eq!(names.len(), count, "duplicate signal name");

    for signal in SignalId::ALL {
        assert!(
            !signal.describe().is_empty(),
            "{} has no description",
            signal.name()
        );
        assert_eq!(SignalId::from_name(signal.name()), Some(signal));
        assert!(signal.index() < SignalId::COUNT);
    }
}

#[test]
fn a_flick_reports_speed_and_a_still_pointer_settles() {
    let mut sampler = Sampler::new();
    let still = |x: f64| ondine_signals::PointerSample {
        x,
        y: 0.5,
        active: true,
    };

    let values = sampler.poll(Some(still(0.2)));
    assert_eq!(values.get(SignalId::PointerX), 0.2);
    assert_eq!(values.get(SignalId::PointerY), 0.5);
    assert_eq!(values.get(SignalId::PointerActive), 1.0);
    assert_eq!(
        values.get(SignalId::PointerSpeed),
        0.0,
        "one sample cannot tell a speed"
    );

    // Crossing most of the screen between two polls is fast.
    let values = sampler.poll(Some(still(0.9)));
    assert!(
        values.get(SignalId::PointerSpeed) > 0.5,
        "speed {} after a jump",
        values.get(SignalId::PointerSpeed)
    );

    // Standing still long enough lets the speed fall back to rest.
    std::thread::sleep(std::time::Duration::from_millis(700));
    let values = sampler.poll(Some(still(0.9)));
    assert!(
        values.get(SignalId::PointerSpeed) < 0.2,
        "speed {} while still",
        values.get(SignalId::PointerSpeed)
    );
}

#[test]
fn an_inactive_pointer_stops_moving_and_reports_no_speed() {
    let mut sampler = Sampler::new();
    sampler.poll(Some(ondine_signals::PointerSample {
        x: 0.70,
        y: 0.40,
        active: true,
    }));
    let values = sampler.poll(Some(ondine_signals::PointerSample {
        x: 0.70,
        y: 0.40,
        active: false,
    }));

    assert_eq!(values.get(SignalId::PointerActive), 0.0);
    assert_eq!(values.get(SignalId::PointerSpeed), 0.0);
    assert_eq!(
        values.get(SignalId::PointerX),
        0.70,
        "the last position is kept, so nothing jumps when a window opens"
    );
}

#[test]
fn pointer_speed_is_normalised_and_guards_a_zero_interval() {
    use ondine_signals::{pointer_speed, POINTER_FULL_SPEED};
    assert_eq!(pointer_speed((0.0, 0.0), (1.0, 0.0), 0.0), 0.0);
    assert_eq!(pointer_speed((0.0, 0.0), (1.0, 0.0), -1.0), 0.0);
    // One screen width in half a second is exactly full scale.
    let half = 1.0 / (2.0 * POINTER_FULL_SPEED);
    assert!((pointer_speed((0.0, 0.0), (1.0, 0.0), half) - 1.0).abs() < 1e-9);
    // Nothing moves, nothing reports.
    assert_eq!(pointer_speed((0.5, 0.5), (0.5, 0.5), 0.016), 0.0);
}
