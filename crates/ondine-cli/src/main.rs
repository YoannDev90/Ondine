use clap::{Parser, Subcommand};
use ondine_cli::activate::activate;
use ondine_cli::build::build_scene;
use ondine_cli::preview::run_preview;
use ondine_cli::kwin::install as install_kwin;
use ondine_cli::signals::{run as run_signals, SignalsOptions};
use ondine_lang::{check, parse};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "ondine", version, about = "Ondine scene compiler and tools")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Parse and check a scene without building it
    Check { scene: PathBuf },
    /// Compile a scene into shader and manifest artifacts
    Build {
        scene: PathBuf,
        /// Generation counter written into the manifest
        #[arg(long, default_value_t = 0)]
        generation: u32,
        /// Output directory (defaults to `build/` next to the scene)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Build a scene into the directory the wallpaper reads, and make it current
    Activate {
        scene: PathBuf,
        /// Directory name under the data dir (defaults to the scene file name)
        #[arg(long)]
        name: Option<String>,
    },
    /// Install the KWin script that reports the active window
    InstallKwin,
    /// Check that Plasma, the daemon and the scene all line up
    Doctor {
        /// Exit 0 even when something is missing
        #[arg(long)]
        quiet: bool,
    },
    /// Print the signals the daemon feeds to scenes
    Signals {
        /// Keep refreshing until interrupted
        #[arg(long)]
        watch: bool,
        /// One JSON object per line instead of a table
        #[arg(long)]
        json: bool,
        /// Refresh period for --watch, in milliseconds
        #[arg(long, default_value_t = 1000)]
        interval: u64,
    },
    /// Render a scene offscreen into PNG frames, and optionally an MP4
    Preview {
        scene: PathBuf,
        /// Number of frames to write (at most 999)
        #[arg(long, default_value_t = 120)]
        frames: u32,
        /// Frames per second, also the rate of the synthetic signals
        #[arg(long, default_value_t = 30)]
        fps: u32,
        /// Render size, for example 1920x1080
        #[arg(long, default_value = "1920x1080")]
        size: String,
        /// Output directory (defaults to `preview/` next to the scene)
        #[arg(long)]
        out: Option<PathBuf>,
        /// Also encode an MP4 (`--to mp4`)
        #[arg(long, value_name = "KIND")]
        to: Option<String>,
    },
}

fn parse_size(value: &str) -> Result<(u32, u32), String> {
    let (width, height) = value
        .split_once(['x', 'X'])
        .ok_or_else(|| format!("expected WIDTHxHEIGHT, got `{value}`"))?;
    let width = width
        .trim()
        .parse::<u32>()
        .map_err(|_| format!("invalid width in `{value}`"))?;
    let height = height
        .trim()
        .parse::<u32>()
        .map_err(|_| format!("invalid height in `{value}`"))?;
    Ok((width, height))
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Check { scene } => {
            let source = match std::fs::read_to_string(&scene) {
                Ok(source) => source,
                Err(error) => {
                    eprintln!("{}: {error}", scene.display());
                    return ExitCode::FAILURE;
                }
            };
            let parsed = match parse(&source) {
                Ok(parsed) => parsed,
                Err(error) => {
                    eprintln!("{}:{error}", scene.display());
                    return ExitCode::FAILURE;
                }
            };
            match check(&parsed) {
                Ok(_) => {
                    println!("{}: ok", scene.display());
                    ExitCode::SUCCESS
                }
                Err(errors) => {
                    for error in errors {
                        eprintln!("{}:{error}", scene.display());
                    }
                    ExitCode::FAILURE
                }
            }
        }
        Command::Build {
            scene,
            generation,
            out,
        } => {
            let out_dir = out.unwrap_or_else(|| {
                scene
                    .parent()
                    .unwrap_or_else(|| std::path::Path::new("."))
                    .join("build")
            });
            match build_scene(&scene, &out_dir, generation) {
                Ok(artifacts) => {
                    println!("{}", artifacts.frag_qsb.display());
                    println!("{}", artifacts.layer_qml.display());
                    println!("{}", artifacts.manifest_json.display());
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{}: {error}", scene.display());
                    ExitCode::FAILURE
                }
            }
        }
        Command::Activate { scene, name } => match activate(&scene, name.as_deref()) {
            Ok(activation) => {
                println!("{}", activation.scene_dir.display());
                println!("{}", activation.link.display());
                println!("generation {}", activation.generation);
                println!("ondined reloads this scene within a second");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{}: {error}", scene.display());
                ExitCode::FAILURE
            }
        },
        Command::Doctor { quiet } => {
            let checks = ondine_cli::doctor::run();
            for check in &checks {
                let state = if check.is_ok() { "ok  " } else { "FAIL" };
                println!("{state} {:<12} {}", check.label, check.detail);
                if let Some(hint) = &check.hint {
                    println!("     {:<12} {hint}", "");
                }
            }
            if checks.iter().all(|check| check.is_ok()) {
                println!("\neverything is in place; if Plasma does not list Ondine, restart it:");
                println!("  systemctl --user restart plasma-plasmashell");
            }
            let failed = checks.iter().filter(|check| !check.is_ok()).count();
            if failed > 0 && !quiet {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            }
        }
        Command::InstallKwin => match install_kwin() {
            Ok(path) => {
                println!("{}", path.display());
                println!("enable \"Ondine focus\" in System Settings -> Window Management -> KWin Scripts");
                ExitCode::SUCCESS
            }
            Err(message) => {
                eprintln!("ondine install-kwin: {message}");
                ExitCode::FAILURE
            }
        },
        Command::Signals {
            watch,
            json,
            interval,
        } => match run_signals(&SignalsOptions {
            watch,
            json,
            interval_ms: interval,
        }) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("ondine signals: {message}");
                ExitCode::FAILURE
            }
        },
        Command::Preview {
            scene,
            frames,
            fps,
            size,
            out,
            to,
        } => {
            let out_dir = out.unwrap_or_else(|| {
                scene
                    .parent()
                    .unwrap_or_else(|| std::path::Path::new("."))
                    .join("preview")
            });
            let (width, height) = match parse_size(&size) {
                Ok(size) => size,
                Err(message) => {
                    eprintln!("{message}");
                    return ExitCode::FAILURE;
                }
            };
            let to_mp4 = match to.as_deref() {
                None => false,
                Some("mp4") => true,
                Some(other) => {
                    eprintln!("unknown `--to {other}`: only `mp4` is supported");
                    return ExitCode::FAILURE;
                }
            };
            match run_preview(&scene, &out_dir, frames, fps, (width, height), to_mp4) {
                Ok(report) => {
                    println!("{}", report.first_png.display());
                    println!("{} frames", report.frames_written);
                    if let Some(mp4) = report.mp4 {
                        println!("{}", mp4.display());
                    }
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{}: {error}", scene.display());
                    ExitCode::FAILURE
                }
            }
        }
    }
}
