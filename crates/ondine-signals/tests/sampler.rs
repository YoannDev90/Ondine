use ondine_lang::ir::SignalId;
use ondine_signals::Sampler;

#[test]
fn poll_reads_the_real_machine() {
    let mut sampler = Sampler::new();
    sampler.poll();
    std::thread::sleep(std::time::Duration::from_millis(120));
    let values = sampler.poll();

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
