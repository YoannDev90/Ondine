pub mod glsl;
pub mod manifest;
pub mod qml;

use crate::ir::CheckedScene;

pub use manifest::{Manifest, ManifestLayer};

#[derive(Debug, Clone)]
pub struct Generated {
    pub glsl: String,
    pub layer_qml: String,
    pub manifest: Manifest,
}

pub fn codegen(scene: &CheckedScene, hash: &str) -> Generated {
    Generated {
        glsl: glsl::emit(scene),
        layer_qml: qml::emit(hash),
        manifest: manifest::build(scene, hash),
    }
}
