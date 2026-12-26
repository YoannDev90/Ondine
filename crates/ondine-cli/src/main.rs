use clap::{Parser, Subcommand};
use ondine_cli::build::build_scene;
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
    }
}
