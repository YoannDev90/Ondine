//! `ondine signals`: show what the daemon feeds a scene right now.

use ondine_lang::ir::SignalId;
use ondine_signals::Sampler;
use std::io::Write;
use std::time::Duration;

pub struct SignalsOptions {
    pub watch: bool,
    pub json: bool,
    pub interval_ms: u64,
}

/// One-shot reads take two samples 200 ms apart, because `cpu.load` and the
/// network rates are deltas between two snapshots.
const PRIMING_DELAY: Duration = Duration::from_millis(200);

pub fn run(options: &SignalsOptions) -> Result<(), String> {
    let mut sampler = Sampler::new();
    sampler.poll();
    std::thread::sleep(PRIMING_DELAY);

    let mut stdout = std::io::stdout().lock();
    loop {
        let values = sampler.poll();
        let text = if options.json {
            json_line(&values)
        } else {
            table(&values)
        };
        let frame = if options.watch {
            format!("\x1b[2J\x1b[H{text}")
        } else {
            text
        };
        if writeln!(stdout, "{frame}")
            .and_then(|()| stdout.flush())
            .is_err()
        {
            return Ok(());
        }
        if !options.watch {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(options.interval_ms.max(100)));
    }
}

fn json_line(values: &ondine_vm::SignalValues) -> String {
    let fields: Vec<String> = SignalId::ALL
        .iter()
        .map(|signal| format!("\"{}\":{:.4}", signal.name(), values.get(*signal)))
        .collect();
    format!("{{{}}}", fields.join(","))
}

fn table(values: &ondine_vm::SignalValues) -> String {
    SignalId::ALL
        .iter()
        .map(|signal| {
            format!(
                "{:<18} {:>6.3}   {}",
                signal.name(),
                values.get(*signal),
                signal.describe()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
