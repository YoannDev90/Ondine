use clap::{Parser, Subcommand};
use ondine_cli::activate::activate;
use ondine_cli::build::{build_scene, BuildError};
use ondine_cli::combine::{
    catalogue, catalogue_json, catalogue_table, combine, recipes, CombineOptions,
};
use ondine_cli::kwin::install as install_kwin;
use ondine_cli::preview::run_preview;
use ondine_cli::report;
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
enum ScenesAction {
    /// Build every shipped scene into the data dir, with a thumbnail
    Install {
        /// Rebuild and re-render scenes that are already there
        #[arg(long)]
        force: bool,
        /// Skip the thumbnail render, which needs a QML runtime
        #[arg(long)]
        no_preview: bool,
    },
    /// Re-render the thumbnail of an installed scene
    Preview {
        /// Scene name, as listed by `ondine scenes`
        name: String,
    },
}

#[derive(Subcommand)]
// Combine carries a flag per layer, which outweighs the other variants.
#[allow(clippy::large_enum_variant)]
enum Command {
    /// Parse and check a scene without building it
    Check {
        scene: PathBuf,
        /// Print the diagnostics as JSON, one object per problem
        #[arg(long)]
        json: bool,
    },
    /// Print the fragment shader a scene compiles to, without qsb
    Glsl {
        scene: PathBuf,
        /// Write to a file instead of stdout
        #[arg(long)]
        out: Option<PathBuf>,
    },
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
        /// Skip the thumbnail the wallpaper selector shows
        #[arg(long)]
        no_preview: bool,
    },
    /// Install the KWin script that reports the active window
    InstallKwin,
    /// Pull, rebuild and reinstall from the checkout this package was built from
    Update {
        /// Passed to scripts/update.sh: `--dry-run`, `--branch NAME`
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Check that Plasma, the daemon and the scene all line up
    Doctor {
        /// Exit 0 even when something is missing
        #[arg(long)]
        quiet: bool,
    },
    /// List the scenes installed for the wallpaper selector
    Scenes {
        #[command(subcommand)]
        action: Option<ScenesAction>,
    },
    /// List the ready-made pieces a scene can be built from
    Presets {
        /// Only one kind: bars, lines, sky, ripples, caustics, smokes, crystals,
        /// oceans, palette, mood or scene
        #[arg(long)]
        kind: Option<String>,
        /// One JSON array instead of a table
        #[arg(long)]
        json: bool,
    },
    /// Build a scene out of ready-made pieces
    Combine {
        /// Start from a shipped scene: see `ondine presets`
        #[arg(long)]
        recipe: Option<String>,
        /// Bars piece, or `none` for a scene with no central motif
        #[arg(long)]
        bars: Option<String>,
        /// Lines piece, or `none`
        #[arg(long)]
        lines: Option<String>,
        /// Sky piece, or `none`
        #[arg(long)]
        sky: Option<String>,
        /// Ripple piece: drops spreading on a surface, or `none`
        #[arg(long)]
        ripple: Option<String>,
        /// Caustic piece: the light web under a moving surface, or `none`
        #[arg(long)]
        caustic: Option<String>,
        /// Smoke piece: a drifting volume, or `none`
        #[arg(long)]
        smoke: Option<String>,
        /// Crystal piece: jittered cells with lit edges, or `none`
        #[arg(long)]
        crystal: Option<String>,
        /// Ocean piece: a sea in perspective, or `none`
        #[arg(long)]
        ocean: Option<String>,
        /// Aurora piece: curtains of light, or `none`
        #[arg(long)]
        aurora: Option<String>,
        /// Moon piece: a disc whose lit limb follows the phase, or `none`
        #[arg(long)]
        moon: Option<String>,
        /// Precipitation piece: rain or snow, or `none`
        #[arg(long)]
        precip: Option<String>,
        /// Ridge piece: layers of hills, or `none`
        #[arg(long)]
        ridge: Option<String>,
        /// Bolt piece: lightning, or `none`
        #[arg(long)]
        bolt: Option<String>,
        /// Palette piece (default: mint)
        #[arg(long)]
        palette: Option<String>,
        /// Mood piece (default: live)
        #[arg(long)]
        mood: Option<String>,
        /// Scene name, also the file name
        #[arg(long)]
        name: Option<String>,
        /// Where to write it (default: the data dir, under composed/)
        #[arg(long)]
        out: Option<PathBuf>,
        /// Build it and make it the current wallpaper
        #[arg(long)]
        activate: bool,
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
        Command::Glsl { scene, out } => {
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
                    report::print(&scene, &source, &[error]);
                    return ExitCode::FAILURE;
                }
            };
            let checked = match check(&parsed) {
                Ok(checked) => checked,
                Err(errors) => {
                    report::print(&scene, &source, &errors);
                    return ExitCode::FAILURE;
                }
            };
            let generated =
                ondine_lang::codegen::codegen(&checked, &ondine_lang::scene_hash(&source));
            match out {
                Some(path) => {
                    if let Err(error) = std::fs::write(&path, &generated.glsl) {
                        eprintln!("{}: {error}", path.display());
                        return ExitCode::FAILURE;
                    }
                }
                None => print!("{}", generated.glsl),
            }
            ExitCode::SUCCESS
        }
        Command::Check { scene, json } => {
            let source = match std::fs::read_to_string(&scene) {
                Ok(source) => source,
                Err(error) => {
                    eprintln!("{}: {error}", scene.display());
                    return ExitCode::FAILURE;
                }
            };
            // A scene that does not parse has one problem worth reporting: the
            // parser cannot know what the rest of the file meant.
            let errors = match parse(&source) {
                Ok(parsed) => check(&parsed).err().unwrap_or_default(),
                Err(error) => vec![error],
            };
            if json {
                println!("{}", report::json(&scene, &errors));
            } else if errors.is_empty() {
                println!("{}: ok", scene.display());
            } else {
                report::print(&scene, &source, &errors);
            }
            if errors.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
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
                Err(BuildError::Lang(errors)) => {
                    let source = std::fs::read_to_string(&scene).unwrap_or_default();
                    report::print(&scene, &source, &errors);
                    ExitCode::FAILURE
                }
                Err(error) => {
                    eprintln!("{}: {error}", scene.display());
                    ExitCode::FAILURE
                }
            }
        }
        Command::Scenes { action } => match action {
            None => match ondine_cli::scenes::installed() {
                Ok(scenes) if scenes.is_empty() => {
                    println!(
                        "no scene installed yet: run `ondine scenes install` to add the {} shipped scenes",
                        ondine_lang::presets::RECIPES.len()
                    );
                    ExitCode::SUCCESS
                }
                Ok(scenes) => {
                    for scene in scenes {
                        let preview = scene
                            .preview
                            .as_ref()
                            .map(|path| path.display().to_string())
                            .unwrap_or_else(|| "no thumbnail".to_string());
                        println!("{:<12} {}", scene.name, preview);
                    }
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("ondine scenes: {error}");
                    ExitCode::FAILURE
                }
            },
            Some(ScenesAction::Install { force, no_preview }) => {
                let options = ondine_cli::scenes::InstallOptions { force, no_preview };
                match ondine_cli::scenes::install(&options) {
                    Ok(installed) => {
                        println!(
                            "{} scenes installed, {} built, {} thumbnails",
                            installed.scenes.len(),
                            installed.built,
                            installed.previews
                        );
                        // One unusable renderer fails every scene the same way:
                        // say it once, then count the rest.
                        if let Some((first, rest)) = installed.preview_failures.split_first() {
                            eprintln!("thumbnail skipped: {first}");
                            if !rest.is_empty() {
                                eprintln!(
                                    "thumbnail skipped for {} more scenes, same reason",
                                    rest.len()
                                );
                            }
                        }
                        ExitCode::SUCCESS
                    }
                    Err(error) => {
                        eprintln!("ondine scenes install: {error}");
                        ExitCode::FAILURE
                    }
                }
            }
            Some(ScenesAction::Preview { name }) => {
                let root = match ondine_cli::scenes::scenes_root() {
                    Ok(root) => root,
                    Err(error) => {
                        eprintln!("ondine scenes preview: {error}");
                        return ExitCode::FAILURE;
                    }
                };
                match ondine_cli::scenes::render_preview(&root.join(&name)) {
                    Ok(path) => {
                        println!("{}", path.display());
                        ExitCode::SUCCESS
                    }
                    Err(error) => {
                        eprintln!("ondine scenes preview: {error}");
                        ExitCode::FAILURE
                    }
                }
            }
        },
        Command::Presets { kind, json } => {
            if json {
                println!("{}", catalogue_json());
                return ExitCode::SUCCESS;
            }
            let table = catalogue_table();
            match kind.as_deref() {
                None => print!("{table}"),
                Some(kind) => {
                    let rows: Vec<_> = catalogue()
                        .into_iter()
                        .chain(recipes())
                        .filter(|row| row.kind == kind)
                        .collect();
                    if rows.is_empty() {
                        eprintln!(
                            "unknown kind `{kind}`: use bars, lines, sky, ripples, caustics, smokes, crystals, oceans, auroras, moons, precip, ridges, bolts, palette, mood or scene"
                        );
                        return ExitCode::FAILURE;
                    }
                    for row in rows {
                        println!("{:<10} {}", row.name, row.summary);
                    }
                }
            }
            ExitCode::SUCCESS
        }
        Command::Combine {
            recipe,
            bars,
            lines,
            sky,
            ripple,
            caustic,
            smoke,
            crystal,
            ocean,
            aurora,
            moon,
            precip,
            ridge,
            bolt,
            palette,
            mood,
            name,
            out,
            activate: activate_now,
        } => {
            let options = CombineOptions {
                recipe,
                bars,
                lines,
                sky,
                ripple,
                caustic,
                smoke,
                crystal,
                ocean,
                aurora,
                moon,
                precip,
                ridge,
                bolt,
                palette,
                mood,
                name,
                out,
                activate: activate_now,
            };
            match combine(&options) {
                Ok(combined) => {
                    println!("{}", combined.path.display());
                    if let Some(activation) = combined.activation {
                        println!("{}", activation.link.display());
                    }
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("ondine combine: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::Activate {
            scene,
            name,
            no_preview,
        } => match activate(&scene, name.as_deref()) {
            Ok(activation) => {
                println!("{}", activation.scene_dir.display());
                println!("{}", activation.link.display());
                println!("generation {}", activation.generation);
                if !no_preview {
                    // A missing thumbnail is cosmetic: the wallpaper selector
                    // draws a name-only tile, so a render failure is a note.
                    match ondine_cli::scenes::render_preview(&activation.scene_dir) {
                        Ok(path) => println!("{}", path.display()),
                        Err(error) => eprintln!("thumbnail skipped: {error}"),
                    }
                }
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
        Command::Update { args } => {
            let cwd = std::env::current_dir().unwrap_or_default();
            match ondine_cli::update::run(&cwd, &args) {
                // `run` only returns when it could not hand over.
                Err(message) => {
                    eprintln!("ondine update: {message}");
                    ExitCode::FAILURE
                }
                Ok(()) => ExitCode::SUCCESS,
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
