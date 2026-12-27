use ondine_lang::ir::SignalId;
use std::process::Command;

#[test]
fn signals_prints_every_channel_as_json() {
    let output = Command::new(env!("CARGO_BIN_EXE_ondine"))
        .args(["signals", "--json"])
        .output()
        .expect("runs ondine");
    assert!(output.status.success(), "exit {:?}", output.status);

    let text = String::from_utf8(output.stdout).expect("utf-8");
    let line = text.trim();
    assert!(line.starts_with('{') && line.ends_with('}'), "{line}");

    let body = line.trim_start_matches('{').trim_end_matches('}');
    let pairs: Vec<(&str, f64)> = body
        .split(',')
        .map(|pair| {
            let (name, value) = pair.split_once(':').expect("name:value");
            (
                name.trim_matches('"'),
                value.parse::<f64>().expect("number"),
            )
        })
        .collect();

    assert_eq!(pairs.len(), SignalId::COUNT, "one entry per signal");
    for signal in SignalId::ALL {
        let (_, value) = pairs
            .iter()
            .find(|(name, _)| *name == signal.name())
            .unwrap_or_else(|| panic!("{} missing from {line}", signal.name()));
        assert!(
            (0.0..=1.0).contains(value),
            "{} is {value}, outside 0..1",
            signal.name()
        );
    }
}

#[test]
fn signals_table_names_every_source() {
    let output = Command::new(env!("CARGO_BIN_EXE_ondine"))
        .arg("signals")
        .output()
        .expect("runs ondine");
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("utf-8");
    for signal in SignalId::ALL {
        assert!(text.contains(signal.name()), "{} missing", signal.name());
        assert!(
            text.contains(signal.describe()),
            "{} description missing",
            signal.name()
        );
    }
}
