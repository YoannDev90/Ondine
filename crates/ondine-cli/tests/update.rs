//! `ondine update` has to find the clone it was built from, and say so clearly
//! when it cannot. The environment is process-wide, so the checks share a test.

use ondine_cli::update::{candidates, find, is_checkout};
use std::fs;
use std::path::{Path, PathBuf};

fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("ondine-update-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("root");
    root
}

fn checkout(dir: &Path) {
    fs::create_dir_all(dir.join("packaging")).expect("packaging");
    fs::write(dir.join("packaging/PKGBUILD"), "").expect("recipe");
    fs::create_dir_all(dir.join("scripts")).expect("scripts");
    fs::write(dir.join("scripts/update.sh"), "").expect("script");
    fs::create_dir_all(dir.join(".git")).expect("git");
}

#[test]
fn a_checkout_is_found_by_shape_and_the_environment_wins() {
    let root = scratch("shape");
    let clone = root.join("clone");
    fs::create_dir_all(&clone).expect("clone");

    fs::create_dir_all(clone.join("packaging")).expect("packaging");
    fs::write(clone.join("packaging/PKGBUILD"), "").expect("recipe");
    assert!(!is_checkout(&clone), "the script is missing");
    fs::create_dir_all(clone.join("scripts")).expect("scripts");
    fs::write(clone.join("scripts/update.sh"), "").expect("script");
    assert!(!is_checkout(&clone), "git metadata is missing");
    fs::create_dir_all(clone.join(".git")).expect("git");
    assert!(is_checkout(&clone));
    assert_eq!(find(&clone), Some(clone.clone()));

    // The working directory is the last place looked, so the environment has to
    // override it: that is how a package finds a clone it does not sit in.
    let elsewhere = root.join("elsewhere");
    let other = root.join("other");
    fs::create_dir_all(&elsewhere).expect("elsewhere");
    fs::create_dir_all(&other).expect("other");
    checkout(&other);
    std::env::set_var("ONDINE_CHECKOUT", &other);
    assert_eq!(find(&elsewhere), Some(other.clone()));
    let dirs = candidates(&elsewhere);
    assert_eq!(dirs.first(), Some(&other));
    assert_eq!(dirs.last(), Some(&elsewhere));

    // An empty variable is not a directory: it must not become a candidate.
    std::env::set_var("ONDINE_CHECKOUT", "");
    assert!(candidates(&elsewhere)
        .iter()
        .all(|dir| !dir.as_os_str().is_empty()));
    assert_eq!(find(&elsewhere), None, "nothing here is a checkout");
    std::env::remove_var("ONDINE_CHECKOUT");

    let _ = fs::remove_dir_all(&root);
}
