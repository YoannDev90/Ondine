//! `ondine install-kwin`: puts the focus script where KWin looks for it.

use std::path::{Path, PathBuf};

const SCRIPT: &str = "ondine-focus";

/// Where the installed package keeps the script, then where a checkout does.
fn sources() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(dirs) = std::env::var_os("XDG_DATA_DIRS") {
        for dir in std::env::split_paths(&dirs) {
            candidates.push(dir.join("kwin/scripts").join(SCRIPT));
        }
    }
    candidates.push(PathBuf::from("/usr/share/kwin/scripts").join(SCRIPT));
    if let Some(root) = crate::preview::repo_root() {
        candidates.push(root.join("plasma/kwin").join(SCRIPT));
    }
    candidates
}

/// The script KWin will actually load: the one `install-kwin` copied, else the
/// packaged one, else the checkout's.
pub fn installed() -> Option<PathBuf> {
    destination()
        .ok()
        .filter(|path| path.is_dir())
        .or_else(source)
}

pub fn source() -> Option<PathBuf> {
    sources().into_iter().find(|path| path.is_dir())
}

pub fn destination() -> Result<PathBuf, String> {
    let data = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .ok_or_else(|| "neither XDG_DATA_HOME nor HOME is set".to_string())?;
    Ok(data.join("kwin/scripts").join(SCRIPT))
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|error| format!("{}: {error}", to.display()))?;
    let entries =
        std::fs::read_dir(from).map_err(|error| format!("{}: {error}", from.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let target = to.join(entry.file_name());
        if path.is_dir() {
            copy_dir(&path, &target)?;
        } else {
            std::fs::copy(&path, &target)
                .map_err(|error| format!("{}: {error}", target.display()))?;
        }
    }
    Ok(())
}

/// Returns the directory the script was written to.
pub fn install() -> Result<PathBuf, String> {
    let source = source().ok_or_else(|| {
        "the kwin script is not installed; run this from a checkout or install the package"
            .to_string()
    })?;
    let destination = destination()?;
    copy_dir(&source, &destination)?;
    Ok(destination)
}
