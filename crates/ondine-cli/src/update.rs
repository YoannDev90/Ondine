//! `ondine update`: hand over to the update script of a checkout.
//!
//! The package ships the binaries, not the sources, so the command looks for a
//! clone instead of guessing where it is.

use std::path::{Path, PathBuf};

pub const CHECKOUT_ENV: &str = "ONDINE_CHECKOUT";

/// A directory we can update: the package recipe, the script, and the git
/// metadata `git pull` needs.
pub fn is_checkout(dir: &Path) -> bool {
    dir.join("packaging/PKGBUILD").is_file()
        && dir.join("scripts/update.sh").is_file()
        && dir.join(".git").exists()
}

/// Where to look, most specific first. The working directory is last so that
/// running the command inside a clone finds that clone.
pub fn candidates(cwd: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(set) = std::env::var_os(CHECKOUT_ENV).filter(|value| !value.is_empty()) {
        dirs.push(PathBuf::from(set));
    }
    if let Some(home) = std::env::var_os("HOME") {
        let home = PathBuf::from(home);
        dirs.push(home.join("Ondine"));
        dirs.push(home.join("ondine"));
        dirs.push(home.join(".local/share/ondine/checkout"));
    }
    dirs.push(cwd.to_path_buf());
    dirs
}

pub fn find(cwd: &Path) -> Option<PathBuf> {
    candidates(cwd).into_iter().find(|dir| is_checkout(dir))
}

/// Replace this process with the script, so sudo and the terminal behave as if
/// the user had run it: an update asks for a password.
pub fn run(cwd: &Path, args: &[String]) -> Result<(), String> {
    let root = find(cwd).ok_or_else(|| {
        let looked = candidates(cwd)
            .iter()
            .map(|dir| dir.display().to_string())
            .collect::<Vec<_>>()
            .join(", ");
        format!("no checkout found (looked in {looked}); set {CHECKOUT_ENV}=/path/to/Ondine")
    })?;
    let script = root.join("scripts/update.sh");
    let error = std::os::unix::process::CommandExt::exec(
        std::process::Command::new("sh").arg(&script).args(args),
    );
    Err(format!("{}: {error}", script.display()))
}
