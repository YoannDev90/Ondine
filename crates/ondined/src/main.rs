use clap::Parser;
use ondine_lang::ir::Program;
use ondine_lang::{check, parse};
use ondined::config::{default_config_path, Config};
use ondined::signals::Sampler;
use ondined::ticker::Ticker;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Instant;

#[derive(Parser)]
#[command(name = "ondined", version, about = "Ondine signal daemon")]
struct Args {
    /// Config file (defaults to $XDG_CONFIG_HOME/ondine/config.json)
    #[arg(long)]
    config: Option<PathBuf>,
    /// Scene to evaluate (overrides the config)
    #[arg(long)]
    scene: Option<PathBuf>,
    /// Publish rate in Hz (1 to 90)
    #[arg(long)]
    rate: Option<f64>,
    /// Print each frame to stdout as JSON
    #[arg(long)]
    print: bool,
}

fn load_program(path: Option<&PathBuf>) -> Result<Program, String> {
    let Some(path) = path else {
        return Ok(Program::default());
    };
    let source =
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let scene = parse(&source).map_err(|error| format!("{}:{error}", path.display()))?;
    let checked = check(&scene).map_err(|errors| {
        errors
            .iter()
            .map(|error| format!("{}:{error}", path.display()))
            .collect::<Vec<_>>()
            .join("\n")
    })?;
    Ok(checked.program)
}

async fn run(args: Args) -> Result<(), String> {
    let config_path = args.config.unwrap_or_else(default_config_path);
    let mut config = Config::load(&config_path);
    if let Some(scene) = args.scene {
        config.scene_path = Some(scene);
    }
    if let Some(rate) = args.rate {
        config.rate_hz = rate;
    }
    config.normalise();

    let program = load_program(config.scene_path.as_ref())?;
    let mut ticker = Ticker::new(program);
    ticker.set_rate_hz(config.rate_hz);
    ticker.set_spin_hz(config.spin_hz);
    let mut sampler = Sampler::new();

    let mut interval = tokio::time::interval(config.interval());
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    let start = Instant::now();
    loop {
        tokio::select! {
            _ = interval.tick() => {}
            _ = tokio::signal::ctrl_c() => break,
        }
        let now = start.elapsed().as_secs_f64();
        let signals = sampler.poll();
        let frame = ticker.tick(&signals, now);
        if args.print {
            use std::io::Write;
            let mut stdout = std::io::stdout().lock();
            let line = format!(
                "{{\"t\":{:.4},\"v\":[{:.4},{:.4},{:.4},{:.4},{:.4},{:.4}]}}",
                frame.time,
                frame.values[0],
                frame.values[1],
                frame.values[2],
                frame.values[3],
                frame.values[4],
                frame.values[5]
            );
            if writeln!(stdout, "{line}").is_err() {
                break;
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args = Args::parse();
    let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
    match runtime.block_on(run(args)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("ondined: {message}");
            ExitCode::FAILURE
        }
    }
}
