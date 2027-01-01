use clap::Parser;
use ondine_lang::ir::{CheckedScene, Program};
use ondine_lang::{check, parse};
use ondine_signals::{PointerSample, Sampler};
use ondined::config::{activated_scene, default_config_path, Config};
use ondined::focus::{spawn as spawn_focus, FocusState};
use ondined::serve::{serve_http, serve_unix, State};
use ondined::ticker::Ticker;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio::sync::{broadcast, watch};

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

struct Loaded {
    program: Program,
    scene_name: Option<String>,
    scene: Option<CheckedScene>,
}

fn load_program(path: Option<&PathBuf>) -> Result<Loaded, String> {
    let Some(path) = path else {
        return Ok(Loaded {
            program: Program::default(),
            scene_name: None,
            scene: None,
        });
    };
    let source =
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let scene = parse(&source).map_err(|error| format!("{}:{error}", path.display()))?;
    let name = scene.name.clone();
    let checked = check(&scene).map_err(|errors| {
        errors
            .iter()
            .map(|error| format!("{}:{error}", path.display()))
            .collect::<Vec<_>>()
            .join("\n")
    })?;
    Ok(Loaded {
        scene_name: Some(name),
        scene: Some(checked.clone()),
        program: checked.program,
    })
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

    // No `--scene` and no config means "run whatever `ondine activate` published".
    let mut source = config.scene_path.clone().or_else(activated_scene);
    let loaded = load_program(source.as_ref())?;
    let mut ticker = Ticker::new(loaded.program);
    if let Some(scene) = &loaded.scene {
        ticker.set_scene(scene);
    }
    ticker.set_rate_hz(config.rate_hz);
    ticker.set_spin_hz(config.spin_hz);
    let mut sampler = Sampler::new();
    if config.audio && !sampler.listen_to_audio() {
        eprintln!("ondined: cava is not installed, so the audio bands stay at zero");
    }
    let kwin = FocusState::default();

    let (frames_tx, frames_rx) = broadcast::channel(16);
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let state = Arc::new(Mutex::new(State {
        rate_hz: config.rate_hz,
        scene: loaded.scene_name,
        ..State::default()
    }));

    let socket_path = config.socket_path.clone();
    let socket_server = tokio::spawn({
        let shutdown = shutdown_rx.clone();
        async move { serve_unix(&socket_path, frames_rx, shutdown).await }
    });

    spawn_focus(kwin.clone());

    let http_server = tokio::spawn({
        let state = Arc::clone(&state);
        let shutdown = shutdown_rx.clone();
        let port = config.http_port;
        async move { serve_http(port, state, shutdown).await }
    });

    let mut interval = tokio::time::interval(config.interval(&ondine_vm::SignalValues::default()));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    let start = Instant::now();
    let mut stamp = source.as_ref().and_then(file_stamp);
    let mut last_watch = 0.0_f64;
    loop {
        tokio::select! {
            _ = interval.tick() => {}
            _ = tokio::signal::ctrl_c() => break,
        }
        let now = start.elapsed().as_secs_f64();
        if now - last_watch >= 1.0 {
            last_watch = now;
            if source.is_none() {
                source = activated_scene();
                if source.is_some() {
                    stamp = None;
                }
            }
            let fresh = source.as_ref().and_then(file_stamp);
            if fresh != stamp {
                match load_program(source.as_ref()) {
                    Ok(reloaded) => {
                        if let Some(name) = reloaded.scene_name {
                            state.lock().expect("state lock").scene = Some(name);
                        }
                        ticker.set_program(reloaded.program);
                        if let Some(scene) = &reloaded.scene {
                            ticker.set_scene(scene);
                        }
                        stamp = fresh;
                    }
                    Err(error) => eprintln!("ondined: keeping the previous scene: {error}"),
                }
            }
        }
        let mut signals = sampler.poll(kwin.pointer().map(|pointer| PointerSample {
            x: pointer.x,
            y: pointer.y,
            active: pointer.active,
        }));
        if kwin.take_change() {
            signals.set(ondine_lang::ir::SignalId::FocusChanged, 1.0);
        }
        // The rhythm follows the signals: a locked screen or a long absence
        // drops to the idle rate, and the next frame is scheduled from there.
        let rate = config.rate_for(&signals);
        ticker.set_rate_hz(rate);
        interval.reset_after(std::time::Duration::from_secs_f64(1.0 / rate));
        state.lock().expect("state lock").rate_hz = rate;

        let frame = ticker.tick(&signals, now);
        let _ = frames_tx.send(frame.clone());
        state.lock().expect("state lock").absorb(&frame);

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

    let _ = shutdown_tx.send(true);
    for server in [socket_server, http_server] {
        match server.await {
            Ok(Ok(())) => {}
            Ok(Err(error)) => eprintln!("ondined: server stopped: {error}"),
            Err(error) => eprintln!("ondined: server panicked: {error}"),
        }
    }
    let _ = std::fs::remove_file(&config.socket_path);
    Ok(())
}

/// Size and modification time, enough to notice a rewritten scene.
fn file_stamp(path: &PathBuf) -> Option<(u64, std::time::SystemTime)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.len(), meta.modified().ok()?))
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
