use ondine_lang::codegen::codegen;
use ondine_lang::{check, parse, scene_hash, LangDiagnostic};
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct Artifacts {
    pub hash: String,
    pub frag_qsb: PathBuf,
    pub layer_qml: PathBuf,
    pub manifest_json: PathBuf,
}

#[derive(Debug)]
pub enum BuildError {
    Lang(Vec<LangDiagnostic>),
    QsbMissing,
    QsbFailed { status: i32, stderr: String },
    Io(std::io::Error),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::Lang(errors) => {
                let rendered: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
                write!(f, "{}", rendered.join("\n"))
            }
            BuildError::QsbMissing => write!(
                f,
                "qsb not found: install qt6-shadertools (Arch: pacman -S qt6-shadertools) or set $QSB"
            ),
            BuildError::QsbFailed { status, stderr } => {
                write!(f, "qsb failed with status {status}: {stderr}")
            }
            BuildError::Io(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for BuildError {}

impl From<std::io::Error> for BuildError {
    fn from(error: std::io::Error) -> Self {
        BuildError::Io(error)
    }
}

pub fn find_qsb() -> Option<PathBuf> {
    if let Some(value) = std::env::var_os("QSB") {
        let candidate = PathBuf::from(value);
        return candidate.is_file().then_some(candidate);
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let candidate = dir.join("qsb");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let known = PathBuf::from("/usr/lib/qt6/bin/qsb");
    known.is_file().then_some(known)
}

/// `--qt6` names the Qt 6 target set, but only Qt 6.5's qsb and later accept
/// the flag. Asking the binary keeps one build path instead of two versions of
/// the generated shader.
fn knows_qt6(qsb: &Path) -> bool {
    match Command::new(qsb).arg("--help").output() {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            stdout.contains("--qt6") || stderr.contains("--qt6")
        }
        Err(_) => false,
    }
}

pub fn build_scene(src: &Path, out_dir: &Path, generation: u32) -> Result<Artifacts, BuildError> {
    let qsb = find_qsb();
    build_scene_with_qsb(src, out_dir, generation, qsb.as_deref())
}

pub fn build_scene_with_qsb(
    src: &Path,
    out_dir: &Path,
    generation: u32,
    qsb: Option<&Path>,
) -> Result<Artifacts, BuildError> {
    let source = std::fs::read_to_string(src)?;
    let scene = parse(&source).map_err(|error| BuildError::Lang(vec![error]))?;
    let checked = check(&scene).map_err(BuildError::Lang)?;

    let hash = scene_hash(&source);
    let generated = codegen(&checked, &hash);

    let qsb = qsb.ok_or(BuildError::QsbMissing)?;
    if !qsb.is_file() {
        return Err(BuildError::QsbMissing);
    }

    std::fs::create_dir_all(out_dir)?;
    let tmp_dir = out_dir.join(".tmp");
    std::fs::create_dir_all(&tmp_dir)?;
    let frag = tmp_dir.join(format!("field.{hash}.frag"));
    std::fs::write(&frag, &generated.glsl)?;

    let qsb_out = out_dir.join(format!("field.{hash}.frag.qsb"));
    let mut command = Command::new(qsb);
    if generated.glsl.contains("texelFetch") || generated.glsl.contains("texture") {
        // qsb bakes one source into every target by substitution, and the layer
        // roots read a texture grid: texelFetch, textureSize and texture() have
        // no GLSL ES 1.00 spelling. `--qt6` always asks for that target, so a
        // simulating scene names the set itself: what --qt6 gives, minus 100 es.
        command.args(["--glsl", "120,150,440", "--hlsl", "50", "--msl", "12"]);
    } else if knows_qt6(qsb) {
        command.arg("--qt6");
    } else {
        // What `--qt6` means; Qt 6.4's qsb rejects the flag itself.
        command.args(["--glsl", "100,120,150,440", "--hlsl", "50", "--msl", "12"]);
    }
    let output = command.arg("-o").arg(&qsb_out).arg(&frag).output()?;
    let _ = std::fs::remove_file(&frag);
    let _ = std::fs::remove_dir(&tmp_dir);

    if !output.status.success() {
        let _ = std::fs::remove_file(&qsb_out);
        return Err(BuildError::QsbFailed {
            status: output.status.code().unwrap_or(-1),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }
    if !qsb_out.is_file() {
        let _ = std::fs::remove_file(&qsb_out);
        return Err(BuildError::QsbFailed {
            status: 0,
            stderr: "qsb reported success but produced no output".to_string(),
        });
    }

    let layer_qml = out_dir.join(format!("layer.{hash}.qml"));
    std::fs::write(&layer_qml, &generated.layer_qml)?;

    let manifest_json = out_dir.join(format!("manifest.{hash}.json"));
    let manifest_text = generated.manifest.generation(generation).to_json();
    std::fs::write(&manifest_json, &manifest_text)?;

    // Stable pointer for hosts: a rename is atomic, so a reader either sees the
    // old generation or the new one, and a failed build never touches it.
    let pointer_tmp = out_dir.join(".manifest.json.tmp");
    std::fs::write(&pointer_tmp, &manifest_text)?;
    std::fs::rename(&pointer_tmp, out_dir.join("manifest.json"))?;

    Ok(Artifacts {
        hash,
        frag_qsb: qsb_out,
        layer_qml,
        manifest_json,
    })
}
