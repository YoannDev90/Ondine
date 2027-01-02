//! The Qt toolchain the build and the preview drive, asked as one question.
//!
//! A build needs `qsb`; a preview or an activation also needs the QML module.
//! A guard that checks one and not the other turns a missing package into a
//! test failure named after the wrong thing, so both live here.

/// What is absent, phrased for the line a skipping test prints. `None` when the
/// toolchain is whole.
pub fn missing() -> Option<&'static str> {
    if crate::build::find_qsb().is_none() {
        return Some("qsb (qt6-shadertools: pacman -S qt6-shadertools)");
    }
    if crate::preview::import_root().is_none() {
        return Some("the QML module org.ondine.bridge (scripts/test-plugin.sh)");
    }
    None
}

pub fn ready() -> bool {
    missing().is_none()
}
